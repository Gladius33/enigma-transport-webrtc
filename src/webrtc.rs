use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use bytes::Bytes;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TrySendError;
use tokio::sync::Mutex;

use crate::config::WebRtcConfig;
use crate::error::EnigmaTransportError;
use crate::traits::{Transport, TransportFactory};
use crate::types::TransportResult;

use webrtc::api::interceptor_registry::register_default_interceptors;
use webrtc::api::media_engine::MediaEngine;
use webrtc::api::APIBuilder;
use webrtc::data_channel::data_channel_message::DataChannelMessage;
use webrtc::data_channel::RTCDataChannel;
use webrtc::ice_transport::ice_candidate::RTCIceCandidateInit;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::interceptor::registry::Registry;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::sdp::sdp_type::RTCSdpType;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::peer_connection::RTCPeerConnection;

pub struct WebRtcTransport {
    peer_connection: RTCPeerConnection,
    data_channel: Arc<RTCDataChannel>,
    inbound: Mutex<mpsc::Receiver<Bytes>>,
    overflowed: Arc<AtomicBool>,
    closed: Arc<AtomicBool>,
}

#[derive(Clone)]
pub struct WebRtcTransportBuilder {
    config: WebRtcConfig,
}

impl WebRtcTransportBuilder {
    pub fn new() -> Self {
        Self {
            config: WebRtcConfig::default(),
        }
    }

    pub fn with_config(mut self, config: WebRtcConfig) -> Self {
        self.config = config;
        self
    }

    pub fn config_mut(&mut self) -> &mut WebRtcConfig {
        &mut self.config
    }

    pub fn config(&self) -> &WebRtcConfig {
        &self.config
    }

    pub async fn build(self) -> TransportResult<WebRtcTransport> {
        WebRtcTransport::initialize(self.config).await
    }
}

#[async_trait]
impl TransportFactory for WebRtcTransportBuilder {
    async fn create(&self) -> TransportResult<Box<dyn Transport + Send + Sync>> {
        let transport = WebRtcTransport::initialize(self.config.clone()).await?;
        Ok(Box::new(transport))
    }
}

impl WebRtcTransport {
    pub async fn new(config: WebRtcConfig) -> TransportResult<Self> {
        WebRtcTransport::initialize(config).await
    }

    async fn initialize(config: WebRtcConfig) -> TransportResult<Self> {
        let mut media_engine = MediaEngine::default();
        media_engine.register_default_codecs()?;
        let mut registry = Registry::new();
        registry = register_default_interceptors(registry, &mut media_engine)?;
        let api = APIBuilder::new()
            .with_media_engine(media_engine)
            .with_interceptor_registry(registry)
            .build();
        let rtc_config = RTCConfiguration {
            ice_servers: vec![RTCIceServer {
                urls: config.ice_servers.clone(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let peer_connection = api.new_peer_connection(rtc_config).await?;
        let data_channel = peer_connection
            .create_data_channel(&config.data_channel_label, None)
            .await?;
        let (tx, rx) = mpsc::channel(config.channel_capacity);
        let overflowed = Arc::new(AtomicBool::new(false));
        let inbound = Mutex::new(rx);
        let queue_flag = overflowed.clone();
        let closed = Arc::new(AtomicBool::new(false));
        let close_flag = closed.clone();
        data_channel.on_close(Box::new(move || {
            let flag = close_flag.clone();
            Box::pin(async move {
                flag.store(true, Ordering::SeqCst);
            })
        }));
        data_channel.on_message(Box::new(move |message: DataChannelMessage| {
            let sender = tx.clone();
            let flag = queue_flag.clone();
            Box::pin(async move {
                if message.is_string {
                    return;
                }
                match sender.try_send(message.data) {
                    Ok(_) => {}
                    Err(TrySendError::Full(_)) => {
                        flag.store(true, Ordering::SeqCst);
                    }
                    Err(TrySendError::Closed(_)) => {}
                }
            })
        }));
        Ok(Self {
            peer_connection,
            data_channel,
            inbound,
            overflowed,
            closed,
        })
    }

    fn ensure_open(&self) -> TransportResult<()> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(EnigmaTransportError::ChannelClosed);
        }
        if self.overflowed.load(Ordering::SeqCst) {
            return Err(EnigmaTransportError::QueueOverflow);
        }
        Ok(())
    }

    fn sdp_from_string(
        &self,
        sdp: &str,
        kind: RTCSdpType,
    ) -> TransportResult<RTCSessionDescription> {
        if sdp.trim().is_empty() {
            return Err(EnigmaTransportError::InvalidSdp);
        }
        let mut desc = RTCSessionDescription::default();
        desc.sdp_type = kind;
        desc.sdp = sdp.to_string();
        Ok(desc)
    }

    pub async fn create_offer(&self) -> TransportResult<String> {
        self.ensure_open()?;
        let offer = self.peer_connection.create_offer(None).await?;
        let sdp = offer.sdp.clone();
        self.peer_connection.set_local_description(offer).await?;
        Ok(sdp)
    }

    pub async fn accept_offer(&self, offer_sdp: &str) -> TransportResult<String> {
        self.ensure_open()?;
        let offer = self.sdp_from_string(offer_sdp, RTCSdpType::Offer)?;
        self.peer_connection.set_remote_description(offer).await?;
        let answer = self.peer_connection.create_answer(None).await?;
        let sdp = answer.sdp.clone();
        self.peer_connection.set_local_description(answer).await?;
        Ok(sdp)
    }

    pub async fn accept_answer(&self, answer_sdp: &str) -> TransportResult<()> {
        self.ensure_open()?;
        let answer = self.sdp_from_string(answer_sdp, RTCSdpType::Answer)?;
        self.peer_connection.set_remote_description(answer).await?;
        Ok(())
    }

    pub async fn add_ice_candidate(&self, candidate_json: &str) -> TransportResult<()> {
        self.ensure_open()?;
        if candidate_json.trim().is_empty() {
            return Err(EnigmaTransportError::InvalidCandidate);
        }
        let candidate: RTCIceCandidateInit = serde_json::from_str(candidate_json)
            .map_err(|_| EnigmaTransportError::InvalidCandidate)?;
        self.peer_connection.add_ice_candidate(candidate).await?;
        Ok(())
    }
}

#[async_trait]
impl Transport for WebRtcTransport {
    async fn send(&self, data: Bytes) -> TransportResult<()> {
        self.ensure_open()?;
        self.data_channel.send(&data).await?;
        Ok(())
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
        self.data_channel.close().await?;
        self.peer_connection.close().await?;
        let mut receiver = self.inbound.lock().await;
        receiver.close();
        Ok(())
    }
}
