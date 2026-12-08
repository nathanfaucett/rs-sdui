# 10: WebSocket transport

**What to build:** `WsTransport` implementing `Transport` trait over `tokio-tungstenite`. Serializes `TransportMessage::Update(Vec<ComponentMessage>)` to JSON frames, deserializes inbound. Connects local renderer to remote renderer (server). Handles reconnection policy at application layer (transport is single-attempt). Integrates with `ReactiveInstance` test harness when run against real server.

**Blocked by:** 04-in-memory-transport-and-test-harness

**Status:** ready-for-agent

- [ ] `WsTransport::connect(url) -> Result<Self, Error>`
- [ ] `send(msg)` encodes `TransportMessage` to JSON, sends binary frame
- [ ] `receive()` decodes JSON frame to `TransportMessage`, handles ping/pong
- [ ] `close()` sends close frame, waits for ack
- [ ] Error types: `WsError { transport, operation, cause }`
- [ ] Integration: client `ReactiveInstance` + `WsTransport` → server `A2uiRenderer` round-trip
- [ ] Reconnection: transport is single-attempt; app owns retry loop with backoff
