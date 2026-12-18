use a2ui::{
    AgentToRendererMessage, CallAgentFunction, CallAgentFunctionMessage, Component, CreateSurface,
    DataModel, FunctionError, FunctionResponse, ProtocolVersion, RendererToAgentMessage,
    UpdateComponents, UpdateDataModel,
};
use reactive_ui::{
    ComponentMessage, ComponentNode, ComponentNodeData, ErasedReactive, FunctionCall,
    FunctionResult, IdAssignment, Reactive, RenderError, RenderId, RenderInput, RenderOutput,
    Renderer,
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::hash::BuildHasher;

/// One standard A2UI message in either direction.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum A2uiMessage {
    /// Agent-to-renderer surface updates and responses.
    Agent(AgentToRendererMessage),
    /// Renderer-to-agent calls and events.
    Renderer(RendererToAgentMessage),
}

/// Pure translation between component messages and standard A2UI messages.
#[derive(Clone, Debug)]
pub struct A2uiRenderer {
    surface_id: String,
    catalog_id: String,
    allow_orphan_components: bool,
    /// Component declarations of the catalogs the surface mounts, by name.
    components: HashMap<String, Value>,
}

impl A2uiRenderer {
    /// Create a renderer for one surface and its default catalog.
    #[must_use]
    pub fn new(surface_id: impl Into<String>, catalog_id: impl Into<String>) -> Self {
        Self {
            surface_id: surface_id.into(),
            catalog_id: catalog_id.into(),
            allow_orphan_components: true,
            components: HashMap::new(),
        }
    }

    /// The surface this renderer emits messages for.
    #[must_use]
    pub fn surface_id(&self) -> &str {
        &self.surface_id
    }

    /// Declare the catalogs the surface mounts.
    ///
    /// A layout component requires its child list, so an empty subtree still
    /// declares an empty list. A component that names its children through a
    /// property never receives one.
    #[must_use]
    pub fn with_catalogs(mut self, documents: impl IntoIterator<Item = Value>) -> Self {
        for document in documents {
            let Some(components) = document.get("components").and_then(Value::as_object) else {
                continue;
            };
            for (name, declaration) in components {
                self.components.insert(name.clone(), declaration.clone());
            }
        }
        self
    }

    /// Control whether remove and replace may orphan old component definitions.
    #[must_use]
    pub const fn allow_orphan_components(mut self, allow: bool) -> Self {
        self.allow_orphan_components = allow;
        self
    }

