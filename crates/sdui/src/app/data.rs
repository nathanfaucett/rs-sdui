use std::collections::{BTreeMap, BTreeSet};

use a2ui::{CreateSurface, DataModel, UpdateDataModel};
use serde_json::Value;

pub fn bindings(view: &CreateSurface) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    for component in view.components.as_deref().unwrap_or_default() {
        for value in component.0.values() {
            collect_value_bindings(value, &mut paths);
        }
    }
    paths
}

pub fn updates(
    surface_id: &str,
    previous: &DataModel,
    next: &DataModel,
    bindings: &BTreeSet<String>,
) -> Vec<UpdateDataModel> {
    let previous_model = model_value(previous);
    let next_model = model_value(next);
    let mut changes = BTreeMap::new();
    diff(&previous_model, &next_model, None, &mut changes);

    for path in bindings {
        if let Some(value) = next_model.pointer(path) {
            insert(&mut changes, Some(path.clone()), value.clone());
        } else {
            // A removed binding target needs replacement of an ancestor to remove it.
            insert(&mut changes, None, next_model.clone());
        }
    }

    changes
        .into_iter()
        .map(|(path, value)| {
            path.map_or_else(
                || UpdateDataModel::root(surface_id, next_model.clone()),
                |path| UpdateDataModel::new(surface_id, path, value),
            )
        })
        .collect()
}

fn model_value(model: &DataModel) -> Value {
    Value::Object(model.0.clone())
}

fn diff(
    previous: &Value,
    next: &Value,
    path: Option<String>,
    changes: &mut BTreeMap<Option<String>, Value>,
) {
    match (previous, next) {
        (Value::Object(previous), Value::Object(next)) => {
            if previous.keys().any(|key| !next.contains_key(key)) {
                // A2UI has no key-deletion operation. Replace the smallest parent object.
                insert(changes, path, Value::Object(next.clone()));
                return;
            }
            for (key, next_value) in next {
                let child_path = Some(child_path(path.as_deref(), key));
                if let Some(previous_value) = previous.get(key) {
                    diff(previous_value, next_value, child_path, changes);
                } else {
                    insert(changes, child_path, next_value.clone());
                }
            }
        }
        _ if previous != next => insert(changes, path, next.clone()),
        _ => {}
    }
}

fn child_path(parent: Option<&str>, key: &str) -> String {
    let key = key.replace('~', "~0").replace('/', "~1");
    parent.map_or_else(|| format!("/{key}"), |parent| format!("{parent}/{key}"))
}

fn insert(changes: &mut BTreeMap<Option<String>, Value>, path: Option<String>, value: Value) {
    if changes
        .keys()
        .any(|ancestor| is_ancestor(ancestor.as_deref(), path.as_deref()))
    {
        return;
    }
    changes.retain(|existing, _| !is_ancestor(path.as_deref(), existing.as_deref()));
    changes.insert(path, value);
}

fn is_ancestor(ancestor: Option<&str>, path: Option<&str>) -> bool {
    match (ancestor, path) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some(ancestor), Some(path)) => {
            ancestor == path
                || path
                    .strip_prefix(ancestor)
                    .is_some_and(|suffix| suffix.starts_with('/'))
        }
    }
}

fn collect_value_bindings(value: &Value, paths: &mut BTreeSet<String>) {
    match value {
        Value::Object(object) => {
            if let Some(path) = object.get("@path").and_then(Value::as_str)
                && path.starts_with('/')
            {
                paths.insert(path.to_owned());
            }
            for value in object.values() {
                collect_value_bindings(value, paths);
            }
        }
        Value::Array(values) => {
            for value in values {
                collect_value_bindings(value, paths);
            }
        }
        _ => {}
    }
}
