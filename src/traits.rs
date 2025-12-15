use async_trait::async_trait;
use bytes::Bytes;

use crate::types::TransportResult;

#[async_trait]
pub trait Transport: Send + Sync {
    async fn send(&self, data: Bytes) -> TransportResult<()>;
    async fn recv(&self) -> TransportResult<Bytes>;
    async fn close(&self) -> TransportResult<()>;
}

#[async_trait]
pub trait TransportFactory: Send + Sync {
    async fn create(&self) -> TransportResult<Box<dyn Transport + Send + Sync>>;
}
