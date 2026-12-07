#![allow(
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    reason = "fluent authoring methods return new values"
)]

#[cfg(feature = "function")]
use std::collections::HashMap;
use std::mem::take;

use serde_json::{Map, Value};

use a2ui::{ChildList, ChildTemplate, Component, CreateSurface, DataBinding};

#[cfg(feature = "function")]
use crate::CommandRegistration;
use crate::{
    A2uiData, Action, CollectionPath, StatePath, StateSlot,
    app::{
        APPLICATION_HOST_CATALOG_ID,
        embed::{DynamicEmbed, EmbedIdentity, EmbeddedApplication, ResolvedEmbeds},
        host::{APPLICATION_HOST_CATALOG_DOCUMENT, APPLICATION_HOST_COMPONENT},
    },
};

/// A catalog component and its nested children.
///
/// Flattening assigns the required `root` ID and deterministic child IDs.
#[derive(Debug)]
pub struct Element {
    component: Component,
    relations: Vec<Relation>,
    scope: Option<String>,
    embedded: Option<Box<EmbeddedApplication>>,
    catalog_document: Option<&'static str>,
    #[cfg(feature = "function")]
    commands: Vec<CommandRegistration>,
    #[cfg(feature = "function")]
    command_actions: Vec<String>,
}

/// The standard wire components and component references produced by a view.
#[derive(Debug)]
pub struct ElementParts {
    pub(crate) components: Vec<Component>,
    pub(crate) references: Vec<(String, String)>,
    pub(crate) embedded: Vec<EmbeddedApplication>,
    #[cfg(feature = "function")]
    pub(crate) catalog_documents: Vec<&'static str>,
    #[cfg(feature = "function")]
    pub(crate) commands: Vec<CommandRegistration>,
}

impl ElementParts {
    pub(crate) fn resolve_embedded(
        &mut self,
        surface_id: &str,
        model: &a2ui::DataModel,
    ) -> Result<ResolvedEmbeds, crate::ApplicationError> {
        let mut resolved = ResolvedEmbeds::default();
        for embedded in take(&mut self.embedded) {
            let target = match &embedded.name {
                EmbedIdentity::Name(_) => None,
                EmbedIdentity::Item(binding) => Some(format!("{surface_id}/${{{}}}", binding.path)),
            };
            let component = self
                .components
                .iter_mut()
                .find(|component| component.id() == Some(embedded.host_component_id.as_str()))
                .ok_or_else(|| {
                    crate::ApplicationError::InvalidView(format!(
                        "ApplicationHost component {:?} is missing",
                        embedded.host_component_id
                    ))
                })?;
            if let Some(target) = target {
                component
                    .0
                    .insert("targetSurfaceId".to_owned(), Value::String(target));
                let dynamic = DynamicEmbed::new(embedded)?;
                let collection_index = resolved.dynamic.len();
                resolved
                    .pending
                    .extend(dynamic.pending(surface_id, model, collection_index)?);
                resolved.dynamic.push(dynamic);
            } else {
                let pending = embedded.into_static_pending(surface_id)?;
                component.0.insert(
                    "targetSurfaceId".to_owned(),
                    Value::String(pending.surface_id.clone()),
                );
                resolved.pending.push(pending);
            }
        }
        Ok(resolved)
    }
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
    pub fn new<T, E>(path: CollectionPath<T>, view: impl FnOnce(T::Path<T>) -> E) -> Self
    where
        T: A2uiData,
        E: Into<Element>,
    {
        let mut element = view(T::from_slot(StateSlot::at(StatePath::relative()))).into();
        let path = DataBinding::from(path).path;
        element.embed_collection(&path);
        Self { path, element }
    }
}

impl Element {
    /// Wraps a wire component. Its ID is assigned when the tree is flattened.
    pub fn new(mut component: Component) -> Self {
        component.0.remove("id");
        Self {
            component,
            relations: Vec::new(),
            scope: None,
            embedded: None,
            catalog_document: None,
            #[cfg(feature = "function")]
            commands: Vec::new(),
            #[cfg(feature = "function")]
            command_actions: Vec::new(),
        }
    }

    pub(crate) fn embedded<S>(name: EmbedIdentity, application: crate::Application<S>) -> Self
    where
        S: Clone + serde::Serialize + crate::MaybeSend + crate::MaybeSync + 'static,
    {
        let mut element = Self::new(Component::new("", APPLICATION_HOST_COMPONENT))
            .catalog_document(APPLICATION_HOST_CATALOG_DOCUMENT)
            .property("@catalogId", APPLICATION_HOST_CATALOG_ID);
        element.embedded = Some(Box::new(EmbeddedApplication::new(name, application)));
        element
    }

