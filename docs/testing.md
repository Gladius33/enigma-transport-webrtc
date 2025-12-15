# Testing strategy

The crate ships with deterministic tests that do not require real WebRTC negotiation. Unit tests run entirely against `MockTransport`, which mirrors the async interface and error semantics while using Tokio channels under the hood.

## Why no WebRTC tests?
Establishing a WebRTC session in CI requires ICE gathering, STUN/TURN reachability, and often platform-specific permissions, which are brittle in headless environments. Instead, the mock ensures `Transport` semantics stay stable and that consumers can rely on ordering, bounded queues, and error signaling. Integration tests that exercise `WebRtcTransport` should run in higher-level projects where signaling and network dependencies are available.

## Covered scenarios
- Bidirectional delivery guarantees and ordering.
- Trait-object usage to confirm `Transport` is object-safe.
- Closing behavior for both senders and receivers.
- Negative flows like queue overflow, send on closed, and recv on closed.

Developers integrating the real transport are encouraged to add their own end-to-end tests once signaling and deployment-specific requirements are known.
