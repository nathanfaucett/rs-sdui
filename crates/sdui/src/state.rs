use std::{fmt, marker::PhantomData, mem::replace, sync::Arc};

use serde_json::{Number, Value};

use a2ui::{DataBinding, DynamicString};

#[cfg(not(target_arch = "wasm32"))]
type ReadSlot<Root, Field> = Arc<dyn for<'a> Fn(&'a Root) -> &'a Field + Send + Sync + 'static>;
#[cfg(target_arch = "wasm32")]
type ReadSlot<Root, Field> = Arc<dyn for<'a> Fn(&'a Root) -> &'a Field + 'static>;

#[cfg(not(target_arch = "wasm32"))]
type WriteSlot<Root, Field> =
    Arc<dyn for<'a> Fn(&'a mut Root) -> &'a mut Field + Send + Sync + 'static>;
#[cfg(target_arch = "wasm32")]
type WriteSlot<Root, Field> = Arc<dyn for<'a> Fn(&'a mut Root) -> &'a mut Field + 'static>;

/// A type that can produce a typed path into its serialized JSON value.
///
/// Derive this trait together with `Serialize`. Struct derivations provide a
/// `Type::paths()` entry point. Enum derivations act as scalar fields.
pub trait A2uiData: Sized + 'static {
    type Path<Root>;

    #[doc(hidden)]
    fn from_slot<Root: 'static>(slot: StateSlot<Root, Self>) -> Self::Path<Root>;
}

/// The serialized path carried by generated field builders.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatePath {
    value: String,
    relative: bool,
}

impl StatePath {
    #[must_use]
    pub const fn root() -> Self {
        Self {
            value: String::new(),
            relative: false,
        }
    }

    #[must_use]
    pub const fn relative() -> Self {
        Self {
            value: String::new(),
            relative: true,
        }
    }

    #[must_use]
    pub fn child(&self, name: &str) -> Self {
        let name = name.replace('~', "~0").replace('/', "~1");
        self.segment(&name)
    }

    #[must_use]
    pub fn index(&self, index: usize) -> Self {
        self.segment(&index.to_string())
    }

    fn segment(&self, segment: &str) -> Self {
        let separator = if self.relative && self.value.is_empty() {
            ""
        } else {
            "/"
        };
        Self {
            value: format!("{}{separator}{segment}", self.value),
            relative: self.relative,
        }
    }

    #[must_use]
    pub fn into_string(self) -> String {
        self.value
    }
}

/// A serialized JSON Pointer combined with typed root-to-field access.
///
/// Generated struct paths dereference to their slot. Direct static fields can
/// therefore select inline state without duplicating a path and a lens.
pub struct StateSlot<Root, Field> {
    path: StatePath,
    read: ReadSlot<Root, Field>,
    write: WriteSlot<Root, Field>,
}

impl<Root, Field> Clone for StateSlot<Root, Field> {
    fn clone(&self) -> Self {
        Self {
            path: self.path.clone(),
            read: Arc::clone(&self.read),
            write: Arc::clone(&self.write),
        }
    }
}

impl<Root, Field> fmt::Debug for StateSlot<Root, Field> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StateSlot")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl<T: 'static> StateSlot<T, T> {
    #[doc(hidden)]
    #[must_use]
    pub fn root() -> Self {
        Self::at(StatePath::root())
    }

    #[doc(hidden)]
    #[must_use]
    pub fn at(path: StatePath) -> Self {
        Self {
            path,
            read: Arc::new(|state| state),
            write: Arc::new(|state| state),
        }
    }
}

impl<Root: 'static, Field: 'static> StateSlot<Root, Field> {
    #[doc(hidden)]
    #[must_use]
    pub fn child<Child: 'static>(
        &self,
        name: Option<&str>,
        read: fn(&Field) -> &Child,
        write: fn(&mut Field) -> &mut Child,
    ) -> StateSlot<Root, Child> {
        let parent_read = Arc::clone(&self.read);
        let parent_write = Arc::clone(&self.write);
        let child_read: ReadSlot<Root, Child> = Arc::new(move |root| read(parent_read(root)));
        let child_write: WriteSlot<Root, Child> = Arc::new(move |root| write(parent_write(root)));
        StateSlot {
            path: name.map_or_else(|| self.path.clone(), |name| self.path.child(name)),
            read: child_read,
            write: child_write,
        }
    }

    /// Reads the selected field from its root state.
    #[must_use]
    pub fn read<'a>(&self, state: &'a Root) -> &'a Field {
        (self.read)(state)
    }

    #[doc(hidden)]
    #[must_use]
    pub fn write<'a>(&self, state: &'a mut Root) -> &'a mut Field {
        (self.write)(state)
    }

    /// Replaces the selected field and returns its previous value.
    pub fn replace(&self, state: &mut Root, next: Field) -> Field {
        replace(self.write(state), next)
    }

    #[must_use]
    pub(crate) const fn path(&self) -> &StatePath {
        &self.path
    }
}

