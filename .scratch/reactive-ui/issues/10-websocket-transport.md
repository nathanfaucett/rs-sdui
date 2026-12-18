# 10: WebSocket transport

**What to build:** `WsTransport` implementing `Transport` trait over `tokio-tungstenite`. Serializes `TransportMessage::Update(Vec<ComponentMessage>)` to JSON frames, deserializes inbound. Connects local renderer to remote renderer (server). Handles reconnection policy at application layer (transport is single-attempt). Integrates with `ReactiveInstance` test harness when run against real server.

**Blocked by:** 04-in-memory-transport-and-test-harness

**Status:** done

- [x] `WsTransport::connect(url) -> Result<Self, Error>` (native only; WASM uses the transport of `@sdui/web`)
- [x] `send(msg)` encodes `TransportMessage` to one JSON text frame
- [x] `receive()` decodes one JSON text frame to `TransportMessage`, and answers a ping frame with a pong
- [x] `close()` sends one `Control::Close` frame and closes the socket
- [x] Error types: the existing `TransportError { operation, cause }` reports `connect`, `send`, `receive`, `encode`, and `decode`
- [x] Integration: a `ReactiveInstance` with a `WsTransport` sends its updates to a remote endpoint
- [x] Reconnection: the transport is single-attempt; the documented contract leaves the retry loop to the application
