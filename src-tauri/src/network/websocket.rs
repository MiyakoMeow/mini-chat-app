use anyhow::Result;
use tokio::net::TcpListener;
use tokio_tungstenite::{accept_async, tungstenite::Message as WsMessage};
use futures_util::StreamExt;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::{broadcast, Mutex};
use serde_json;
use crate::models::{WebSocketMessage, Message};
use crate::services::{ChatService, DeviceService, FileService};
use crate::utils::crypto::CryptoService;

/// WebSocket服务
#[derive(Clone)]
pub struct WebSocketService {
    clients: Arc<Mutex<HashMap<String, tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>>>>,
    message_sender: broadcast::Sender<Message>,
    device_service: Arc<DeviceService>,
    chat_service: Arc<ChatService>,
    crypto_service: Arc<CryptoService>,
    file_service: Arc<FileService>,
}

impl WebSocketService {
    /// 创建WebSocket服务
    pub fn new(
        device_service: Arc<DeviceService>,
        chat_service: Arc<ChatService>,
        crypto_service: Arc<CryptoService>,
        file_service: Arc<FileService>,
    ) -> (Self, broadcast::Receiver<Message>) {
        let (message_sender, message_receiver) = broadcast::channel(1000);

        let service = Self {
            clients: Arc::new(Mutex::new(HashMap::new())),
            message_sender,
            device_service,
            chat_service,
            crypto_service,
            file_service,
        };

        (service, message_receiver)
    }
    
    /// 启动WebSocket服务
    pub async fn start(&self, port: u16) -> Result<()> {
        let addr = format!("0.0.0.0:{}", port);
        let listener = TcpListener::bind(&addr).await?;

        tracing::info!("WebSocket服务启动在: {}", addr);

        while let Ok((stream, addr)) = listener.accept().await {
            let clients = Arc::clone(&self.clients);
            let message_sender = self.message_sender.clone();
            let device_service = Arc::clone(&self.device_service);
            let chat_service = Arc::clone(&self.chat_service);
            let crypto_service = Arc::clone(&self.crypto_service);
            let file_service = Arc::clone(&self.file_service);

            tokio::spawn(async move {
                match accept_async(stream).await {
                    Ok(ws_stream) => {
                        let client_uuid = addr.to_string();

                        // 添加客户端
                        {
                            let mut clients = clients.lock().await;
                            clients.insert(client_uuid.clone(), ws_stream);
                        }

                        tracing::info!("客户端连接: {}", client_uuid);

                        // 创建临时的WebSocketService实例用于处理消息
                        let temp_service = Self {
                            clients: clients.clone(),
                            message_sender: message_sender.clone(),
                            device_service: device_service.clone(),
                            chat_service: chat_service.clone(),
                            crypto_service: crypto_service.clone(),
                            file_service: file_service.clone(),
                        };

                        // 处理消息
                        Self::handle_client(
                            &temp_service,
                            client_uuid,
                            Arc::clone(&clients),
                            message_sender,
                            device_service,
                            chat_service,
                            crypto_service,
                        ).await;
                    }
                    Err(e) => {
                        tracing::error!("WebSocket握手失败: {}", e);
                    }
                }
            });
        }

        Ok(())
    }
    
    /// 处理客户端连接
    async fn handle_client(
        &self,
        client_id: String,
        clients: Arc<Mutex<HashMap<String, tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>>>>,
        message_sender: broadcast::Sender<Message>,
        device_service: Arc<DeviceService>,
        chat_service: Arc<ChatService>,
        crypto_service: Arc<CryptoService>,
    ) {
        let mut receiver = {
            let mut clients = clients.lock().await;
            if let Some(client) = clients.remove(&client_id) {
                client.split().1
            } else {
                return;
            }
        };

        while let Some(msg) = receiver.next().await {
            match msg {
                Ok(WsMessage::Text(text)) => {
                    if let Ok(ws_msg) = serde_json::from_str::<WebSocketMessage>(&text) {
                        match self.process_websocket_message(
                            &ws_msg,
                            &device_service,
                            &chat_service,
                            &crypto_service,
                        ).await {
                            Ok(message) => {
                                // 广播消息给所有客户端
                                let _ = message_sender.send(message);
                            }
                            Err(e) => {
                                tracing::error!("处理WebSocket消息失败: {}", e);
                            }
                        }
                    }
                }
                Ok(WsMessage::Close(_)) => {
                    tracing::info!("客户端断开连接: {}", client_id);
                    break;
                }
                Err(e) => {
                    tracing::error!("WebSocket错误: {}", e);
                    break;
                }
                _ => {}
            }
        }

        // 移除客户端
        {
            let mut clients = clients.lock().await;
            clients.remove(&client_id);
        }
    }

