use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum EnigmaTransportError {
    #[error("webrtc error: {0}")]
    WebRtcError(String),
    #[error("invalid SDP offer or answer")]
    InvalidSdp,
    #[error("invalid ICE candidate")]
    InvalidCandidate,
    #[error("transport channel closed")]
    ChannelClosed,
    #[error("receive queue overflow")]
    QueueOverflow,
    #[error("invalid transport state")]
    InvalidState,
}

impl From<webrtc::Error> for EnigmaTransportError {
    fn from(value: webrtc::Error) -> Self {
        EnigmaTransportError::WebRtcError(value.to_string())
    }
}
