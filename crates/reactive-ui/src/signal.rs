//! Core reactive primitives: `Signal`, `Derived`, `ReadSignal`, and `effect`.

use std::cell::RefCell;
use std::fmt::{self, Debug};
use std::mem;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::dynamic::{Bound, DataPath};
use crate::platform::{MaybeSend, MaybeSync};
use serde::Serialize;

/// Thread-safe interior mutability: `RwLock` on native, `RefCell` on WASM.
#[cfg(not(target_arch = "wasm32"))]
type Lock<T> = RwLock<T>;
#[cfg(target_arch = "wasm32")]
type Lock<T> = RefCell<T>;

/// Thread-safe reference-counted pointer: `Arc` on native, `Rc` on WASM.
#[cfg(not(target_arch = "wasm32"))]
type Shared<T> = Arc<T>;
#[cfg(target_arch = "wasm32")]
type Shared<T> = std::rc::Rc<T>;

/// Trait for a send+sync closure that takes no arguments and returns nothing.
/// Uses `MaybeSend`/`MaybeSync` for WASM compatibility.
pub trait NotifyFn: Fn() + MaybeSend + MaybeSync {}
impl<T: Fn() + MaybeSend + MaybeSync> NotifyFn for T {}

/// Trait for a send+sync closure that takes no arguments and returns a value.
pub trait ComputationFn<T>: Fn() -> T + MaybeSend + MaybeSync {}
impl<T, F: Fn() -> T + MaybeSend + MaybeSync> ComputationFn<T> for F {}

/// Trait for a send+sync cleanup function (`FnMut` so it can be called through a reference).
pub trait CleanupFn: FnMut() + MaybeSend + MaybeSync {}
impl<F: FnMut() + MaybeSend + MaybeSync> CleanupFn for F {}

/// Wrapper trait for effect closure (`FnMut`) to allow trait objects.
trait EffectClosure: FnMut() -> Option<Box<dyn CleanupFn>> + MaybeSend + MaybeSync {}
impl<F: FnMut() -> Option<Box<dyn CleanupFn>> + MaybeSend + MaybeSync> EffectClosure for F {}

/// Trait for reactive sources that can be bound to component paths.
/// Implemented by `Signal`, `Derived`, and `ReadSignal`.
pub trait Reactive: Clone + MaybeSend + MaybeSync + 'static {
    /// Get the current value as a `serde_json::Value` for serialization.
    fn to_value(&self) -> serde_json::Value;
}

trait ErasedReactiveImpl: MaybeSend + MaybeSync {
    fn read_value(&self) -> serde_json::Value;
}

impl<R: Reactive> ErasedReactiveImpl for R {
    fn read_value(&self) -> serde_json::Value {
        Reactive::to_value(self)
    }
}

/// Type-erased reactive value stored at the component-binding boundary.
#[derive(Clone)]
pub struct ErasedReactive {
    inner: Shared<dyn ErasedReactiveImpl>,
}

impl ErasedReactive {
    /// Erase a concrete signal type without erasing its behavior.
    #[must_use]
    pub fn new(source: impl Reactive) -> Self {
        Self {
            inner: Shared::new(source),
        }
    }
}

impl Debug for ErasedReactive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ErasedReactive").finish_non_exhaustive()
    }
}

impl Reactive for ErasedReactive {
    fn to_value(&self) -> serde_json::Value {
        self.inner.read_value()
    }
}

// A thread-local stack of current observers for dependency tracking.
thread_local! {
    static OBSERVER_STACK: RefCell<Vec<Observer>> = const { RefCell::new(Vec::new()) };
}

/// An observer that can be notified when a reactive value changes.
/// Uses `Arc` for the notify function to allow cheap cloning.
struct Observer {
    id: usize,
    notify: Arc<dyn NotifyFn>,
}

impl Observer {
    fn new(notify: Arc<dyn NotifyFn>) -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        Self {
            id: COUNTER.fetch_add(1, Ordering::Relaxed),
            notify,
        }
    }

    fn notify(&self) {
        (self.notify)();
    }
}

// Manual Debug impl for Observer since it contains a trait object
impl Debug for Observer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Observer")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

// Observer can be cloned because Arc<dyn NotifyFn> is Clone
impl Clone for Observer {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            notify: Arc::clone(&self.notify),
        }
    }
}

fn push_observer(observer: Observer) {
    OBSERVER_STACK.with(|stack| stack.borrow_mut().push(observer));
}