    fn embed_collection(&mut self, path: &str) {
        if let Some(embedded) = &mut self.embedded
            && matches!(embedded.name, EmbedIdentity::Item(_))
            && embedded.collection_path.is_none()
        {
            embedded.collection_path = Some(path.to_owned());
        }
        for relation in &mut self.relations {
            match relation {
                Relation::Child(_, child) => child.embed_collection(path),
                Relation::Children(_, Children::Elements(children)) => {
                    for child in children {
                        child.embed_collection(path);
                    }
                }
                Relation::Children(_, Children::Template(template)) => {
                    template.element.embed_collection(path);
                }
                Relation::ChildReferences(_, _, children) => {
                    for (_, child) in children {
                        child.embed_collection(path);
                    }
                }
            }
        }
    }

    pub(crate) fn inline_scope(mut self, identity: &str, catalog_id: &str) -> Self {
        self.scope = Some(identity.to_owned());
        self.set_default_catalog(catalog_id);
        self.scope_embedded(identity);
        self
    }

    fn scope_embedded(&mut self, identity: &str) {
        if let Some(embedded) = &mut self.embedded
            && let EmbedIdentity::Name(name) = &mut embedded.name
        {
            *name = format!("{identity}:{name}");
        }
        for relation in &mut self.relations {
            match relation {
                Relation::Child(_, child) => child.scope_embedded(identity),
                Relation::Children(_, Children::Elements(children)) => {
                    for child in children {
                        child.scope_embedded(identity);
                    }
                }
                Relation::Children(_, Children::Template(template)) => {
                    template.element.scope_embedded(identity);
                }
                Relation::ChildReferences(_, _, children) => {
                    for (_, child) in children {
                        child.scope_embedded(identity);
                    }
                }
            }
        }
    }

    fn set_default_catalog(&mut self, catalog_id: &str) {
        if !self.component.0.contains_key("@catalogId") {
            self.component.0.insert(
                "@catalogId".to_owned(),
                Value::String(catalog_id.to_owned()),
            );
        }
        for relation in &mut self.relations {
            match relation {
                Relation::Child(_, child) => child.set_default_catalog(catalog_id),
                Relation::Children(_, Children::Elements(children)) => {
                    for child in children {
                        child.set_default_catalog(catalog_id);
                    }
                }
                Relation::Children(_, Children::Template(template)) => {
                    template.element.set_default_catalog(catalog_id);
                }
                Relation::ChildReferences(_, _, children) => {
                    for (_, child) in children {
                        child.set_default_catalog(catalog_id);
                    }
                }
            }
        }
    }

    #[cfg(feature = "function")]
    pub(crate) fn inline_commands<Parent, Child>(
        mut self,
        slot: &StateSlot<Parent, Child>,
        identity: &str,
    ) -> Self
    where
        Parent: crate::MaybeSend + crate::MaybeSync + 'static,
        Child: crate::MaybeSend + crate::MaybeSync + 'static,
    {
        fn adapt<Parent, Child>(
            element: &mut Element,
            slot: &StateSlot<Parent, Child>,
            identity: &str,
        ) where
            Parent: crate::MaybeSend + crate::MaybeSync + 'static,
            Child: crate::MaybeSend + crate::MaybeSync + 'static,
        {
            let catalogs: HashMap<_, _> = element
                .commands
                .iter()
                .map(|registration| {
                    (
                        (
                            registration.catalog_id().to_owned(),
                            registration.name().to_owned(),
                        ),
                        registration.scoped_catalog_id(identity),
                    )
                })
                .collect();
            for property in &element.command_actions {
                let Some(call) = element
                    .component
                    .0
                    .get_mut(property)
                    .and_then(Value::as_object_mut)
                    .and_then(|action| action.get_mut("functionCall"))
                    .and_then(Value::as_object_mut)
                else {
                    continue;
                };
                let name = call
                    .get("@call")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                let catalog = call
                    .get("catalogId")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                if let Some(scoped) = catalogs.get(&(catalog, name)) {
                    call.insert("catalogId".to_owned(), Value::String(scoped.clone()));
                }
            }
            for registration in &mut element.commands {
                *registration = registration.inline(slot, identity);
            }
            for relation in &mut element.relations {
                match relation {
                    Relation::Child(_, child) => adapt(child, slot, identity),
                    Relation::Children(_, Children::Elements(children)) => {
                        for child in children {
                            adapt(child, slot, identity);
                        }
                    }
                    Relation::Children(_, Children::Template(template)) => {
                        adapt(&mut template.element, slot, identity);
                    }
                    Relation::ChildReferences(_, _, children) => {
                        for (_, child) in children {
                            adapt(child, slot, identity);
                        }
                    }
                }
            }
        }

        adapt(&mut self, slot, identity);
        self
    }

