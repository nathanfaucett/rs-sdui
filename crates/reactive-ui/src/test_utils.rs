//! Assertions for standard A2UI JSON messages.

use serde_json::Value;

fn assert_message(messages: &[Value], key: &str) {
    assert!(
        messages.iter().any(|message| message.get(key).is_some()),
        "expected an A2UI `{key}` message in {messages:#?}"
    );
}

/// Assert that messages contain `createSurface`.
///
/// # Panics
///
/// Panics when no matching message exists.
pub fn assert_create_surface(messages: &[Value]) {
    assert_message(messages, "createSurface");
}

/// Assert that messages contain `updateComponents`.
///
/// # Panics
///
/// Panics when no matching message exists.
pub fn assert_update_components(messages: &[Value]) {
    assert_message(messages, "updateComponents");
}

/// Assert that messages contain `updateDataModel`.
///
/// # Panics
///
/// Panics when no matching message exists.
pub fn assert_update_data_model(messages: &[Value]) {
    assert_message(messages, "updateDataModel");
}

/// Assert that messages contain `callAgentFunction`.
///
/// # Panics
///
/// Panics when no matching message exists.
pub fn assert_function_call(messages: &[Value]) {
    assert_message(messages, "callAgentFunction");
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn assertions_find_standard_message_variants() {
        assert_create_surface(&[json!({"createSurface": {}})]);
        assert_update_components(&[json!({"updateComponents": {}})]);
        assert_update_data_model(&[json!({"updateDataModel": {}})]);
        assert_function_call(&[json!({"callAgentFunction": {}})]);
    }

    #[test]
    #[should_panic(expected = "expected an A2UI `createSurface` message")]
    fn assertion_reports_missing_variant() {
        assert_create_surface(&[json!({"updateComponents": {}})]);
    }
}
