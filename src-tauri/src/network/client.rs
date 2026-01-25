use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};
use futures_util::SinkExt;
use crate::models::{Device, WebSocketMessage};
use crate::utils::crypto::CryptoService;

/// WebSocket连接包装
type WebSocketStream = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// WebSocket客户端服务
pub struct WebSocketClient {
    connections: Arc<Mutex<HashMap<String, WebSocketStream>>>,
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

        // 检查是否需要连接
        let needs_connection = {
            let connections = self.connections.lock().await;
            !connections.contains_key(&device_key)
        };

        if needs_connection {
            let (ws_stream, _) = connect_async(&ws_url).await
                .map_err(|e| anyhow::anyhow!("WebSocket连接失败 {}: {}", ws_url, e))?;

            let mut connections = self.connections.lock().await;
            connections.insert(device_key.clone(), ws_stream);
        }

        // 获取连接并发送消息
        let mut connections = self.connections.lock().await;
        if let Some(ws_stream) = connections.get_mut(&device_key) {
            let json = serde_json::to_string(ws_message)?;
            ws_stream.send(WsMessage::Text(json.into())).await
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
