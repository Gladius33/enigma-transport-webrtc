use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use bytes::Bytes;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::Mutex;

use crate::error::EnigmaTransportError;
use crate::traits::Transport;
use crate::types::TransportResult;

pub struct MockTransport {
    inbound: Mutex<mpsc::Receiver<Bytes>>,
    outbound: Mutex<Option<mpsc::Sender<Bytes>>>,
    closed: AtomicBool,
}

impl MockTransport {
    pub fn pair(capacity: usize) -> (Self, Self) {
        let capacity = capacity.max(1);
        let (a_tx, a_rx) = mpsc::channel(capacity);
        let (b_tx, b_rx) = mpsc::channel(capacity);
        let first = Self::new(a_rx, b_tx);
        let second = Self::new(b_rx, a_tx);
        (first, second)
    }

    fn new(inbound: mpsc::Receiver<Bytes>, outbound: mpsc::Sender<Bytes>) -> Self {
        Self {
            inbound: Mutex::new(inbound),
            outbound: Mutex::new(Some(outbound)),
            closed: AtomicBool::new(false),
        }
    }

    fn ensure_open(&self) -> TransportResult<()> {
        if self.closed.load(Ordering::SeqCst) {
            Err(EnigmaTransportError::ChannelClosed)
        } else {
            Ok(())
        }
    }
}

#[async_trait]
impl Transport for MockTransport {
    async fn send(&self, data: Bytes) -> TransportResult<()> {
        self.ensure_open()?;
        let outbound = self.outbound.lock().await;
        let sender = outbound
            .as_ref()
            .ok_or(EnigmaTransportError::ChannelClosed)?;
        match sender.try_send(data) {
            Ok(_) => Ok(()),
            Err(TrySendError::Full(_)) => Err(EnigmaTransportError::QueueOverflow),
            Err(TrySendError::Closed(_)) => Err(EnigmaTransportError::ChannelClosed),
        }
    }

    async fn recv(&self) -> TransportResult<Bytes> {
        self.ensure_open()?;
        let mut receiver = self.inbound.lock().await;
        match receiver.recv().await {
            Some(data) => Ok(data),
            None => Err(EnigmaTransportError::ChannelClosed),
        }
    }

    async fn close(&self) -> TransportResult<()> {
        if self.closed.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let mut outbound = self.outbound.lock().await;
        outbound.take();
        let mut receiver = self.inbound.lock().await;
        receiver.close();
        Ok(())
    }
}