    #[allow(
        clippy::too_many_lines,
        reason = "message translation stays in one function"
    )]
    fn render_message(
        &self,
        message: ComponentMessage,
        assignment: &mut IdAssignment,
        output: &mut Vec<A2uiMessage>,
    ) -> Result<(), RenderError> {
        match message {
            ComponentMessage::UpdateProps {
                component_id,
                props,
            } => self.update_props(component_id, props, assignment, output)?,
            ComponentMessage::AddChild {
                parent_id,
                child,
                index,
            } => {
                let next_id = next_render_id(assignment);
                let parent = assignment
                    .find_by_id_mut(parent_id)
                    .ok_or(RenderError::ComponentNotFound(parent_id))?;
                if index > parent.children.len() {
                    return Err(RenderError::InvalidChildIndex(index));
                }
                let child_assignment =
                    assignment_from_data(&child, &parent.static_path, index, &mut { next_id });
                let child_node = from_data(child);
                let mut components = Vec::new();
                let mut data = Value::Object(Map::new());
                let child_assignment = render_node(
                    &child_node,
                    &child_assignment,
                    &self.components,
                    &mut components,
                    &mut data,
                )?;
                parent.children.insert(index, child_assignment);
                components.push(component_from_assignment(parent));
                output.push(agent(UpdateComponents::new(&self.surface_id, components)));
            }
            ComponentMessage::RemoveChild {
                parent_id,
                child_index,
            } => {
                self.require_orphans_allowed()?;
                let parent = assignment
                    .find_by_id_mut(parent_id)
                    .ok_or(RenderError::ComponentNotFound(parent_id))?;
                if child_index >= parent.children.len() {
                    return Err(RenderError::InvalidChildIndex(child_index));
                }
                parent.children.remove(child_index);
                output.push(agent(UpdateComponents::new(
                    &self.surface_id,
                    [component_from_assignment(parent)],
                )));
            }
            ComponentMessage::ReplaceChild {
                parent_id,
                index,
                child,
            } => {
                self.require_orphans_allowed()?;
                let next_id = next_render_id(assignment);
                let parent = assignment
                    .find_by_id_mut(parent_id)
                    .ok_or(RenderError::ComponentNotFound(parent_id))?;
                if index >= parent.children.len() {
                    return Err(RenderError::InvalidChildIndex(index));
                }
                let child_assignment =
                    assignment_from_data(&child, &parent.static_path, index, &mut { next_id });
                let child_node = from_data(child);
                let mut components = Vec::new();
                let mut data = Value::Object(Map::new());
                let child_assignment = render_node(
                    &child_node,
                    &child_assignment,
                    &self.components,
                    &mut components,
                    &mut data,
                )?;
                parent.children[index] = child_assignment;
                components.push(component_from_assignment(parent));
                output.push(agent(UpdateComponents::new(&self.surface_id, components)));
            }
            ComponentMessage::MoveChild {
                parent_id,
                from_index,
                to_index,
            } => {
                let parent = assignment
                    .find_by_id_mut(parent_id)
                    .ok_or(RenderError::ComponentNotFound(parent_id))?;
                if from_index >= parent.children.len() || to_index >= parent.children.len() {
                    return Err(RenderError::InvalidChildIndex(to_index));
                }
                let child = parent.children.remove(from_index);
                parent.children.insert(to_index, child);
                output.push(agent(UpdateComponents::new(
                    &self.surface_id,
                    [component_from_assignment(parent)],
                )));
            }
            ComponentMessage::UpdateData { path, value } => {
                self.update_data(&path, value, output);
            }
            ComponentMessage::ReplaceSubtree { component_id, node } => {
                self.require_orphans_allowed()?;
                let existing = assignment
                    .find_by_id(component_id)
                    .ok_or(RenderError::ComponentNotFound(component_id))?
                    .clone();
                let next_id = next_render_id(assignment);
                let (parent_path, slot) = split_static_path(&existing.static_path);
                let mut rebuilt = assignment_from_data(&node, &parent_path, slot, &mut { next_id });
                rebuilt.render_id = existing.render_id;
                rebuilt.static_path.clone_from(&existing.static_path);
                rebuilt.slot_key.clone_from(&existing.slot_key);
                let target = assignment
                    .find_by_id_mut(component_id)
                    .ok_or(RenderError::ComponentNotFound(component_id))?;
                let mut components = Vec::new();
                let mut data = Value::Object(Map::new());
                let rebuilt = render_node(
                    &from_data(node),
                    &rebuilt,
                    &self.components,
                    &mut components,
                    &mut data,
                )?;
                *target = rebuilt;
                output.push(agent(UpdateComponents::new(&self.surface_id, components)));
            }
            ComponentMessage::CallFunction {
                correlation_id,
                call,
            } => self.call_function(&correlation_id, call, output)?,
            ComponentMessage::FunctionResponse {
                correlation_id,
                result,
            } => Self::function_response(&correlation_id, result, output),
        }
        Ok(())
    }

    fn update_props(
        &self,
        component_id: RenderId,
        props: Value,
        assignment: &mut IdAssignment,
        output: &mut Vec<A2uiMessage>,
    ) -> Result<(), RenderError> {
        let node = assignment
            .find_by_id_mut(component_id)
            .ok_or(RenderError::ComponentNotFound(component_id))?;
        node.props = props;
        output.push(agent(UpdateComponents::new(
            &self.surface_id,
            [component_from_assignment(node)],
        )));
        Ok(())
    }

    fn update_data(&self, path: &str, value: Value, output: &mut Vec<A2uiMessage>) {
        let update = if path.is_empty() || path == "/" {
            UpdateDataModel::root(&self.surface_id, value)
        } else {
            UpdateDataModel::new(&self.surface_id, data_path(path), value)
        };
        output.push(A2uiMessage::Agent(update.into_message()));
    }

    fn call_function(
        &self,
        correlation_id: &str,
        call: FunctionCall,
        output: &mut Vec<A2uiMessage>,
    ) -> Result<(), RenderError> {
        let catalog_id = call.catalog_id.unwrap_or_else(|| self.catalog_id.clone());
        let args = call
            .args
            .as_object()
            .cloned()
            .ok_or_else(|| RenderError::Other("function args must be an object".into()))?;
        let mut function_call = a2ui::FunctionCall::new(call.name).catalog_id(catalog_id);
        for (name, value) in args {
            function_call = function_call.arg(name, value);
        }
        let call = CallAgentFunction::new(&self.surface_id, correlation_id, function_call)
            .map_err(|error| RenderError::Other(error.to_string()))?;
        output.push(A2uiMessage::Renderer(
            RendererToAgentMessage::CallAgentFunction(CallAgentFunctionMessage {
                version: ProtocolVersion::V1_0,
                call_agent_function: call,
            }),
        ));
        Ok(())
    }

    fn function_response(
        correlation_id: &str,
        result: FunctionResult,
        output: &mut Vec<A2uiMessage>,
    ) {
        let response = if result.success {
            FunctionResponse::success(correlation_id, result.value.unwrap_or(Value::Null))
        } else {
            FunctionResponse::failure(
                correlation_id,
                result.error.unwrap_or_else(|| FunctionError {
                    code: "FUNCTION_ERROR".to_string(),
                    message: "function call failed".to_string(),
                }),
            )
        };
        output.push(A2uiMessage::Agent(response.into_agent_message()));
    }

    fn require_orphans_allowed(&self) -> Result<(), RenderError> {
        if self.allow_orphan_components {
            Ok(())
        } else {
            Err(RenderError::Other(
                "remove and replace require allow_orphan_components".into(),
            ))
        }
    }
}

