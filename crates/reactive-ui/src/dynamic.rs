//! Dynamic component property values for generated catalog builders.
//!
//! A property value is one of three things: a static literal, a standard A2UI
//! dynamic value (`@path` or `@call`), or a signal mirrored into the renderer
//! data model at a named path.

use crate::builder::ReactiveBinding;
use crate::signal::{ErasedReactive, Reactive};
use std::fmt;

/// A data-model path built from typed segments.
///
/// Bindings take a `DataPath` instead of a string, so a path cannot drift from
/// the state shape through a hand-written literal. State types expose typed
/// accessors that build paths from segments; the string form is used only at
/// the protocol boundary.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DataPath(String);

impl DataPath {
    /// The data-model root.
    #[must_use]
    pub const fn root() -> Self {
        Self(String::new())
    }

    /// Append one named segment.
    #[must_use]
    pub fn segment(mut self, segment: impl Into<String>) -> Self {
        self.0.push('/');
        self.0.push_str(&segment.into());
        self
    }

    /// Append one numeric segment, such as a task ID.
    #[must_use]
    pub fn index(self, index: impl fmt::Display) -> Self {
        self.segment(index.to_string())
    }

    /// Build a path from segments.
    #[must_use]
    pub fn from_segments<S: AsRef<str>>(segments: impl IntoIterator<Item = S>) -> Self {
        segments
            .into_iter()
            .fold(Self::root(), |path, segment| path.segment(segment.as_ref()))
    }

    /// The path string used on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DataPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A reactive value bound to a data-model path.
#[derive(Clone, Debug)]
pub struct Bound<R> {
    path: DataPath,
    source: R,
}

impl<R: Reactive> Bound<R> {
    /// Bind a reactive value to a data-model path.
    pub fn new(path: impl Into<DataPath>, source: R) -> Self {
        Self {
            path: path.into(),
            source,
        }
    }

    /// The data-model path this value is mirrored to.
    #[must_use]
    pub fn path(&self) -> &str {
        self.path.as_str()
    }

    /// The bound reactive value.
    #[must_use]
    pub const fn source(&self) -> &R {
        &self.source
    }
}

/// Binds a reactive value to a data-model path.
pub trait Bind: Sized {
    /// Bind this reactive value to a data-model path.
    fn bind(self, path: impl Into<DataPath>) -> Bound<Self>;
}

impl<R: Reactive> Bind for R {
    fn bind(self, path: impl Into<DataPath>) -> Bound<Self> {
        Bound::new(path, self)
    }
}

impl<R: Reactive> From<Bound<R>> for ReactiveBinding<ErasedReactive> {
    fn from(bound: Bound<R>) -> Self {
        Self::new(bound.path.0, bound.source)
    }
}

/// One dynamic component property value.
#[derive(Clone, Debug)]
pub enum Dynamic {
    /// A static literal value.
    Static(serde_json::Value),
    /// A standard A2UI dynamic value, including `@path` and `@call`.
    Literal(serde_json::Value),
    /// A signal mirrored into the data model at a path.
    Signal(ReactiveBinding<ErasedReactive>),
}

impl Dynamic {
    /// The static literal value, when this value is static.
    #[must_use]
    pub const fn as_static(&self) -> Option<&serde_json::Value> {
        match self {
            Self::Static(value) => Some(value),
            Self::Literal(_) | Self::Signal(_) => None,
        }
    }

    /// The signal binding, when this value comes from a signal.
    #[must_use]
    pub const fn as_signal(&self) -> Option<&ReactiveBinding<ErasedReactive>> {
        match self {
            Self::Signal(binding) => Some(binding),
            Self::Static(_) | Self::Literal(_) => None,
        }
    }

    /// Bind a signal to a data-model path for this property.
    pub fn signal<R: Reactive>(path: impl Into<DataPath>, source: R) -> Self {
        Self::Signal(ReactiveBinding::new(path.into().0, source))
    }
}

impl<R: Reactive> From<Bound<R>> for Dynamic {
    fn from(bound: Bound<R>) -> Self {
        Self::Signal(bound.into())
    }
}

/// A dynamic string property value.
pub type DynamicString = Dynamic;

/// A dynamic number property value.
pub type DynamicNumber = Dynamic;

/// A dynamic boolean property value.
pub type DynamicBoolean = Dynamic;

/// A dynamic string list property value.
pub type DynamicStringList = Dynamic;

/// A dynamic JSON value property value.
pub type DynamicValue = Dynamic;

macro_rules! static_conversions {
    ($($type:ty),+ $(,)?) => {
        $(
            impl From<$type> for Dynamic {
                fn from(value: $type) -> Self {
                    Self::Static(serde_json::to_value(value).unwrap_or(serde_json::Value::Null))
                }
            }
        )+
    };
}

static_conversions!(
    String,
    &str,
    bool,
    f64,
    f32,
    i64,
    i32,
    u64,
    u32,
    Vec<String>,
    serde_json::Value,
);

impl From<a2ui::DynamicString> for Dynamic {
    fn from(value: a2ui::DynamicString) -> Self {
        Self::Literal(value.into())
    }
}

impl From<a2ui::DynamicNumber> for Dynamic {
    fn from(value: a2ui::DynamicNumber) -> Self {
        Self::Literal(value.into())
    }
}

impl From<a2ui::DynamicBoolean> for Dynamic {
    fn from(value: a2ui::DynamicBoolean) -> Self {
        Self::Literal(value.into())
    }
}

impl From<a2ui::DynamicStringList> for Dynamic {
    fn from(value: a2ui::DynamicStringList) -> Self {
        Self::Literal(value.into())
    }
}

impl From<a2ui::DynamicValue> for Dynamic {
    fn from(value: a2ui::DynamicValue) -> Self {
        Self::Literal(value.into())
    }
}

impl From<a2ui::FunctionCall> for Dynamic {
    fn from(value: a2ui::FunctionCall) -> Self {
        Self::Literal(value.into())
    }
}

impl fmt::Display for Dynamic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Static(value) | Self::Literal(value) => write!(f, "{value}"),
            Self::Signal(binding) => write!(f, "@{}", binding.path),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::Signal;

    #[test]
    fn static_values_keep_their_literal() {
        let value = DynamicString::from("hello");

        assert_eq!(value.as_static(), Some(&serde_json::json!("hello")));
        assert!(value.as_signal().is_none());
    }

    #[test]
    fn bound_signals_carry_their_path() {
        let count = Signal::new(2);
        let value = DynamicNumber::from(count.read_only().bind(DataPath::root().segment("count")));

        let binding = value.as_signal().expect("bound value must be a signal");
        assert_eq!(binding.path, "/count");
        assert_eq!(binding.source.to_value(), serde_json::json!(2));
    }

    #[test]
    fn data_paths_compose_from_segments() {
        let path = DataPath::from_segments(["todos", "3"]).segment("title");
        assert_eq!(path.as_str(), "/todos/3/title");
        assert_eq!(
            DataPath::root().segment("todos").index(3).to_string(),
            "/todos/3"
        );
    }

    #[test]
    fn protocol_dynamic_values_stay_literal() {
        let value =
            DynamicString::from(a2ui::DynamicString::from(a2ui::DataBinding::new("/title")));

        assert!(value.as_static().is_none());
        assert!(value.as_signal().is_none());
    }
}
