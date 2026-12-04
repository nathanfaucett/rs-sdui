use std::marker::PhantomData;

use serde_json::{Number, Value};

use a2ui::{DataBinding, DynamicString};

/// A type that can produce a typed path into its serialized JSON value.
///
/// Derive this trait together with `Serialize`. Struct derivations provide a
/// `Type::paths()` entry point. Enum derivations act as scalar fields.
pub trait A2uiData {
    type Path;

    #[doc(hidden)]
    fn from_path(path: StatePath) -> Self::Path;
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

/// Supplies the state paths visible to one declarative application view.
#[derive(Clone, Debug)]
pub struct ViewScope<S> {
    path: StatePath,
    marker: PhantomData<fn() -> S>,
}

impl<S> ViewScope<S> {
    pub(crate) const fn root() -> Self {
        Self {
            path: StatePath::root(),
            marker: PhantomData,
        }
    }
}

impl<S: A2uiData> ViewScope<S> {
    /// Returns strict paths rooted at this application's state slot.
    #[must_use]
    pub fn paths(self) -> S::Path {
        S::from_path(self.path)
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
    pub fn index(self, index: usize) -> T::Path {
        T::from_path(self.path.index(index))
    }
}

impl<T> From<CollectionPath<T>> for DataBinding {
    fn from(path: CollectionPath<T>) -> Self {
        Self::new(path.path.into_string())
    }
}

impl<T: A2uiData> A2uiData for Vec<T> {
    type Path = CollectionPath<T>;

    fn from_path(path: StatePath) -> Self::Path {
        CollectionPath {
            path,
            marker: PhantomData,
        }
    }
}

impl<T: A2uiData, const N: usize> A2uiData for [T; N] {
    type Path = CollectionPath<T>;

    fn from_path(path: StatePath) -> Self::Path {
        CollectionPath {
            path,
            marker: PhantomData,
        }
    }
}

impl<T: A2uiData> A2uiData for Option<T> {
    type Path = T::Path;

    fn from_path(path: StatePath) -> Self::Path {
        T::from_path(path)
    }
}

impl<T: A2uiData> A2uiData for Box<T> {
    type Path = T::Path;

    fn from_path(path: StatePath) -> Self::Path {
        T::from_path(path)
    }
}

macro_rules! scalar_paths {
    ($($type:ty),* $(,)?) => {
        $(
            impl A2uiData for $type {
                type Path = DataBinding;

                fn from_path(path: StatePath) -> Self::Path {
                    DataBinding::new(path.into_string())
                }
            }
        )*
    };
}

scalar_paths!(
    String, bool, char, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64,
    Number, Value,
);