impl Renderer<ErasedReactive> for A2uiRenderer {
    type Message = A2uiMessage;

    fn surface_id(&self) -> Option<&str> {
        Some(self.surface_id.as_str())
    }

    fn render(&self, input: RenderInput) -> Result<RenderOutput<Self::Message>, RenderError> {
        let mut assignment = input.assignment;
        let mut messages = Vec::new();
        for message in input.messages {
            self.render_message(message, &mut assignment, &mut messages)?;
        }
        Ok(RenderOutput::new(messages, assignment))
    }

    fn snapshot(
        &self,
        root: &ComponentNode<ErasedReactive>,
        assignment: IdAssignment,
    ) -> Result<RenderOutput<Self::Message>, RenderError> {
        let (components, assignment, data_model) = build_tree(root, &assignment, &self.components)?;
        let surface = CreateSurface::new(&self.surface_id, &self.catalog_id)
            .components(components)
            .data_model(data_model)
            .into_message();
        Ok(RenderOutput::new(
            vec![A2uiMessage::Agent(surface)],
            assignment,
        ))
    }
}

/// Whether one component type declares a required `children` property.
fn requires_child_list(
    component_type: &str,
    layouts: &HashMap<String, Value, impl BuildHasher>,
) -> bool {
    layouts
        .get(component_type)
        .and_then(|declaration| declaration.get("required"))
        .and_then(Value::as_array)
        .is_some_and(|required| required.iter().any(|name| name == "children"))
}

/// Build a flat A2UI component tree and enrich its ID assignment with live props.
///
/// # Errors
///
/// Returns an error when the node and assignment trees differ or a data path is invalid.
pub fn build_tree(
    root: &ComponentNode,
    assignment: &IdAssignment,
    layouts: &HashMap<String, Value, impl BuildHasher>,
) -> Result<(Vec<Component>, IdAssignment, DataModel), RenderError> {
    let mut components = Vec::new();
    let mut data = Value::Object(Map::new());
    let assignment = render_node(root, assignment, layouts, &mut components, &mut data)?;
    let Value::Object(data_model) = data else {
        return Err(RenderError::Other(
            "the root data model must be an object".into(),
        ));
    };
    Ok((components, assignment, DataModel(data_model)))
}