fn pop_observer() {
    OBSERVER_STACK.with(|stack| {
        stack.borrow_mut().pop();
    });
}

fn current_observer() -> Option<Observer> {
    OBSERVER_STACK.with(|stack| stack.borrow().last().cloned())
}

fn track(subscribers: &Lock<Vec<Observer>>) {
    if let Some(observer) = current_observer() {
        let mut subscribers = write_lock(subscribers);
        if !subscribers
            .iter()
            .any(|registered| registered.id == observer.id)
        {
            subscribers.push(observer);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_lock<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    lock.read().unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
fn write_lock<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    lock.write().unwrap()
}

#[cfg(target_arch = "wasm32")]
fn read_lock<T>(lock: &RefCell<T>) -> std::cell::Ref<'_, T> {
    lock.borrow()
}

#[cfg(target_arch = "wasm32")]
fn write_lock<T>(lock: &RefCell<T>) -> std::cell::RefMut<'_, T> {
    lock.borrow_mut()
}

/// A reactive signal that holds a value and notifies dependents on change.
#[derive(Debug)]
pub struct Signal<T> {
    inner: Shared<SignalInner<T>>,
}

struct SignalInner<T> {
    value: Lock<T>,
    subscribers: Lock<Vec<Observer>>,
}

// Manual Debug for SignalInner
impl<T: Debug> Debug for SignalInner<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignalInner")
            .field("value", &self.value)
            .field("subscribers", &self.subscribers)
            .finish_non_exhaustive()
    }
}

impl<T> Signal<T> {
    /// Create a new signal with the given initial value.
    pub fn new(value: T) -> Self {
        Self {
            inner: Shared::new(SignalInner {
                value: Lock::new(value),
                subscribers: Lock::new(Vec::new()),
            }),
        }
    }

    /// Get the current value, registering the current observer as a dependent.
    #[must_use]
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        track(&self.inner.subscribers);
        read_lock(&self.inner.value).clone()
    }

    /// Set the value, notifying all subscribers.
    pub fn set(&self, value: T)
    where
        T: Clone + PartialEq,
    {
        let mut inner_value = write_lock(&self.inner.value);
        if *inner_value != value {
            *inner_value = value;
            drop(inner_value);
            self.notify_subscribers();
        }
    }

    /// Update the value using a closure, notifying subscribers if the value changed.
    pub fn update(&self, f: impl FnOnce(&mut T))
    where
        T: Clone + PartialEq,
    {
        let mut value = write_lock(&self.inner.value);
        let old_value = value.clone();
        f(&mut value);
        if *value != old_value {
            drop(value);
            self.notify_subscribers();
        }
    }

    /// Create a read-only view of this signal.
    #[must_use]
    pub fn read_only(&self) -> ReadSignal<T> {
        ReadSignal {
            inner: Shared::clone(&self.inner),
        }
    }

    /// Bind this signal to a data-model path.
    #[must_use]
    pub fn bind(self, path: impl Into<DataPath>) -> Bound<Self>
    where
        Self: Reactive,
    {
        Bound::new(path, self)
    }

    fn notify_subscribers(&self) {
        let subscribers = read_lock(&self.inner.subscribers).clone();
        for subscriber in subscribers {
            // Schedule notification as micro-task for batching
            schedule_microtask(move || subscriber.notify());
        }
    }
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Shared::clone(&self.inner),
        }
    }
}

impl<T> Reactive for Signal<T>
where
    T: Clone + Serialize + MaybeSend + MaybeSync + 'static,
{
    fn to_value(&self) -> serde_json::Value {
        serde_json::to_value(self.get()).unwrap_or(serde_json::Value::Null)
    }
}

/// A read-only view of a `Signal` that prevents external mutation.
#[derive(Debug)]
pub struct ReadSignal<T> {
    inner: Shared<SignalInner<T>>,
}

impl<T> ReadSignal<T> {
    /// Get the current value, registering the current observer as a dependent.
    #[must_use]
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        track(&self.inner.subscribers);
        read_lock(&self.inner.value).clone()
    }

    /// Map the signal's value to a new derived signal.
    pub fn map<U>(&self, f: impl Fn(T) -> U + MaybeSend + MaybeSync + 'static) -> Derived<U>
    where
        T: Clone + MaybeSend + MaybeSync + 'static,
        U: MaybeSend + MaybeSync + 'static,
    {
        let read_only = self.clone();
        Derived::new(move || f(read_only.get()))
    }

    /// Bind this signal to a data-model path.
    #[must_use]
    pub fn bind(self, path: impl Into<DataPath>) -> Bound<Self>
    where
        Self: Reactive,
    {
        Bound::new(path, self)
    }
}

