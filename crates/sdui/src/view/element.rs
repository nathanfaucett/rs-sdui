#![allow(
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    reason = "fluent authoring methods return new values"
)]

use serde_json::{Map, Value};

use a2ui::{ChildList, ChildTemplate, Component, CreateSurface, DataBinding};

#[cfg(feature = "function")]
use crate::CommandRegistration;
use crate::{A2uiData, Action, CollectionPath, StatePath};

/// A catalog component and its nested children.
///
/// Flattening assigns the required `root` ID and deterministic child IDs.
#[derive(Debug)]
pub struct Element {
    component: Component,
    relations: Vec<Relation>,
    #[cfg(feature = "function")]
    commands: Vec<CommandRegistration>,
}

/// The standard wire components and component references produced by a view.
#[derive(Debug)]
pub struct ElementParts {
    pub(crate) components: Vec<Component>,
    pub(crate) references: Vec<(String, String)>,
    #[cfg(feature = "function")]
    pub(crate) commands: Vec<CommandRegistration>,
}

#[derive(Debug)]
enum Relation {
    Child(String, Element),
    Children(String, Children),
    ChildReferences(String, String, Vec<(Map<String, Value>, Element)>),
}

/// Converts one view, a fragment, or an A2UI child-list reference into children.
pub trait IntoChildren {
    fn into_children(self) -> Children;
}

/// Nested elements or a standard A2UI child-list reference.
#[derive(Debug)]
pub enum Children {
    Elements(Vec<Element>),
    Template(Template),
}

/// A data-bound A2UI child list and its disconnected component template.
#[derive(Debug)]
pub struct Template {
    path: String,
    element: Element,
}

impl Template {
    pub fn new<T, E>(path: CollectionPath<T>, view: impl FnOnce(T::Path) -> E) -> Self
    where
        T: A2uiData,
        E: Into<Element>,
    {
        let element = view(T::from_path(StatePath::relative())).into();
        Self {
            path: DataBinding::from(path).path,
            element,
        }
    }
}

impl Element {
    /// Wraps a wire component. Its ID is assigned when the tree is flattened.
    pub fn new(mut component: Component) -> Self {
        component.0.remove("id");
        Self {
            component,
            relations: Vec::new(),
            #[cfg(feature = "function")]
            commands: Vec::new(),
        }
    }

    /// Sets a standard component property.
    pub fn property(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.component = self.component.property(name, value);
        self
    }

    /// Sets a standard A2UI event or function-call action.
    pub fn action(mut self, property: impl Into<String>, action: impl Into<Action>) -> Self {
        let action = action.into();
        #[cfg(feature = "function")]
        if let Some(registration) = action.registration {
            self.commands.push(registration);
        }
        self.component = self.component.property(property, Value::from(action.wire));
        self
    }

    /// Declares a command without attaching it to this element's action.
    #[cfg(feature = "function")]
    pub fn command(mut self, handler: impl Into<CommandRegistration>) -> Self {
        self.commands.push(handler.into());
        self
    }

    /// Adds one nested element and writes its ID to `property` during flattening.
    pub fn child(mut self, property: impl Into<String>, child: impl Into<Self>) -> Self {
        self.relations
            .push(Relation::Child(property.into(), child.into()));
        self
    }

    /// Adds nested elements or a standard child-list reference.
    pub fn children(mut self, property: impl Into<String>, children: impl IntoChildren) -> Self {
        self.relations.push(Relation::Children(
            property.into(),
            children.into_children(),
        ));
        self
    }

    /// Adds nested elements whose generated IDs are written into child-reference objects.
    pub fn child_references(
        mut self,
        property: impl Into<String>,
        reference: impl Into<String>,
        children: impl IntoIterator<Item = (Map<String, Value>, Self)>,
    ) -> Self {
        self.relations.push(Relation::ChildReferences(
            property.into(),
            reference.into(),
            children.into_iter().collect(),
        ));
        self
    }

    /// Produces the standard flat A2UI component list.
    pub(crate) fn into_components(self) -> Vec<Component> {
        self.into_parts().components
    }

    /// Splits standard wire components from their validation references.
    pub(crate) fn into_parts(self) -> ElementParts {
        let mut parts = ElementParts {
            components: Vec::new(),
            references: Vec::new(),
            #[cfg(feature = "function")]
            commands: Vec::new(),
        };
        flatten(self, "root", &mut parts);
        parts
    }
}

/// Adds SDUI declarative roots to an A2UI surface.
pub trait SurfaceExt {
    fn root(self, root: impl Into<Element>) -> CreateSurface;
}

