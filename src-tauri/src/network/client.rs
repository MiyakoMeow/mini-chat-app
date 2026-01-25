use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};
use futures_util::{SinkExt, StreamExt};
use crate::models::{Device, WebSocketMessage};
use crate::utils::crypto::CryptoService;

/// WebSocket客户端服务
pub struct WebSocketClient {
    connections: Arc<Mutex<HashMap<String, tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>>>>,
    crypto_service: Arc<CryptoService>,
}

impl WebSocketClient {
    /// 创建WebSocket客户端服务
    pub fn new(crypto_service: Arc<CryptoService>) -> Self {
        Self {
            connections: Arc::new(Mutex::new(HashMap::new())),
            crypto_service,
        }
    }

    /// 发送消息到指定设备
    pub async fn send_message(
        &self,
        to_device: &Device,
        ws_message: &WebSocketMessage,
    ) -> Result<()> {
        let device_key = format!("{}:{}", to_device.ip_address, to_device.port);
        let ws_url = format!("ws://{}:{}", to_device.ip_address, to_device.port);

        let mut connections = self.connections.lock().await;

        if !connections.contains_key(&device_key) {
            drop(connections);

            let (ws_stream, _) = connect_async(&ws_url).await
                .map_err(|e| anyhow::anyhow!("WebSocket连接失败 {}: {}", ws_url, e))?;

            let mut connections = self.connections.lock().await;
            connections.insert(device_key.clone(), ws_stream);
        }

        if let Some(ws_stream) = connections.get_mut(&device_key) {
            let json = serde_json::to_string(ws_message)?;
            ws_stream.send(WsMessage::Text(json)).await
                .map_err(|e| anyhow::anyhow!("发送消息失败: {}", e))?;
        }

        Ok(())
    }

    /// 关闭指定设备的连接
    pub async fn close_connection(&self, device_key: &str) -> Result<()> {
        let mut connections = self.connections.lock().await;
        if let Some(mut ws_stream) = connections.remove(device_key) {
            let _ = ws_stream.close(None).await;
        }
        Ok(())
    }
}
