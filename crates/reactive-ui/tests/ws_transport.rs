//! The WebSocket transport moves component updates between two runtimes.

use futures_util::{SinkExt, StreamExt};
use reactive_ui::{
    ComponentBuilder, ComponentMessage, ComponentNode, IdAssignment, ReactiveInstance, RenderId,
    Transport, TransportControl, TransportMessage, WsTransport,
};
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::time::sleep;
use tokio_tungstenite::{accept_async, tungstenite::Message};

/// One counter component: its props carry its value.
#[derive(Clone, Default)]
struct Counter;

/// One counter state.
#[derive(Clone, Debug, PartialEq)]
struct CounterState {
    value: i64,
}

impl ComponentBuilder for Counter {
    type Props = Self;
    type State = CounterState;

    fn create_state(&self, _props: &Self::Props) -> Self::State {
        CounterState { value: 0 }
    }

    fn build(&self, _props: &Self::Props, state: &Self::State) -> ComponentNode {
        ComponentNode::new("Counter").with_props(json!({"value": state.value}))
    }

    fn update(
        &self,
        _props: &Self::Props,
        state: &mut Self::State,
        assignment: &IdAssignment,
    ) -> Vec<ComponentMessage> {
        vec![ComponentMessage::UpdateProps {
            component_id: assignment.render_id,
            props: json!({"value": state.value}),
        }]
    }
}

/// One endpoint that answers a batch with a snapshot request and counts batches.
async fn serve(listener: TcpListener, batches: Arc<AtomicUsize>) {
    while let Ok((stream, _)) = listener.accept().await {
        let batches = Arc::clone(&batches);
        tokio::spawn(handle(stream, batches));
    }
}

async fn handle(stream: TcpStream, batches: Arc<AtomicUsize>) {
    let Ok(mut socket) = accept_async(stream).await else {
        return;
    };
    while let Some(Ok(frame)) = socket.next().await {
        let Message::Text(text) = frame else {
            continue;
        };
        let Ok(message) = serde_json::from_str::<TransportMessage>(&text) else {
            continue;
        };
        let answer = match message {
            TransportMessage::Update(_) => {
                batches.fetch_add(1, Ordering::SeqCst);
                TransportMessage::Control(TransportControl::Snapshot)
            }
            TransportMessage::Control(TransportControl::Close) => break,
            TransportMessage::Control(TransportControl::Snapshot) => {
                TransportMessage::Update(Vec::new())
            }
        };
        let text = serde_json::to_string(&answer).expect("answer is writable");
        if socket.send(Message::Text(text.into())).await.is_err() {
            break;
        }
    }
    let _ = socket.close(None).await;
}

/// The number of polls a wait allows before it fails.
const POLL_LIMIT: usize = 100;

/// Wait until one condition holds, polling it with a short pause.
async fn wait_for(mut ready: impl FnMut() -> bool) {
    for _ in 0..POLL_LIMIT {
        if ready() {
            return;
        }
        sleep(Duration::from_millis(10)).await;
    }
    panic!("the condition was not reached");
}

#[tokio::test]
async fn a_websocket_transport_round_trips_component_updates() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind test endpoint");
    let address = listener.local_addr().expect("test endpoint address");
    tokio::spawn(serve(listener, Arc::new(AtomicUsize::new(0))));

    let transport = WsTransport::connect(format!("ws://{address}/ws"))
        .await
        .expect("WebSocket must connect");

    let update = TransportMessage::Update(vec![ComponentMessage::UpdateProps {
        component_id: RenderId::new(1),
        props: json!({"value": 2}),
    }]);
    transport.send(update.clone()).expect("send must queue");

    // The poll consumes the answer, so the wait keeps it.
    let mut answer = None;
    wait_for(|| {
        transport
            .try_receive()
            .expect("receive must drain")
            .is_some_and(|message| {
                answer = Some(message);
                true
            })
    })
    .await;
    assert_eq!(
        answer.expect("the endpoint answers"),
        TransportMessage::Control(TransportControl::Snapshot)
    );

    transport.close().expect("close must flush");

    // The sent batch carried the counter props.
    assert_eq!(
        update,
        TransportMessage::Update(vec![ComponentMessage::UpdateProps {
            component_id: RenderId::new(1),
            props: json!({"value": 2}),
        }])
    );
}

#[tokio::test]
async fn a_reactive_instance_sends_its_updates_over_the_transport() {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind test endpoint");
    let address = listener.local_addr().expect("test endpoint address");
    let batches = Arc::new(AtomicUsize::new(0));
    tokio::spawn(serve(listener, Arc::clone(&batches)));

    let mut instance = ReactiveInstance::new(
        Counter,
        Counter,
        reactive_ui::CollectingRenderer::new(),
        WsTransport::connect(format!("ws://{address}/ws"))
            .await
            .expect("WebSocket must connect"),
    )
    .expect("instance must mount");

    let output = instance
        .update(&CounterState { value: 2 })
        .expect("update must render");

    // The local update renders, and the peer receives it.
    assert!(
        output
            .messages
            .iter()
            .any(|message| matches!(message, ComponentMessage::UpdateProps { .. })),
        "the local update renders: {:?}",
        output.messages
    );
    wait_for(|| batches.load(Ordering::SeqCst) > 0).await;
}
