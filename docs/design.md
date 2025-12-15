# Design Overview

enigma-transport-webrtc isolates WebRTC-specific concerns so the rest of an application can rely on a consistent byte transport interface. Signaling is explicitly external: the crate exposes SDP and ICE strings that higher layers must deliver. This keeps the library reusable across signaling topologies (HTTP, WebSocket, custom peer-to-peer, etc.).

## Core components
- `Transport` trait: asynchronous abstraction with `send`, `recv`, and `close` using `bytes::Bytes`. All implementations share a single error type so callers can branch on failures.
- `WebRtcTransport`: wraps `webrtc-rs` to configure a peer connection, attach default media engines/interceptors, and bootstrap a single data channel. It gathers binary messages, pushes them into a bounded Tokio MPSC queue, and enforces backpressure by surfacing `QueueOverflow` when the receiver lags.
- `MockTransport`: lightweight in-memory transport based on paired channels. It implements the same trait and is used for unit tests so CI does not depend on real browser stacks or ICE negotiation.

## Configuration
`WebRtcConfig` exposes:
- `ice_servers`: a list of STUN/TURN URLs passed to the peer connection.
- `channel_capacity`: number of messages buffered in the receive queue before `QueueOverflow` is raised.
- `data_channel_label`: label used when creating the WebRTC data channel.

The builder pattern (`WebRtcTransportBuilder`) lets applications clone and tweak configurations for multiple connections and also acts as a `TransportFactory` for dependency injection scenarios.

## Queue and backpressure
All incoming DataChannel frames are sent into a Tokio bounded channel. The queue enforces `channel_capacity` so that runaway producers cannot exhaust memory. Once the channel is full the transport flips a shared overflow flag; subsequent operations fail fast with `QueueOverflow` until the transport is closed, ensuring upper layers react instead of silently dropping data.

## Separation from signaling
The transport exposes methods for creating offers/answers and for injecting remote descriptions or ICE candidates, but it never sends or receives these artifacts on the network. Callers decide when and how to exchange them, which keeps the crate agnostic to deployment constraints and avoids bundling a signaling server.