    /// 处理WebSocket消息
    async fn process_websocket_message(
        &self,
        ws_msg: &WebSocketMessage,
        device_service: &Arc<DeviceService>,
        chat_service: &Arc<ChatService>,
        crypto_service: &Arc<CryptoService>,
    ) -> Result<Message> {
        // 获取发送者设备
        let device = device_service.get_device(&ws_msg.from).await?;

        // 验证签名
        if let Some(ref signature) = ws_msg.signature {
            let message_data = serde_json::to_vec(&ws_msg)?;

            if !crypto_service.verify_signature(&device.public_key, &message_data, signature)? {
                tracing::warn!("消息签名验证失败，可能存在篡改");
                // 返回错误拒绝接收该消息
                return Err(anyhow::anyhow!("消息签名验证失败"));
            }
        } else {
            tracing::warn!("收到的消息缺少签名");
        }

        // 解密消息
        let shared_key = crypto_service.derive_shared_key(&device.public_key)?;
        let decrypted_data = crypto_service.decrypt(&ws_msg.encrypted_data, &shared_key)?;

        // 解析消息内容
        let content_str = String::from_utf8(decrypted_data)?;

        // 判断是否为文件消息
        let message_type = crate::models::MessageType::from(ws_msg.message_type.as_str());

        // 如果是文件消息，从发送方的HTTP服务下载文件
        let file_path = if message_type != crate::models::MessageType::Text {
            if let (Some(http_port), Some(sender_ip)) = (ws_msg.sender_http_port, ws_msg.sender_ip.as_ref()) {
                // 从发送方的HTTP服务下载文件
                let url = format!("http://{}:{}/file/{}", sender_ip, http_port, content_str);
                match reqwest::get(&url).await {
                    Ok(response) => {
                        match response.bytes().await {
                            Ok(file_data) => {
                                // 提取文件扩展名
                                let extension = Self::extract_extension(&content_str);
                                // 保存到本地文件服务
                                match self.file_service.save_file(file_data.to_vec(), extension).await {
                                    Ok(local_file_id) => Some(local_file_id),
                                    Err(e) => {
                                        tracing::error!("保存文件失败: {}", e);
                                        Some(content_str.clone())
                                    }
                                }
                            }
                            Err(e) => {
                                tracing::error!("下载文件失败: {}", e);
                                Some(content_str.clone())
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("HTTP请求失败: {}", e);
                        Some(content_str.clone())
                    }
                }
            } else {
                Some(content_str.clone())
            }
        } else {
            None
        };

        let message = Message {
            id: None,
            conversation_uuid: chat_service.get_conversation_uuid(&ws_msg.from, &ws_msg.to),
            from_uuid: ws_msg.from.clone(),
            to_uuid: ws_msg.to.clone(),
            message_type: message_type.clone(),
            content: if message_type == crate::models::MessageType::Text {
                Some(content_str.clone())
            } else {
                None
            },
            file_path,
            file_size: ws_msg.file_size,
            encrypted_content: ws_msg.encrypted_data.clone(),
            timestamp: chrono::DateTime::from_timestamp(ws_msg.timestamp, 0)
                .unwrap_or_else(chrono::Utc::now),
            is_read: false,
        };

        // 保存消息
        chat_service.save_message(&message).await?;

        Ok(message)
    }

    /// 从文件ID提取扩展名
    fn extract_extension(file_id: &str) -> &str {
        file_id.split('.').next_back().unwrap_or("dat")
    }
    
    /// 发送消息到所有客户端
    pub async fn broadcast_message(&self, message: &Message) -> Result<()> {
        let mut clients = self.clients.lock().await;

        for (client_uuid, client) in clients.iter_mut() {
            // 获取目标设备的公钥
            let target_uuid = if message.to_uuid == self.device_service.get_local_uuid() {
                // 如果是发给本机的消息，则发送给所有客户端
                continue;
            } else {
                &message.to_uuid
            };

            // 将消息转换为 WebSocket 格式
            let shared_key = match self.crypto_service.derive_shared_key(
                &self.device_service.get_device(target_uuid).await?.public_key
            ) {
                Ok(key) => key,
                Err(e) => {
                    tracing::error!("派生共享密钥失败: {}", e);
                    continue;
                }
            };

            let content = if message.message_type == crate::models::MessageType::Text {
                message.content.as_deref().unwrap_or("")
            } else {
                message.file_path.as_deref().unwrap_or("")
            };

            let encrypted_data = self.crypto_service.encrypt(content.as_bytes(), &shared_key)?;

            let ws_message = WebSocketMessage {
                r#type: "message".to_string(),
                from: message.from_uuid.clone(),
                to: message.to_uuid.clone(),
                message_type: message.message_type.clone().into(),
                encrypted_data,
                timestamp: message.timestamp.timestamp(),
                file_size: message.file_size,
                sender_ip: None,
                sender_http_port: None,
                signature: None,
            };

            // 生成消息签名
            let message_json = serde_json::to_string(&ws_message)?;
            let signature = self.crypto_service.sign(message_json.as_bytes());

            let signed_message = WebSocketMessage {
                signature,
                ..ws_message
            };

            let message_json = serde_json::to_string(&signed_message)?;

            use futures_util::SinkExt;
            if let Err(e) = client.send(WsMessage::Text(message_json.into())).await {
                tracing::error!("发送消息到客户端 {} 失败: {}", client_uuid, e);
            }
        }

        Ok(())
    }
}