impl<T> Clone for ReadSignal<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Shared::clone(&self.inner),
        }
    }
}

impl<T> Reactive for ReadSignal<T>
where
    T: Clone + Serialize + MaybeSend + MaybeSync + 'static,
{
    fn to_value(&self) -> serde_json::Value {
        serde_json::to_value(self.get()).unwrap_or(serde_json::Value::Null)
    }
}

/// A derived signal that recomputes its value only when tracked dependencies change.
#[derive(Debug)]
pub struct Derived<T> {
    inner: Shared<DerivedInner<T>>,
    observer: Observer,
}

struct DerivedInner<T> {
    value: Lock<Option<T>>,
    computation: Lock<Option<Shared<dyn ComputationFn<T>>>>,
    subscribers: Lock<Vec<Observer>>,
    dirty: Lock<bool>,
    computing: Lock<bool>,
}

// Manual Debug for DerivedInner
impl<T: Debug> Debug for DerivedInner<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DerivedInner")
            .field("value", &self.value)
            .field("dirty", &self.dirty)
            .field("computing", &self.computing)
            .finish_non_exhaustive()
    }
}

impl<T> Derived<T>
where
    T: MaybeSend + MaybeSync + 'static,
{
    /// Create a new derived signal with the given computation.
    pub fn new(computation: impl ComputationFn<T> + 'static) -> Self {
        let inner = Shared::new(DerivedInner {
            value: Lock::new(None),
            computation: Lock::new(Some(Shared::new(computation))),
            subscribers: Lock::new(Vec::new()),
            dirty: Lock::new(true),
            computing: Lock::new(false),
        });

        let observer = Observer::new(Arc::new({
            let inner = Shared::clone(&inner);
            move || {
                *write_lock(&inner.dirty) = true;
                let subscribers = read_lock(&inner.subscribers).clone();
                for subscriber in subscribers {
                    schedule_microtask(move || subscriber.notify());
                }
            }
        }));

        // Initial computation
        let derived = Self { inner, observer };
        derived.recompute_if_dirty();

        derived
    }

    /// Get the current value, registering the current observer as a dependent.
    ///
    /// # Panics
    ///
    /// Panics if the computation recursively reads this derived value.
    #[must_use]
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.recompute_if_dirty();

        track(&self.inner.subscribers);

        read_lock(&self.inner.value).as_ref().unwrap().clone()
    }

    /// Bind this derived signal to a data-model path.
    #[must_use]
    pub fn bind(self, path: impl Into<DataPath>) -> Bound<Self>
    where
        Self: Reactive,
    {
        Bound::new(path, self)
    }

    fn recompute_if_dirty(&self) {
        let is_dirty = *read_lock(&self.inner.dirty);
        let is_computing = *read_lock(&self.inner.computing);
        if is_dirty && !is_computing {
            *write_lock(&self.inner.computing) = true;

            let computation = write_lock(&self.inner.computation).take();
            if let Some(comp) = computation {
                push_observer(self.observer.clone());

                let new_value = comp();

                pop_observer();

                *write_lock(&self.inner.value) = Some(new_value);
                // Put computation back for future recomputations
                *write_lock(&self.inner.computation) = Some(comp);
            }

            *write_lock(&self.inner.dirty) = false;
            *write_lock(&self.inner.computing) = false;
        }
    }
}

impl<T> Clone for Derived<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Shared::clone(&self.inner),
            observer: self.observer.clone(),
        }
    }
}

impl<T> Reactive for Derived<T>
where
    T: Clone + Serialize + MaybeSend + MaybeSync + 'static,
{
    fn to_value(&self) -> serde_json::Value {
        serde_json::to_value(self.get()).unwrap_or(serde_json::Value::Null)
    }
}

/// A handle to an effect that can be used to manually dispose it.
pub struct EffectHandle {
    inner: Shared<EffectInner>,
}

struct EffectInner {
    cleanup: Lock<Option<Box<dyn CleanupFn>>>,
    dirty: Lock<bool>,
    running: Lock<bool>,
    disposed: Lock<bool>,
    effect_closure: Lock<Option<Box<dyn EffectClosure>>>,
}

impl fmt::Debug for EffectHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EffectHandle").finish_non_exhaustive()
    }
}

