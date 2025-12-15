use bytes::Bytes;

use crate::mock::MockTransport;
use crate::traits::Transport;

#[tokio::test(flavor = "current_thread")]
async fn mock_transport_delivers_messages() {
    let (sender, receiver) = MockTransport::pair(8);
    let payload_one = Bytes::from_static(b"first");
    let payload_two = Bytes::from_static(b"second");
    sender.send(payload_one.clone()).await.unwrap();
    sender.send(payload_two.clone()).await.unwrap();
    let first = receiver.recv().await.unwrap();
    let second = receiver.recv().await.unwrap();
    assert_eq!(first, payload_one);
    assert_eq!(second, payload_two);
}

#[tokio::test(flavor = "current_thread")]
async fn mock_transport_trait_object_usage() {
    let (sender, receiver) = MockTransport::pair(4);
    let transport: Box<dyn Transport + Send + Sync> = Box::new(sender);
    let payload = Bytes::from_static(b"trait");
    transport.send(payload.clone()).await.unwrap();
    let received = receiver.recv().await.unwrap();
    assert_eq!(received, payload);
}

#[tokio::test(flavor = "current_thread")]
async fn mock_transport_close_stops_channels() {
    let (sender, receiver) = MockTransport::pair(2);
    sender.close().await.unwrap();
    let send_err = sender.send(Bytes::from_static(b"data")).await.unwrap_err();
    assert_eq!(send_err, crate::error::EnigmaTransportError::ChannelClosed);
    let recv_err = receiver.recv().await.unwrap_err();
    assert_eq!(recv_err, crate::error::EnigmaTransportError::ChannelClosed);
}
