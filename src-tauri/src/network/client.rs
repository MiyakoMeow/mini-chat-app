use crate::models::{Device, WebSocketMessage};
use anyhow::Result;
use futures_util::SinkExt;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{oneshot, Mutex};
use tokio::time::{interval, timeout};
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};

type WebSocketStream =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// WebSocket客户端服务
pub struct WebSocketClient {
    connections: Arc<Mutex<HashMap<String, WebSocketStream>>>,
    pending_acks: Arc<Mutex<HashMap<String, oneshot::Sender<bool>>>>,
}

impl Default for WebSocketClient {
    fn default() -> Self {
        Self::new()
    }
}

impl WebSocketClient {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(Mutex::new(HashMap::new())),
            pending_acks: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn send_message_with_ack(
        &self,
        to_device: &Device,
        ws_message: &WebSocketMessage,
        ack_id: &str,
    ) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        {
            let mut pending = self.pending_acks.lock().await;
            pending.insert(ack_id.to_string(), tx);
        }

        let send_result = self.send_message(to_device, ws_message).await;

        match timeout(Duration::from_secs(10), rx).await {
            Ok(Ok(true)) => {
                tracing::debug!("消息 {} 已送达", ack_id);
                send_result
            }
            Ok(Ok(false)) => {
                let mut pending = self.pending_acks.lock().await;
                pending.remove(ack_id);
                send_result.and(Err(anyhow::anyhow!("消息确认失败")))
            }
            Ok(Err(_)) => {
                let mut pending = self.pending_acks.lock().await;
                pending.remove(ack_id);
                send_result.and(Err(anyhow::anyhow!("接收确认失败")))
            }
            Err(_) => {
                let mut pending = self.pending_acks.lock().await;
                pending.remove(ack_id);
                send_result.and(Err(anyhow::anyhow!("消息确认超时")))
            }
        }
    }

    pub async fn handle_ack(&self, ack_id: &str) {
        let mut pending = self.pending_acks.lock().await;
        if let Some(tx) = pending.remove(ack_id) {
            let _ = tx.send(true);
        }
    }

    pub async fn send_message(
        &self,
        to_device: &Device,
        ws_message: &WebSocketMessage,
    ) -> Result<()> {
        let device_key = format!("{}:{}", to_device.ip_address, to_device.port);
        let ws_url = format!("ws://{}:{}", to_device.ip_address, to_device.port);

        let needs_connection = {
            let connections = self.connections.lock().await;
            !connections.contains_key(&device_key)
        };

        if needs_connection {
            match timeout(Duration::from_secs(10), connect_async(&ws_url)).await {
                Ok(Ok((ws_stream, _))) => {
                    let mut connections = self.connections.lock().await;
                    connections.insert(device_key.clone(), ws_stream);
                    self.start_keepalive(device_key.clone()).await;
                }
                Ok(Err(e)) => {
                    return Err(anyhow::anyhow!("WebSocket连接超时 {}: {}", ws_url, e));
                }
                Err(e) => {
                    return Err(anyhow::anyhow!("WebSocket连接失败 {}: {}", ws_url, e));
                }
            }
        }

        let mut connections = self.connections.lock().await;
        if let Some(ws_stream) = connections.get_mut(&device_key) {
            let json = serde_json::to_string(ws_message)?;
            ws_stream
                .send(WsMessage::Text(json.into()))
                .await
                .map_err(|e| anyhow::anyhow!("发送消息失败: {}", e))?;
        }

        Ok(())
    }

    async fn start_keepalive(&self, device_key: String) {
        let connections = Arc::clone(&self.connections);

        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(30));

            loop {
                interval.tick().await;

                let mut connections = connections.lock().await;
                if let Some(ws_stream) = connections.get_mut(&device_key) {
                    if ws_stream
                        .send(WsMessage::Ping(vec![].into()))
                        .await
                        .is_err()
                    {
                        tracing::warn!("心跳失败，关闭连接: {}", device_key);
                        connections.remove(&device_key);
                        break;
                    }
                } else {
                    break;
                }
            }
        });
    }

    pub async fn close_connection(&self, device_key: &str) -> Result<()> {
        let mut connections = self.connections.lock().await;
        if let Some(mut ws_stream) = connections.remove(device_key) {
            let _ = ws_stream.close(None).await;
        }
        Ok(())
    }
}
