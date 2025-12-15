# Public API

## Modules
- `config`: `WebRtcConfig` structure with builder-style setters for ICE servers, channel capacity, and data channel label.
- `error`: `EnigmaTransportError`, the shared error enum for all operations.
- `traits`: `Transport` and `TransportFactory` traits that hide implementation details.
- `webrtc`: `WebRtcTransport` and `WebRtcTransportBuilder` for real peer connections.
- `mock`: `MockTransport`, used for tests and examples.
- `types`: type aliases such as `TransportResult<T>`.

## Transport trait
```rust
#[async_trait]
pub trait Transport {
    async fn send(&self, data: Bytes) -> TransportResult<()>;
    async fn recv(&self) -> TransportResult<Bytes>;
    async fn close(&self) -> TransportResult<()>;
}
```

All methods are infallible in the sense that they do not panic; failures are reported through `TransportResult`.

## WebRtcTransport helpers
- `WebRtcTransportBuilder::new()` creates a builder with default config.
- `builder.with_config(config)` or the `WebRtcConfig` setters customize behavior.
- `builder.build().await` yields a `WebRtcTransport` implementing `Transport`.
- `create_offer`, `accept_offer`, `accept_answer`, and `add_ice_candidate` expose signaling artifacts as UTF-8 strings.

## Errors
`EnigmaTransportError` variants:
- `WebRtcError(String)`: direct error from the underlying `webrtc-rs` stack.
- `InvalidSdp`: offer or answer text was empty or malformed.
- `InvalidCandidate`: ICE candidate string was empty or failed JSON parsing.
- `ChannelClosed`: transport was closed or the peer disconnected.
- `QueueOverflow`: bounded receive queue exceeded capacity.
- `InvalidState`: reserved for situations such as calling signaling helpers in the wrong order.

Applications can match on these variants to implement retries, failovers, or logging strategies.
