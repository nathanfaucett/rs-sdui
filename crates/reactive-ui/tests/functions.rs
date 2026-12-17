use futures::executor::block_on;
use futures::future::ready;
use reactive_ui::{FunctionContext, FunctionHandler, FunctionRegistry, function};
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicI32, Ordering};

#[derive(Clone, Debug)]
struct AppContext {
    calls: Arc<AtomicI32>,
    increment: i32,
}

#[function(catalog = "server")]
async fn save_count(ctx: AppContext, value: i32) -> Result<i32, String> {
    ready(()).await;
    ctx.calls.fetch_add(1, Ordering::Relaxed);
    Ok(ctx.increment + value)
}

fn registry() -> FunctionRegistry<AppContext> {
    FunctionRegistry::collect_from_template([SaveCountFunction::new().registration()])
}

fn context() -> (AppContext, FunctionContext<AppContext>) {
    let app = AppContext {
        calls: Arc::new(AtomicI32::new(0)),
        increment: 2,
    };
    let context = FunctionContext::new("surface", "call-1", app.clone());
    (app, context)
}

#[test]
fn function_deserializes_typed_args_and_serializes_output() {
    let (app, context) = context();
    let result = block_on(registry().execute("server", "saveCount", json!({"value": 3}), context));

    assert!(result.success);
    assert_eq!(result.value, Some(json!(5)));
    assert_eq!(app.calls.load(Ordering::Relaxed), 1);
}

#[test]
fn function_reports_invalid_input() {
    let (app, context) = context();
    let result =
        block_on(registry().execute("server", "saveCount", json!({"value": "wrong"}), context));

    assert!(!result.success);
    assert!(result.error.is_some());
    assert_eq!(app.calls.load(Ordering::Relaxed), 0);
}

#[test]
fn function_observes_cancellation() {
    let (app, context) = context();
    context.cancel.cancel();
    let result = block_on(registry().execute("server", "saveCount", json!({"value": 3}), context));

    assert!(!result.success);
    assert_eq!(
        result.error.map(|error| error.message).as_deref(),
        Some("function call cancelled")
    );
    assert_eq!(app.calls.load(Ordering::Relaxed), 0);
}

#[test]
fn registry_is_per_mount_and_reports_unknown_functions() {
    let (_app, context) = context();
    let result = block_on(FunctionRegistry::default().execute(
        "server",
        "saveCount",
        json!({"value": 3}),
        context,
    ));

    assert!(!result.success);
    assert_eq!(
        result.error.map(|error| error.message).as_deref(),
        Some("unknown function server/saveCount")
    );
}
