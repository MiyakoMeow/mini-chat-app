use crate::models::{Device, WebSocketMessage};
use anyhow::Result;
use futures_util::SinkExt;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::{interval, timeout};
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};

/// WebSocket连接包装
type WebSocketStream =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// WebSocket客户端服务
pub struct WebSocketClient {
    connections: Arc<Mutex<HashMap<String, WebSocketStream>>>,
}

impl Default for WebSocketClient {
    fn default() -> Self {
        Self::new()
    }
}

impl WebSocketClient {
    /// 创建WebSocket客户端服务
    pub fn new() -> Self {
        Self {
            connections: Arc::new(Mutex::new(HashMap::new())),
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
            match timeout(Duration::from_secs(10), connect_async(&ws_url)).await {
                Ok(Ok((ws_stream, _))) => {
                    let mut connections = self.connections.lock().await;
                    connections.insert(device_key.clone(), ws_stream);

                    // 启动心跳任务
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

        // 获取连接并发送消息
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

    /// 启动心跳检测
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

    /// 关闭指定设备的连接
    pub async fn close_connection(&self, device_key: &str) -> Result<()> {
        let mut connections = self.connections.lock().await;
        if let Some(mut ws_stream) = connections.remove(device_key) {
            let _ = ws_stream.close(None).await;
        }
        Ok(())
    }
}
