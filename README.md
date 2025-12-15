# enigma-transport-webrtc

A reusable WebRTC DataChannel transport layer that focuses on byte-level delivery. Signaling, encryption, and higher-level messaging are intentionally left to the embedding application. The crate exposes a small async trait abstraction so the WebRTC-backed transport can be swapped out for mocks in tests or alternative transports in the future.

## Features
- Async `Transport` trait for send/recv/close operations using `bytes::Bytes`
- Real WebRTC `RTCPeerConnection` with a single binary data channel
- Configurable ICE servers and bounded receive queue for backpressure
- Mock transport implementation for deterministic unit tests
- Error types that avoid panics and make invalid signaling inputs explicit

## Quickstart with the mock transport
```rust
use bytes::Bytes;
use enigma_transport_webrtc::{MockTransport, Transport};

#[tokio::main]
async fn main() {
    let (client, server) = MockTransport::pair(32);
    client.send(Bytes::from_static(b"hello"))
        .await
        .expect("mock send");
    let echoed = server.recv().await.expect("mock recv");
    assert_eq!(echoed, Bytes::from_static(b"hello"));
}
```

## Real WebRTC usage outline
1. Build a `WebRtcTransport` via `WebRtcTransportBuilder` (set ICE servers, capacity, channel label).
2. Create an SDP offer with `create_offer()` and send it through your custom signaling channel.
3. Feed remote offers or answers through `accept_offer()` / `accept_answer()`.
4. Exchange ICE candidates with `add_ice_candidate()` as they arrive.
5. Use the `Transport` methods to send and receive binary frames once the connection is established.

The library does not implement signaling, persistence, or encryption. It only moves opaque bytes.

## Documentation
- `docs/design.md`: architecture rationale, configuration, and queueing approach.
- `docs/api.md`: public surface, traits, builders, and errors.
- `docs/testing.md`: strategy behind the included unit tests and WebRTC limitations.

Run `cargo test` locally to validate the mock layer and abstraction.