#[allow(
    clippy::too_many_lines,
    reason = "one function builds the whole flat component list"
)]
fn render_node(
    node: &ComponentNode,
    assignment: &IdAssignment,
    layouts: &HashMap<String, Value, impl BuildHasher>,
    components: &mut Vec<Component>,
    data: &mut Value,
) -> Result<IdAssignment, RenderError> {
    if node.children.len() != assignment.children.len()
        || node.named.len() != assignment.named.len()
    {
        return Err(RenderError::Other(format!(
            "component {} ({}) at {} has {} children and {} named children, but its assignment has {} and {}",
            node.component_type,
            assignment.render_id,
            assignment.static_path,
            node.children.len(),
            node.named.len(),
            assignment.children.len(),
            assignment.named.len()
        )));
    }
    let mut result = assignment.clone();
    result.component_type.clone_from(&node.component_type);
    let mut props = node.props.as_object().cloned().unwrap_or_default();
    for binding in &node.reactive_bindings {
        let path = data_path(&binding.path);
        let property = binding.property.as_deref().unwrap_or(&binding.path);
        props.insert(property.to_string(), json!({"@path": path}));
        insert_data_value(data, &path, binding.source.to_value())?;
    }
    result.props = Value::Object(props.clone());
    // A layout component requires its child list, so an empty subtree still
    // declares an empty list. A component that names its children through a
    // property never receives one.
    if !node.children.is_empty() || requires_child_list(&node.component_type, layouts) {
        props.insert(
            "children".to_string(),
            Value::Array(
                assignment
                    .children
                    .iter()
                    .map(|child| Value::String(a2ui_id(child)))
                    .collect(),
            ),
        );
    }
    for (named, named_assignment) in node.named.iter().zip(&assignment.named) {
        let id = a2ui_id(&named_assignment.assignment);
        match named.index {
            None => {
                props.insert(named.property.clone(), Value::String(id));
            }
            Some(index) => {
                let entries = props
                    .entry(named.property.clone())
                    .or_insert_with(|| Value::Array(Vec::new()));
                let Value::Array(entries) = entries else {
                    return Err(RenderError::Other(format!(
                        "property {} must be a child-reference array",
                        named.property
                    )));
                };
                let mut entry = named.props.as_object().cloned().unwrap_or_default();
                entry.insert("child".to_string(), Value::String(id));
                let entry = Value::Object(entry);
                if index < entries.len() {
                    entries[index] = entry;
                } else {
                    entries.push(entry);
                }
            }
        }
    }
    props.insert("id".to_string(), Value::String(a2ui_id(assignment)));
    props.insert(
        "component".to_string(),
        Value::String(node.component_type.clone()),
    );
    components.push(Component(props));
    result.children = node
        .children
        .iter()
        .zip(&assignment.children)
        .map(|(child, child_assignment)| {
            render_node(child, child_assignment, layouts, components, data)
        })
        .collect::<Result<_, _>>()?;
    result.named = node
        .named
        .iter()
        .zip(&assignment.named)
        .map(|(named, named_assignment)| {
            let mut assignment = named_assignment.clone();
            assignment.props = named.props.clone();
            assignment.assignment = render_node(
                &named.node,
                &named_assignment.assignment,
                layouts,
                components,
                data,
            )?;
            Ok::<_, RenderError>(assignment)
        })
        .collect::<Result<_, _>>()?;
    Ok(result)
}

fn component_from_assignment(assignment: &IdAssignment) -> Component {
    let mut props = assignment.props.as_object().cloned().unwrap_or_default();
    if !assignment.children.is_empty() {
        props.insert(
            "children".to_string(),
            Value::Array(
                assignment
                    .children
                    .iter()
                    .map(|child| Value::String(a2ui_id(child)))
                    .collect(),
            ),
        );
    }
    insert_named_props(assignment, &mut props);
    props.insert("id".to_string(), Value::String(a2ui_id(assignment)));
    props.insert(
        "component".to_string(),
        Value::String(assignment.component_type.clone()),
    );
    Component(props)
}

fn insert_named_props(assignment: &IdAssignment, props: &mut Map<String, Value>) {
    for named in &assignment.named {
        let id = a2ui_id(&named.assignment);
        match named.index {
            None => {
                props.insert(named.property.clone(), Value::String(id));
            }
            Some(index) => {
                let entries = props
                    .entry(named.property.clone())
                    .or_insert_with(|| Value::Array(Vec::new()));
                if let Value::Array(entries) = entries {
                    let mut entry = named.props.as_object().cloned().unwrap_or_default();
                    entry.insert("child".to_string(), Value::String(id));
                    let entry = Value::Object(entry);
                    if index < entries.len() {
                        entries[index] = entry;
                    } else {
                        entries.push(entry);
                    }
                }
            }
        }
    }
}

