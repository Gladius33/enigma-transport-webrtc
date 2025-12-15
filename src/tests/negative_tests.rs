use bytes::Bytes;

use crate::error::EnigmaTransportError;
use crate::mock::MockTransport;
use crate::traits::Transport;

#[tokio::test(flavor = "current_thread")]
async fn send_on_closed_transport_fails() {
    let (sender, _receiver) = MockTransport::pair(2);
    sender.close().await.unwrap();
    let err = sender.send(Bytes::from_static(b"data")).await.unwrap_err();
    assert_eq!(err, EnigmaTransportError::ChannelClosed);
}

#[tokio::test(flavor = "current_thread")]
async fn recv_on_closed_transport_fails() {
    let (sender, receiver) = MockTransport::pair(2);
    sender.close().await.unwrap();
    let err = receiver.recv().await.unwrap_err();
    assert_eq!(err, EnigmaTransportError::ChannelClosed);
}

#[tokio::test(flavor = "current_thread")]
async fn queue_overflow_errors() {
    let (sender, _receiver) = MockTransport::pair(1);
    sender.send(Bytes::from_static(b"first")).await.unwrap();
    let err = sender
        .send(Bytes::from_static(b"second"))
        .await
        .unwrap_err();
    assert_eq!(err, EnigmaTransportError::QueueOverflow);
}