impl EffectHandle {
    /// Dispose the effect, running its cleanup function if it has run.
    pub fn dispose(&self) {
        {
            let mut disposed = write_lock(&self.inner.disposed);
            if *disposed {
                return;
            }
            *disposed = true;
        };

        write_lock(&self.inner.effect_closure).take();
        let cleanup = write_lock(&self.inner.cleanup).take();
        if let Some(mut cleanup) = cleanup {
            cleanup();
        }
    }
}

impl Drop for EffectHandle {
    fn drop(&mut self) {
        self.dispose();
    }
}

/// Create a new effect that runs the given closure.
/// The closure can return a cleanup function that will be called when the effect re-runs or is disposed.
pub fn effect<F>(mut f: F) -> EffectHandle
where
    F: FnMut() -> Option<Box<dyn CleanupFn>> + MaybeSend + MaybeSync + 'static,
{
    let inner = Shared::new(EffectInner {
        cleanup: Lock::new(None),
        dirty: Lock::new(true),
        running: Lock::new(false),
        disposed: Lock::new(false),
        effect_closure: Lock::new(None),
    });

    // Create an observer for this effect that marks it as dirty when notified
    let inner_for_observer = Shared::clone(&inner);
    let effect_observer = Observer::new(Arc::new(move || {
        if !*read_lock(&inner_for_observer.disposed) {
            *write_lock(&inner_for_observer.dirty) = true;
            schedule_effect(Shared::clone(&inner_for_observer));
        }
    }));

    // Store the effect closure with observer management
    {
        let mut closure_guard = write_lock(&inner.effect_closure);
        *closure_guard = Some(Box::new(move || {
            // Push this effect's observer before running the closure
            push_observer(effect_observer.clone());
            let cleanup = f();
            pop_observer();
            cleanup
        }));
    };

    let handle = EffectHandle {
        inner: Shared::clone(&inner),
    };
    schedule_effect(inner);
    handle
}

fn schedule_effect(inner: Shared<EffectInner>) {
    let is_dirty = *read_lock(&inner.dirty);
    let is_running = *read_lock(&inner.running);
    let is_disposed = *read_lock(&inner.disposed);

    if is_dirty && !is_running && !is_disposed {
        *write_lock(&inner.running) = true;
        schedule_microtask(move || run_effect(inner));
    }
}

fn run_effect(inner: Shared<EffectInner>) {
    if *read_lock(&inner.disposed) {
        *write_lock(&inner.running) = false;
        return;
    }

    // Take the closure to run it
    let closure_opt = {
        let mut closure_guard = write_lock(&inner.effect_closure);
        closure_guard.take()
    };

    if let Some(mut effect_fn) = closure_opt {
        *write_lock(&inner.dirty) = false;

        // Run previous cleanup if any
        let previous_cleanup = write_lock(&inner.cleanup).take();
        if let Some(mut cleanup) = previous_cleanup {
            cleanup();
        }

        // Run the effect and get cleanup (synchronously)
        let cleanup = effect_fn();

        // Store cleanup for next run
        *write_lock(&inner.cleanup) = cleanup;

        // Put the closure back for re-runs
        *write_lock(&inner.effect_closure) = Some(effect_fn);
    }

    *write_lock(&inner.running) = false;

    // Check if effect was marked dirty again during execution
    let is_dirty = *read_lock(&inner.dirty);
    if is_dirty && !*read_lock(&inner.disposed) {
        schedule_effect(inner);
    }
}

/// One queued effect or notification.
#[cfg(not(target_arch = "wasm32"))]
type Microtask = Box<dyn FnOnce() + Send>;
/// One queued effect or notification.
#[cfg(target_arch = "wasm32")]
type Microtask = Box<dyn FnOnce()>;

/// Micro-task queue for batching signal updates.
#[cfg(not(target_arch = "wasm32"))]
static MICROTASK_QUEUE: Mutex<Vec<Microtask>> = Mutex::new(Vec::new());

#[cfg(target_arch = "wasm32")]
thread_local! {
    static MICROTASK_QUEUE: RefCell<Vec<Microtask>> = const { RefCell::new(Vec::new()) };
}

#[cfg(not(target_arch = "wasm32"))]
fn take_microtasks() -> Vec<Microtask> {
    mem::take(&mut *MICROTASK_QUEUE.lock().unwrap())
}

#[cfg(target_arch = "wasm32")]
fn take_microtasks() -> Vec<Microtask> {
    MICROTASK_QUEUE.with(|queue| mem::take(&mut *queue.borrow_mut()))
}