fn assignment_from_data(
    node: &ComponentNodeData,
    parent_path: &str,
    index: usize,
    next_id: &mut u64,
) -> IdAssignment {
    let render_id = RenderId::new(*next_id);
    *next_id += 1;
    let slot_key = Some(format!("r{render_id}"));
    let mut assignment = IdAssignment::new_child(parent_path, index, slot_key, render_id);
    assignment.component_type.clone_from(&node.component_type);
    assignment.props = node.props.clone();
    assignment.children = node
        .children
        .iter()
        .enumerate()
        .map(|(child_index, child)| {
            assignment_from_data(child, &assignment.static_path, child_index, next_id)
        })
        .collect();
    assignment.named = node
        .named
        .iter()
        .map(|named| {
            let child = assignment_from_data(
                &named.node,
                &assignment.static_path,
                named.index.unwrap_or(0),
                next_id,
            );
            reactive_ui::NamedAssignment {
                property: named.property.clone(),
                index: named.index,
                props: named.props.clone(),
                assignment: child,
            }
        })
        .collect();
    assignment
}

fn from_data(node: ComponentNodeData) -> ComponentNode {
    ComponentNode {
        component_type: node.component_type,
        props: node.props,
        children: node.children.into_iter().map(from_data).collect(),
        reactive_bindings: Vec::new(),
        named: node
            .named
            .into_iter()
            .map(|named| reactive_ui::NamedChild {
                property: named.property,
                index: named.index,
                props: named.props,
                node: from_data(named.node),
            })
            .collect(),
        pending: Vec::new(),
        updater: None,
    }
}

fn next_render_id(assignment: &IdAssignment) -> u64 {
    assignment
        .all_ids()
        .iter()
        .map(RenderId::get)
        .max()
        .unwrap_or(0)
        + 1
}

fn a2ui_id(assignment: &IdAssignment) -> String {
    let mut id = "root".to_string();
    let suffix = assignment
        .static_path
        .strip_prefix("root")
        .unwrap_or_default();
    for segment in suffix.split('[').skip(1) {
        let key = segment.trim_end_matches(']');
        if key.chars().all(|character| character.is_ascii_digit()) {
            id.push_str("_i");
        } else {
            id.push_str("_k");
        }
        id.push_str(&key.replace(|character: char| !character.is_alphanumeric(), "_"));
    }
    id
}

fn data_path(path: &str) -> String {
    if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    }
}

fn insert_data_value(model: &mut Value, path: &str, value: Value) -> Result<(), RenderError> {
    let segments = path
        .trim_start_matches('/')
        .split('/')
        .filter(|segment| !segment.is_empty())
        .map(|segment| segment.replace("~1", "/").replace("~0", "~"))
        .collect::<Vec<_>>();
    if segments.is_empty() {
        if value.is_object() {
            *model = value;
            return Ok(());
        }
        return Err(RenderError::Other(
            "the root data model must be an object".into(),
        ));
    }
    let mut current = model;
    for segment in &segments[..segments.len() - 1] {
        if !current.is_object() {
            *current = Value::Object(Map::new());
        }
        current = current
            .as_object_mut()
            .expect("object initialized")
            .entry(segment.clone())
            .or_insert_with(|| Value::Object(Map::new()));
    }
    if !current.is_object() {
        *current = Value::Object(Map::new());
    }
    current
        .as_object_mut()
        .expect("object initialized")
        .insert(segments[segments.len() - 1].clone(), value);
    Ok(())
}

/**
 * Splits a static path into its parent path and the numeric slot index.
 */
fn split_static_path(path: &str) -> (String, usize) {
    path.rfind('[').map_or_else(
        || (path.to_owned(), 0),
        |open| {
            let slot = path[open + 1..].trim_end_matches(']');
            let index = slot.parse::<usize>().unwrap_or(0);
            (path[..open].to_owned(), index)
        },
    )
}

const fn agent(message: UpdateComponents) -> A2uiMessage {
    A2uiMessage::Agent(message.into_message())
}
