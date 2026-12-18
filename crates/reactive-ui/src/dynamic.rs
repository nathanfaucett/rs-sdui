//! Dynamic component property values for generated catalog builders.
//!
//! A property value is one of three things: a static literal, a standard A2UI
//! dynamic value (`@path` or `@call`), or a signal mirrored into the renderer
//! data model at a named path.

use crate::builder::ReactiveBinding;
use crate::signal::{ErasedReactive, Reactive};
use serde_json::{Map, Value};
use std::fmt;

pub use a2ui::DataPath;

/// Writes one value into a data model at a typed path.
///
/// Each segment the path names becomes one object entry, so a data model
/// projection carries the shape of the paths the components bind against.
pub fn write_path(model: &mut Value, path: &DataPath, value: Value) {
    let mut current = model;
    for segment in path.as_str().split('/').skip(1) {
        if !current.is_object() {
            *current = Value::Object(Map::new());
        }
        current = &mut current[segment];
    }
    *current = value;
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
        Self::new(bound.path.as_str(), bound.source)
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
        Self::Signal(ReactiveBinding::new(path.into().as_str(), source))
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

impl From<a2ui::DataBinding> for Dynamic {
    fn from(value: a2ui::DataBinding) -> Self {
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
    use crate::Paths;
    use crate::signal::Signal;

    /// The price one generated function binds to.
    #[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
    #[derive(Clone, Debug, Default, Paths)]
    struct PriceState {
        price: i64,
    }

    /// The count one component mirrors into the data model.
    #[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
    #[derive(Clone, Debug, Default, Paths)]
    struct CountState {
        count: i64,
    }

    /// The title one protocol dynamic value binds to.
    #[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
    #[derive(Clone, Debug, Default, Paths)]
    struct TitleState {
        title: String,
    }

    /// One keyed collection the projection writes into.
    #[allow(dead_code, reason = "fixture fields exist to declare data-model paths")]
    #[derive(Clone, Debug, Default, Paths)]
    struct CartState {
        prices: Vec<PriceState>,
    }

    #[test]
    fn static_values_keep_their_literal() {
        let value = DynamicString::from("hello");

        assert_eq!(value.as_static(), Some(&serde_json::json!("hello")));
        assert!(value.as_signal().is_none());
    }

    #[test]
    fn data_bindings_stay_literal() {
        let value = DynamicString::from(a2ui::DataBinding::from(PriceState::paths().price()));

        assert!(value.as_static().is_none());
        assert!(value.as_signal().is_none());
        assert_eq!(value.to_string(), "{\"@path\":\"/price\"}");
    }

    #[test]
    fn bound_signals_carry_their_path() {
        let count = Signal::new(2);
        let value = DynamicNumber::from(count.read_only().bind(CountState::paths().count()));

        let binding = value.as_signal().expect("bound value must be a signal");
        assert_eq!(binding.path, "/count");
        assert_eq!(binding.source.to_value(), serde_json::json!(2));
    }

    #[test]
    fn write_path_builds_the_model_shape_of_typed_paths() {
        let mut model = Value::Object(Map::new());

        write_path(
            &mut model,
            &PriceState::paths().price(),
            serde_json::json!(2),
        );
        write_path(
            &mut model,
            &CartState::paths().prices(3).price(),
            serde_json::json!(5),
        );

        assert_eq!(
            model,
            serde_json::json!({"price": 2, "prices": {"3": {"price": 5}}})
        );
    }

    #[test]
    fn protocol_dynamic_values_stay_literal() {
        let value = DynamicString::from(a2ui::DynamicString::from(a2ui::DataBinding::from(
            TitleState::paths().title(),
        )));

        assert!(value.as_static().is_none());
        assert!(value.as_signal().is_none());
    }
}