impl SurfaceExt for CreateSurface {
    fn root(self, root: impl Into<Element>) -> Self {
        self.components(root.into().into_components())
    }
}

impl Children {
    pub(crate) const fn new() -> Self {
        Self::Elements(Vec::new())
    }
}

impl Default for Children {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: Into<Element>> FromIterator<E> for Children {
    fn from_iter<T: IntoIterator<Item = E>>(iter: T) -> Self {
        Self::Elements(iter.into_iter().map(Into::into).collect())
    }
}

impl From<Element> for Children {
    fn from(value: Element) -> Self {
        Self::Elements(vec![value])
    }
}

impl<T: Into<Element>> IntoChildren for T {
    fn into_children(self) -> Children {
        Children::from(self.into())
    }
}

impl IntoChildren for Children {
    fn into_children(self) -> Children {
        self
    }
}

impl IntoChildren for Template {
    fn into_children(self) -> Children {
        Children::Template(self)
    }
}

impl<E: Into<Element>> IntoChildren for Vec<E> {
    fn into_children(self) -> Children {
        Children::Elements(self.into_iter().map(Into::into).collect())
    }
}

impl<E: Into<Element>, const N: usize> IntoChildren for [E; N] {
    fn into_children(self) -> Children {
        Children::Elements(self.into_iter().map(Into::into).collect())
    }
}

impl IntoChildren for () {
    fn into_children(self) -> Children {
        Children::new()
    }
}

macro_rules! tuple_children {
    ($($type:ident),+ $(,)?) => {
        impl<$($type: Into<Element>),+> IntoChildren for ($($type,)+) {
            #[allow(non_snake_case, reason = "tuple element names are type parameters")]
            fn into_children(self) -> Children {
                let ($($type,)+) = self;
                Children::Elements(vec![$($type.into()),+])
            }
        }
    };
}

tuple_children!(A);
tuple_children!(A, B);
tuple_children!(A, B, C);
tuple_children!(A, B, C, D);
tuple_children!(A, B, C, D, E);
tuple_children!(A, B, C, D, E, F);
tuple_children!(A, B, C, D, E, F, G);
tuple_children!(A, B, C, D, E, F, G, H);
tuple_children!(A, B, C, D, E, F, G, H, I);
tuple_children!(A, B, C, D, E, F, G, H, I, J);
tuple_children!(A, B, C, D, E, F, G, H, I, J, K);
tuple_children!(A, B, C, D, E, F, G, H, I, J, K, L);

fn flatten(element: Element, path: &str, output: &mut ElementParts) {
    let Element {
        mut component,
        relations,
        #[cfg(feature = "function")]
        commands,
    } = element;
    component = component.property("id", path);
    #[cfg(feature = "function")]
    output.commands.extend(commands);

    let mut descendants = Vec::new();
    let mut child_index = 0;
    for relation in relations {
        match relation {
            Relation::Child(property, child) => {
                // Byte-length prefixes keep paths with underscores unambiguous.
                let child_path = format!("{path}_k{}_{property}", property.len());
                component = component.property(property, child_path.clone());
                output
                    .references
                    .push((path.to_owned(), child_path.clone()));
                descendants.push((child, child_path));
            }
            Relation::Children(property, Children::Elements(children)) => {
                let mut ids = Vec::with_capacity(children.len());
                for child in children {
                    let child_path = format!("{path}_i{child_index}");
                    child_index += 1;
                    ids.push(child_path.clone());
                    output
                        .references
                        .push((path.to_owned(), child_path.clone()));
                    descendants.push((child, child_path));
                }
                component = component.property(property, Value::from(ChildList::Static(ids)));
            }
            Relation::Children(property, Children::Template(template)) => {
                let child_path = format!("{path}_i{child_index}");
                child_index += 1;
                component = component.property(
                    property,
                    Value::from(ChildList::Template(ChildTemplate::new(
                        template.path,
                        child_path.clone(),
                    ))),
                );
                output
                    .references
                    .push((path.to_owned(), child_path.clone()));
                descendants.push((template.element, child_path));
            }
            Relation::ChildReferences(property, reference, children) => {
                let mut entries = Vec::with_capacity(children.len());
                for (mut entry, child) in children {
                    let child_path = format!("{path}_i{child_index}");
                    child_index += 1;
                    entry.insert(reference.clone(), Value::String(child_path.clone()));
                    entries.push(Value::Object(entry));
                    output
                        .references
                        .push((path.to_owned(), child_path.clone()));
                    descendants.push((child, child_path));
                }
                component = component.property(property, Value::Array(entries));
            }
        }
    }

    output.components.push(component);
    for (child, child_path) in descendants {
        flatten(child, &child_path, output);
    }
}