#[cfg(not(target_arch = "wasm32"))]
fn push_microtask(task: Microtask) {
    MICROTASK_QUEUE.lock().unwrap().push(task);
}

#[cfg(target_arch = "wasm32")]
fn push_microtask(task: Microtask) {
    MICROTASK_QUEUE.with(|queue| queue.borrow_mut().push(task));
}

/// Flush all pending micro-tasks.
///
/// # Panics
///
/// Panics if the micro-task queue lock is poisoned.
pub fn flush_microtasks() {
    loop {
        let tasks = take_microtasks();
        if tasks.is_empty() {
            break;
        }
        for task in tasks {
            task();
        }
    }
}

/// Schedule a micro-task to run after the current task.
///
/// # Panics
///
/// Panics if the micro-task queue lock is poisoned.
pub fn schedule_microtask<F: FnOnce() + MaybeSend + 'static>(f: F) {
    push_microtask(Box::new(f));
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn signal_basic_get_set() {
        let signal = Signal::new(42);
        assert_eq!(signal.get(), 42);
        signal.set(100);
        assert_eq!(signal.get(), 100);
    }

    #[test]
    fn signal_update() {
        let signal = Signal::new(10);
        signal.update(|x| *x += 5);
        assert_eq!(signal.get(), 15);
    }

    #[test]
    fn signal_notifies_subscribers() {
        let signal = Signal::new(0);
        let signal_clone = signal.clone();
        let derived = Derived::new(move || signal_clone.get() * 2);
        assert_eq!(derived.get(), 0);
        signal.set(5);
        flush_microtasks();
        assert_eq!(derived.get(), 10);
    }

    #[test]
    fn derived_recomputes_only_when_dependencies_change() {
        let signal = Signal::new(1);
        let signal_clone = signal.clone();
        let derived = Derived::new(move || signal_clone.get() * 10);
        assert_eq!(derived.get(), 10);

        // Setting same value should not trigger recomputation
        signal.set(1);
        flush_microtasks();
        assert_eq!(derived.get(), 10);

        signal.set(2);
        flush_microtasks();
        assert_eq!(derived.get(), 20);
    }

    #[test]
    fn derived_tracks_multiple_signals() {
        let a = Signal::new(1);
        let b = Signal::new(2);
        let a_clone = a.clone();
        let b_clone = b.clone();
        let derived = Derived::new(move || a_clone.get() + b_clone.get());
        assert_eq!(derived.get(), 3);

        a.set(10);
        flush_microtasks();
        assert_eq!(derived.get(), 12);

        b.set(20);
        flush_microtasks();
        assert_eq!(derived.get(), 30);
    }

    #[test]
    fn read_signal_prevents_mutation() {
        let signal = Signal::new(42);
        let read_only = signal.read_only();
        assert_eq!(read_only.get(), 42);
        // read_only cannot call set/update - compile time enforcement
    }

    #[test]
    fn read_signal_map_creates_derived() {
        let signal = Signal::new(5);
        let read_only = signal.read_only();
        let derived = read_only.map(|x| x * 2);
        assert_eq!(derived.get(), 10);
        signal.set(10);
        flush_microtasks();
        assert_eq!(derived.get(), 20);
    }

    #[test]
    fn effect_runs_once_and_tracks_dependencies() {
        let signal = Signal::new(0);
        let counter = Signal::new(0);
        let signal_clone = signal.clone();
        let counter_clone = counter.clone();

        let _handle = effect(move || {
            let _ = signal_clone.get();
            counter_clone.update(|c| *c += 1);
            None::<Box<dyn CleanupFn>>
        });

        flush_microtasks();
        assert_eq!(counter.get(), 1);

        signal.set(1);
        flush_microtasks();
        assert_eq!(counter.get(), 2);
    }

    #[test]
    fn effect_cleanup_runs_on_re_run() {
        let signal = Signal::new(0);
        let cleanup_count = Signal::new(0);
        let signal_clone = signal.clone();
        let cleanup_clone = cleanup_count.clone();

        let _handle = effect(move || {
            let _ = signal_clone.get();
            let cleanup_clone2 = cleanup_clone.clone();
            Some(Box::new(move || {
                cleanup_clone2.update(|c| *c += 1);
            }) as Box<dyn CleanupFn>)
        });

        flush_microtasks();
        assert_eq!(cleanup_count.get(), 0);

        signal.set(1);
        flush_microtasks();
        assert_eq!(cleanup_count.get(), 1);
    }

    #[test]
    fn effect_cleanup_runs_on_drop() {
        let cleanup_count = Signal::new(0);
        let cleanup_clone = cleanup_count.clone();

        let handle = effect(move || {
            let cleanup_clone2 = cleanup_clone.clone();
            Some(Box::new(move || {
                cleanup_clone2.update(|c| *c += 1);
            }) as Box<dyn CleanupFn>)
        });
        flush_microtasks();
        assert_eq!(cleanup_count.get(), 0);

        drop(handle);
        assert_eq!(cleanup_count.get(), 1);
    }

    #[test]
    fn microtask_batching() {
        let signal = Signal::new(0);
        let count = Signal::new(0);
        let signal_clone = signal.clone();
        let count_clone = count.clone();

        let _handle = effect(move || {
            let _ = signal_clone.get();
            count_clone.update(|c| *c += 1);
            None::<Box<dyn CleanupFn>>
        });

        // Multiple synchronous updates should batch
        signal.set(1);
        signal.set(2);
        signal.set(3);
        assert_eq!(count.get(), 0); // Not yet flushed

        flush_microtasks();
        assert_eq!(count.get(), 1); // Batched into single run
    }

    #[test]
    fn signal_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Signal<i32>>();
    }

    #[test]
    fn cloned_signals_share_state() {
        let signal = Signal::new(10);
        let cloned = signal.clone();
        assert_eq!(cloned.get(), 10);
        signal.set(20);
        assert_eq!(cloned.get(), 20);
    }

    #[test]
    fn derived_with_complex_computation() {
        let a = Signal::new(2);
        let b = Signal::new(3);
        let a_clone = a.clone();
        let b_clone = b;
        let derived = Derived::new(move || a_clone.get() * b_clone.get() + 1);
        assert_eq!(derived.get(), 7);
        a.set(5);
        flush_microtasks();
        assert_eq!(derived.get(), 16);
    }

    #[test]
    fn nested_derived_signals() {
        let signal = Signal::new(10);
        let signal_clone = signal.clone();
        let derived1 = Derived::new(move || signal_clone.get() * 2);
        let derived2 = Derived::new(move || derived1.get() + 5);
        assert_eq!(derived2.get(), 25);
        signal.set(20);
        flush_microtasks();
        assert_eq!(derived2.get(), 45);
    }

    #[test]
    fn effect_reads_derived_once_per_change() {
        let signal = Signal::new(1);
        let derived = signal.read_only().map(|value| value * 2);
        let run_count = Arc::new(AtomicUsize::new(0));
        let run_count_clone = Arc::clone(&run_count);
        let _handle = effect(move || {
            let _ = derived.get();
            run_count_clone.fetch_add(1, Ordering::Relaxed);
            None::<Box<dyn CleanupFn>>
        });
        flush_microtasks();
        assert_eq!(run_count.load(Ordering::Relaxed), 1);

        signal.set(2);
        flush_microtasks();

        assert_eq!(run_count.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn effect_handle_manual_dispose() {
        let count = Signal::new(0);
        let count_clone = count.clone();
        let handle = effect(move || {
            count_clone.update(|c| *c += 1);
            None::<Box<dyn CleanupFn>>
        });
        flush_microtasks();
        assert_eq!(count.get(), 1);
        handle.dispose();
        flush_microtasks();
        assert_eq!(count.get(), 1); // No more runs after dispose
    }

    #[test]
    fn dropping_an_unrun_effect_cancels_its_scheduled_run() {
        let run_count = Arc::new(AtomicUsize::new(0));
        let run_count_clone = Arc::clone(&run_count);
        let handle = effect(move || {
            run_count_clone.fetch_add(1, Ordering::Relaxed);
            None::<Box<dyn CleanupFn>>
        });

        drop(handle);
        flush_microtasks();

        assert_eq!(run_count.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn signal_update_with_same_value_does_not_notify() {
        let signal = Signal::new(5);
        let signal_clone = signal.clone();
        let derived = Derived::new(move || signal_clone.get() * 2);
        assert_eq!(derived.get(), 10);

        // Update to same value
        signal.update(|x| *x = 5);
        flush_microtasks();
        assert_eq!(derived.get(), 10); // Should not have re-run
    }

    #[test]
    fn reactive_to_value() {
        let signal = Signal::new(42);
        assert_eq!(signal.to_value(), json!(42));

        let read_only = signal.read_only();
        assert_eq!(read_only.to_value(), json!(42));

        let derived = Derived::new(move || signal.get() * 2);
        assert_eq!(derived.to_value(), json!(84));
    }
}
