//! Transport adapters for component updates.

use crate::builder::ComponentMessage;
use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

/// Messages exchanged between component runtimes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
pub enum TransportMessage {
    /// A batch of component updates.
    Update(Vec<ComponentMessage>),
    /// A transport-level control message.
    Control(TransportControl),
}

/// Control operations understood by every transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TransportControl {
    /// Request a fresh renderer snapshot.
    Snapshot,
    /// Close the transport after queued messages are consumed.
    Close,
}

/// Error reported by a transport operation.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("transport {operation} failed: {cause}")]
pub struct TransportError {
    operation: &'static str,
    cause: String,
}

impl TransportError {
    fn new(operation: &'static str, cause: impl Into<String>) -> Self {
        Self {
            operation,
            cause: cause.into(),
        }
    }
}

/// Non-blocking message transport used by synchronous component updates.
pub trait Transport: Send + Sync {
    /// Queue a message for the remote endpoint.
    ///
    /// # Errors
    ///
    /// Returns an error when the remote endpoint is closed.
    fn send(&self, message: TransportMessage) -> Result<(), TransportError>;

    /// Return the next inbound message, or `None` when no message is ready.
    ///
    /// # Errors
    ///
    /// Returns an error when the inbound channel cannot be read.
    fn try_receive(&self) -> Result<Option<TransportMessage>, TransportError>;

    /// Close the outbound channel after queued messages.
    ///
    /// # Errors
    ///
    /// Returns an error when the transport cannot be closed.
    fn close(&self) -> Result<(), TransportError>;
}

/// A pair of cross-connected, non-blocking in-memory channels.
#[derive(Debug)]
pub struct InMemoryTransport {
    sender: UnboundedSender<TransportMessage>,
    receiver: Mutex<UnboundedReceiver<TransportMessage>>,
}

impl InMemoryTransport {
    /// Create the local and remote endpoints of an in-memory connection.
    #[must_use]
    pub fn pair() -> (Self, Self) {
        let (local_sender, remote_receiver) = unbounded();
        let (remote_sender, local_receiver) = unbounded();
        (
            Self {
                sender: local_sender,
                receiver: Mutex::new(local_receiver),
            },
            Self {
                sender: remote_sender,
                receiver: Mutex::new(remote_receiver),
            },
        )
    }
}

impl Transport for InMemoryTransport {
    fn send(&self, message: TransportMessage) -> Result<(), TransportError> {
        self.sender
            .unbounded_send(message)
            .map_err(|error| TransportError::new("send", error.to_string()))
    }

    fn try_receive(&self) -> Result<Option<TransportMessage>, TransportError> {
        let mut receiver = self
            .receiver
            .lock()
            .map_err(|error| TransportError::new("receive", error.to_string()))?;
        Ok(receiver.try_next().ok().flatten())
    }

    fn close(&self) -> Result<(), TransportError> {
        let _ = self
            .sender
            .unbounded_send(TransportMessage::Control(TransportControl::Close));
        self.sender.close_channel();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::RenderId;
    use serde_json::json;

    fn update() -> TransportMessage {
        TransportMessage::Update(vec![ComponentMessage::UpdateProps {
            component_id: RenderId::new(1),
            props: json!({"value": 2}),
        }])
    }

    #[test]
    fn pair_routes_messages_in_both_directions() {
        let (local, remote) = InMemoryTransport::pair();

        local.send(update()).unwrap();
        assert_eq!(remote.try_receive().unwrap(), Some(update()));

        remote
            .send(TransportMessage::Control(TransportControl::Snapshot))
            .unwrap();
        assert_eq!(
            local.try_receive().unwrap(),
            Some(TransportMessage::Control(TransportControl::Snapshot))
        );
    }

    #[test]
    fn empty_endpoint_returns_none() {
        let (local, _remote) = InMemoryTransport::pair();
        assert_eq!(local.try_receive().unwrap(), None);
    }

    #[test]
    fn close_flushes_queued_messages_before_closing() {
        let (local, remote) = InMemoryTransport::pair();
        local.send(update()).unwrap();
        local.close().unwrap();

        assert_eq!(remote.try_receive().unwrap(), Some(update()));
        assert_eq!(
            remote.try_receive().unwrap(),
            Some(TransportMessage::Control(TransportControl::Close))
        );
        assert_eq!(remote.try_receive().unwrap(), None);
        assert!(local.send(update()).is_err());
    }
}

/// A transport with no peer. Sends are accepted and dropped.
///
/// Applications that own their whole loop, such as an in-process server or a
/// test harness, use this so updates never fail on a missing endpoint.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoopTransport;

impl Transport for NoopTransport {
    fn send(&self, _message: TransportMessage) -> Result<(), TransportError> {
        Ok(())
    }

    fn try_receive(&self) -> Result<Option<TransportMessage>, TransportError> {
        Ok(None)
    }

    fn close(&self) -> Result<(), TransportError> {
        Ok(())
    }
}