impl<Root, Field> From<StateSlot<Root, Field>> for DataBinding {
    fn from(slot: StateSlot<Root, Field>) -> Self {
        Self::new(slot.path.into_string())
    }
}

/// Supplies the state paths visible to one declarative application view.
pub struct ViewScope<S> {
    slot: StateSlot<S, S>,
}

impl<S> Clone for ViewScope<S> {
    fn clone(&self) -> Self {
        Self {
            slot: self.slot.clone(),
        }
    }
}

impl<S> fmt::Debug for ViewScope<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ViewScope")
            .field("slot", &self.slot)
            .finish()
    }
}

impl<S: 'static> ViewScope<S> {
    pub(crate) fn root() -> Self {
        Self {
            slot: StateSlot::root(),
        }
    }

    pub(crate) fn at(path: StatePath) -> Self {
        Self {
            slot: StateSlot::at(path),
        }
    }
}

impl<S: A2uiData> ViewScope<S> {
    /// Returns strict paths and state slots rooted at this application's state.
    #[must_use]
    pub fn paths(self) -> S::Path<S> {
        S::from_slot(self.slot)
    }
}

/// Builds formatting-function text with typed path placeholders.
///
/// Write `${name}` in the template, then attach the corresponding path with
/// `.path("name", path)`. Replacement also works inside nested expressions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatTemplate(String);

impl FormatTemplate {
    #[must_use]
    pub fn new(template: impl Into<String>) -> Self {
        Self(template.into())
    }

    #[must_use]
    pub fn path(mut self, name: &str, path: impl Into<DataBinding>) -> Self {
        let placeholder = format!("${{{name}}}");
        let replacement = format!("${{{}}}", path.into().path);
        self.0 = self.0.replace(&placeholder, &replacement);
        self
    }
}

impl From<FormatTemplate> for DynamicString {
    fn from(template: FormatTemplate) -> Self {
        Self::Literal(template.0)
    }
}

impl From<FormatTemplate> for Value {
    fn from(template: FormatTemplate) -> Self {
        Self::String(template.0)
    }
}

/// A typed path into a JSON array.
#[derive(Clone, Debug)]
pub struct CollectionPath<T> {
    path: StatePath,
    marker: PhantomData<fn() -> T>,
}

impl<T: A2uiData> CollectionPath<T> {
    #[must_use]
    pub fn index(self, index: usize) -> T::Path<T> {
        T::from_slot(StateSlot::at(self.path.index(index)))
    }
}

impl<T> From<CollectionPath<T>> for DataBinding {
    fn from(path: CollectionPath<T>) -> Self {
        Self::new(path.path.into_string())
    }
}

impl<T: A2uiData> A2uiData for Vec<T> {
    type Path<Root> = CollectionPath<T>;

    fn from_slot<Root: 'static>(slot: StateSlot<Root, Self>) -> Self::Path<Root> {
        CollectionPath {
            path: slot.path,
            marker: PhantomData,
        }
    }
}

impl<T: A2uiData, const N: usize> A2uiData for [T; N] {
    type Path<Root> = CollectionPath<T>;

    fn from_slot<Root: 'static>(slot: StateSlot<Root, Self>) -> Self::Path<Root> {
        CollectionPath {
            path: slot.path,
            marker: PhantomData,
        }
    }
}

impl<T: A2uiData> A2uiData for Option<T> {
    type Path<Root> = T::Path<T>;

    fn from_slot<Root: 'static>(slot: StateSlot<Root, Self>) -> Self::Path<Root> {
        T::from_slot(StateSlot::at(slot.path))
    }
}

impl<T: A2uiData> A2uiData for Box<T> {
    type Path<Root> = T::Path<T>;

    fn from_slot<Root: 'static>(slot: StateSlot<Root, Self>) -> Self::Path<Root> {
        T::from_slot(StateSlot::at(slot.path))
    }
}

macro_rules! scalar_paths {
    ($($type:ty),* $(,)?) => {
        $(
            impl A2uiData for $type {
                type Path<Root> = DataBinding;

                fn from_slot<Root: 'static>(slot: StateSlot<Root, Self>) -> Self::Path<Root> {
                    DataBinding::new(slot.path.into_string())
                }
            }
        )*
    };
}

scalar_paths!(
    String, bool, char, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64,
    Number, Value,
);
