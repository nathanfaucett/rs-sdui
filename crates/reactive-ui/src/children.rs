//! Child values accepted by generated catalog component builders.

use crate::builder::{ComponentBuilder, ComponentNode, NamedChild, PendingChild, PendingSlot};
use crate::template::ChildTemplate;

/// One child of a component: a built node or a nested async template.
#[derive(Clone, Debug)]
pub enum Child {
    /// A built component node.
    Node(ComponentNode),
    /// A nested component mounted as an async template.
    Template(ChildTemplate),
}

impl Child {
    /// Whether this child is already built and needs no await.
    #[must_use]
    pub const fn is_node(&self) -> bool {
        matches!(self, Self::Node(_))
    }
    /// The built node, or a placeholder for a pending template.
    #[must_use]
    pub fn into_node(self) -> ComponentNode {
        match self {
            Self::Node(node) => node,
            Self::Template(_) => ComponentNode::new("Pending"),
        }
    }

    /// Reserve the child slot in a node, appending a placeholder when needed.
    pub fn push_to(self, node: &mut ComponentNode) {
        match self {
            Self::Node(child) => node.children.push(child),
            Self::Template(template) => {
                let index = node.children.len();
                node.children.push(ComponentNode::new("Pending"));
                node.pending.push(PendingChild {
                    slot: PendingSlot::Position(index),
                    template,
                });
            }
        }
    }

    /// Convert this child into one entry of a named component property.
    pub fn into_named(
        self,
        property: impl Into<String>,
        index: Option<usize>,
        props: serde_json::Value,
    ) -> NamedEntry {
        match self {
            Self::Node(node) => NamedEntry::Node(NamedChild {
                property: property.into(),
                index,
                props,
                node,
            }),
            Self::Template(template) => NamedEntry::Template {
                property: property.into(),
                index,
                props,
                template,
            },
        }
    }
}

impl From<ComponentNode> for Child {
    fn from(node: ComponentNode) -> Self {
        Self::Node(node)
    }
}

impl From<ChildTemplate> for Child {
    fn from(template: ChildTemplate) -> Self {
        Self::Template(template)
    }
}

impl<B> From<B> for Child
where
    B: ComponentBuilder<Props = B> + IntoChild,
{
    fn from(builder: B) -> Self {
        builder.into_child()
    }
}

impl<B> From<B> for ComponentNode
where
    B: ComponentBuilder<Props = B>,
{
    fn from(builder: B) -> Self {
        let state = builder.create_state(&builder);
        ComponentBuilder::build(&builder, &builder, &state)
    }
}

/// One named child of a component, kept by builders until the node is built.
#[derive(Clone, Debug)]
pub enum NamedEntry {
    /// A built named child.
    Node(NamedChild),
    /// A named child mounted as an async template.
    Template {
        /// Component property that drives this child.
        property: String,
        /// Position inside a child-reference array property.
        index: Option<usize>,
        /// Entry props for child-reference properties.
        props: serde_json::Value,
        /// The template awaiting resolution.
        template: ChildTemplate,
    },
}

impl NamedEntry {
    /// Push this entry into a node's named children.
    pub fn push_to(&self, node: &mut ComponentNode) {
        match self {
            Self::Node(named) => node.named.push(named.clone()),
            Self::Template {
                property,
                index,
                props,
                template,
            } => {
                let slot = node.named.len();
                node.named.push(NamedChild {
                    property: property.clone(),
                    index: *index,
                    props: props.clone(),
                    node: ComponentNode::new("Pending"),
                });
                node.pending.push(PendingChild {
                    slot: PendingSlot::Named(slot),
                    template: template.clone(),
                });
            }
        }
    }
}

/// Converts a value into one component child.
pub trait IntoChild {
    /// Convert this value into a child.
    fn into_child(self) -> Child;
}

impl IntoChild for ComponentNode {
    fn into_child(self) -> Child {
        Child::Node(self)
    }
}

impl IntoChild for Child {
    fn into_child(self) -> Child {
        self
    }
}

impl IntoChild for ChildTemplate {
    fn into_child(self) -> Child {
        Child::Template(self)
    }
}

impl<B> IntoChild for B
where
    B: ComponentBuilder<Props = B> + Clone + 'static,
{
    fn into_child(self) -> Child {
        if self.builds_without_await() {
            let state = self.create_state(&self);
            Child::Node(self.build(&self, &state))
        } else {
            Child::Template(ChildTemplate::from_builder(self.clone(), self))
        }
    }
}

/// Converts a value into a list of component children.
pub trait IntoChildren {
    /// Convert this value into children.
    fn into_children(self) -> Vec<Child>;
}

impl IntoChildren for () {
    fn into_children(self) -> Vec<Child> {
        Vec::new()
    }
}

impl IntoChildren for Child {
    fn into_children(self) -> Vec<Child> {
        vec![self]
    }
}

impl IntoChildren for ComponentNode {
    fn into_children(self) -> Vec<Child> {
        vec![Child::Node(self)]
    }
}

impl IntoChildren for ChildTemplate {
    fn into_children(self) -> Vec<Child> {
        vec![Child::Template(self)]
    }
}

impl<C: IntoChild> IntoChildren for Vec<C> {
    fn into_children(self) -> Vec<Child> {
        self.into_iter().map(IntoChild::into_child).collect()
    }
}

impl<C: IntoChild, const N: usize> IntoChildren for [C; N] {
    fn into_children(self) -> Vec<Child> {
        self.into_iter().map(IntoChild::into_child).collect()
    }
}

macro_rules! tuple_children {
    ($($type:ident),+ $(,)?) => {
        impl<$($type: IntoChild),+> IntoChildren for ($($type,)+) {
            #[allow(non_snake_case, reason = "tuple element names are type parameters")]
            fn into_children(self) -> Vec<Child> {
                let ($($type,)+) = self;
                vec![$($type.into_child()),+]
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tuples_become_children() {
        let children = (
            ComponentNode::new("Text").with_props(json!({"value": "a"})),
            ComponentNode::new("Button").with_props(json!({"label": "b"})),
        )
            .into_children();

        assert_eq!(children.len(), 2);
        match &children[0] {
            Child::Node(node) => assert_eq!(node.component_type, "Text"),
            Child::Template(_) => panic!("a node child must stay a node"),
        }
    }

    #[test]
    fn templates_keep_their_slot() {
        let node = ComponentNode::new("Column");
        let mut node = node;
        Child::Template(ChildTemplate::new(|| async { ComponentNode::new("Text") }))
            .push_to(&mut node);

        assert_eq!(node.children.len(), 1);
        assert_eq!(node.children[0].component_type, "Pending");
        assert_eq!(node.pending.len(), 1);
        assert!(matches!(node.pending[0].slot, PendingSlot::Position(0)));
    }
}