    fn scoped_id(&self, fallback: String) -> String {
        self.scope
            .as_ref()
            .map_or(fallback, |scope| format!("{scope}_root"))
    }

    /// Associates the generated source document used for catalog bootstrap.
    #[doc(hidden)]
    pub const fn catalog_document(mut self, document: &'static str) -> Self {
        self.catalog_document = Some(document);
        self
    }

    /// Sets a standard component property.
    pub fn property(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.component = self.component.property(name, value);
        self
    }

    /// Sets a standard A2UI event or function-call action.
    pub fn action(mut self, property: impl Into<String>, action: impl Into<Action>) -> Self {
        let property = property.into();
        let action = action.into();
        #[cfg(feature = "function")]
        if let Some(registration) = action.registration {
            self.command_actions.push(property.clone());
            self.commands.push(registration);
        }
        self.component = self.component.property(property, Value::from(action.wire));
        self
    }

    #[cfg(feature = "function")]
    pub(crate) fn command_function(
        mut self,
        property: impl Into<String>,
        action: crate::Action,
    ) -> Self {
        let property = property.into();
        let a2ui::Action::FunctionCall(call) = action.wire else {
            panic!("a command function property needs an agent function call");
        };
        if let Some(registration) = action.registration {
            self.command_actions.push(property.clone());
            self.commands.push(registration);
        }
        self.component = self.component.property(property, Value::from(call));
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
            embedded: Vec::new(),
            #[cfg(feature = "function")]
            catalog_documents: Vec::new(),
            #[cfg(feature = "function")]
            commands: Vec::new(),
        };
        flatten(self, "root", &mut parts, true);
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

fn flatten(element: Element, path: &str, output: &mut ElementParts, surface_root: bool) {
    let Element {
        mut component,
        relations,
        scope,
        embedded,
        catalog_document,
        #[cfg(feature = "function")]
        commands,
        ..
    } = element;
    let path = scope.map_or_else(|| path.to_owned(), |scope| format!("{scope}_root"));
    let component_id = if surface_root {
        "root".to_owned()
    } else {
        path.clone()
    };
    component = component.property("id", component_id.clone());
    if let Some(mut embedded) = embedded {
        embedded.host_component_id.clone_from(&component_id);
        output.embedded.push(*embedded);
    }
    #[cfg(not(feature = "function"))]
    let _ = catalog_document;
    #[cfg(feature = "function")]
    output.catalog_documents.extend(catalog_document);
    #[cfg(feature = "function")]
    output.commands.extend(commands);

    let mut descendants = Vec::new();
    let mut child_index = 0;
    for relation in relations {
        match relation {
            Relation::Child(property, child) => {
                // Byte-length prefixes keep paths with underscores unambiguous.
                let child_path = child.scoped_id(format!("{path}_k{}_{property}", property.len()));
                component = component.property(property, child_path.clone());
                output
                    .references
                    .push((component_id.clone(), child_path.clone()));
                descendants.push((child, child_path));
            }
            Relation::Children(property, Children::Elements(children)) => {
                let mut ids = Vec::with_capacity(children.len());
                for child in children {
                    let child_path = child.scoped_id(format!("{path}_i{child_index}"));
                    child_index += 1;
                    ids.push(child_path.clone());
                    output
                        .references
                        .push((component_id.clone(), child_path.clone()));
                    descendants.push((child, child_path));
                }
                component = component.property(property, Value::from(ChildList::Static(ids)));
            }
            Relation::Children(property, Children::Template(template)) => {
                let child_path = template.element.scoped_id(format!("{path}_i{child_index}"));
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
                    .push((component_id.clone(), child_path.clone()));
                descendants.push((template.element, child_path));
            }
            Relation::ChildReferences(property, reference, children) => {
                let mut entries = Vec::with_capacity(children.len());
                for (mut entry, child) in children {
                    let child_path = child.scoped_id(format!("{path}_i{child_index}"));
                    child_index += 1;
                    entry.insert(reference.clone(), Value::String(child_path.clone()));
                    entries.push(Value::Object(entry));
                    output
                        .references
                        .push((component_id.clone(), child_path.clone()));
                    descendants.push((child, child_path));
                }
                component = component.property(property, Value::Array(entries));
            }
        }
    }

    output.components.push(component);
    for (child, child_path) in descendants {
        flatten(child, &child_path, output, false);
    }
}
