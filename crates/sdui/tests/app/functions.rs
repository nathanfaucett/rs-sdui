use a2ui::{Event, RendererToAgentMessage};
use futures::executor::block_on;
use sdui::function::{CatalogSet, Dispatch, RendererMessageProcessor};
use sdui::{A2uiData, Application, Element, ViewScope};
use serde::Serialize;

use crate::support::{CATALOG_ID, button, column, text};

#[derive(A2uiData, Default, Serialize)]
struct Counter {
    count: i32,
}

fn view(scope: ViewScope<Counter>) -> Element {
    column((
        text(scope.paths().count()),
        button(text("Notify"), Event::new("notify")),
    ))
}

#[test]
fn function_processor_leaves_standard_events_unhandled_by_command_rpc() {
    block_on(async {
        let catalogs = CatalogSet::from_json(include_str!("../function/test_catalog.json"))
            .expect("the test catalog must compile offline");
        let processor = RendererMessageProcessor::new(catalogs);
        let message: RendererToAgentMessage = serde_json::from_value(serde_json::json!({
            "version": "1.0",
            "action": {
                "name": "notify",
                "surfaceId": "main",
                "sourceComponentId": "root_i1",
                "timestamp": "2026-11-23T00:00:00Z",
                "context": {}
            }
        }))
        .expect("the standard action must deserialize");

        let Dispatch::Unhandled(message @ RendererToAgentMessage::Action(_)) =
            processor.process(message).await
        else {
            panic!("an ordinary action must remain unhandled by function RPC");
        };

        let (mut app, _) = Application::new(CATALOG_ID, Counter::default(), view)
            .mount("main")
            .expect("the application must mount");
        let messages = app
            .handle_message(message)
            .await
            .expect("the standard event remains valid at the application boundary");
        assert_eq!(messages, Vec::new());
        assert_eq!(app.state().count, 0);
    });
}
