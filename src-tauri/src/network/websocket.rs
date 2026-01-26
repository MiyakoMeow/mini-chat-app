use crate::models::{Message, WebSocketMessage};
use crate::services::{ChatService, DeviceService, FileService};
use crate::utils::crypto::CryptoService;
use anyhow::Result;
use futures_util::StreamExt;
use serde_json;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::{broadcast, Mutex};
use tokio_tungstenite::{accept_async, tungstenite::Message as WsMessage};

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
                        )
                        .await;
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
        clients: Arc<
            Mutex<HashMap<String, tokio_tungstenite::WebSocketStream<tokio::net::TcpStream>>>,
        >,
        message_sender: broadcast::Sender<Message>,
        device_service: Arc<DeviceService>,
        chat_service: Arc<ChatService>,
        crypto_service: Arc<CryptoService>,
    ) {
        let (mut sender, mut receiver) = {
            let mut clients = clients.lock().await;
            if let Some(client) = clients.remove(&client_id) {
                client.split()
            } else {
                return;
            }
        };

        while let Some(msg) = receiver.next().await {
            match msg {
                Ok(WsMessage::Text(text)) => {
                    if text.contains("\"type\":\"ack\"") {
                        if let Ok(ack_msg) =
                            serde_json::from_str::<crate::models::WebSocketMessage>(&text)
                        {
                            if let Some(ack_id) = &ack_msg.ack_id {
                                tracing::debug!("收到 ACK: {}", ack_id);
                            }
                        }
                    } else if let Ok(ws_msg) = serde_json::from_str::<WebSocketMessage>(&text) {
                        match self
                            .process_websocket_message(
                                &ws_msg,
                                &device_service,
                                &chat_service,
                                &crypto_service,
                            )
                            .await
                        {
                            Ok(message) => {
                                let _ = message_sender.send(message);

                                let ack = WebSocketMessage {
                                    r#type: "ack".to_string(),
                                    from: ws_msg.to.clone(),
                                    to: ws_msg.from.clone(),
                                    message_type: String::new(),
                                    encrypted_data: String::new(),
                                    timestamp: chrono::Utc::now().timestamp(),
                                    file_size: None,
                                    sender_http_port: None,
                                    sender_ip: None,
                                    signature: String::new(),
                                    ack_id: ws_msg.ack_id.clone(),
                                };

                                let ack_json = serde_json::to_string(&ack).unwrap_or_default();
                                use futures_util::SinkExt;
                                if let Err(e) = sender.send(WsMessage::Text(ack_json.into())).await
                                {
                                    tracing::error!("发送 ACK 失败: {}", e);
                                }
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

        // 验证签名（使用设备的签名公钥）
        let message_data = serde_json::to_vec(&ws_msg)?;

        if !crypto_service.verify_signature(
            &device.signing_public_key,
            &message_data,
            &ws_msg.signature,
        )? {
            tracing::warn!("消息签名验证失败，可能存在篡改");
            return Err(anyhow::anyhow!("消息签名验证失败"));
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
            if let (Some(http_port), Some(sender_ip)) =
                (ws_msg.sender_http_port, ws_msg.sender_ip.as_ref())
            {
                // 从发送方的HTTP服务下载文件
                let url = format!("http://{}:{}/file/{}", sender_ip, http_port, content_str);

                // 添加重试机制
                let mut local_file_id = None;
                for attempt in 0..3 {
                    match reqwest::get(&url).await {
                        Ok(response) => match response.bytes().await {
                            Ok(file_data) => {
                                let extension = Self::extract_extension(&content_str);
                                match self
                                    .file_service
                                    .save_file(file_data.to_vec(), extension)
                                    .await
                                {
                                    Ok(file_id) => {
                                        local_file_id = Some(file_id);
                                        break;
                                    }
                                    Err(e) => {
                                        tracing::error!(
                                            "保存文件失败 (尝试 {}/3): {}",
                                            attempt + 1,
                                            e
                                        );
                                        if attempt == 2 {
                                            return Err(anyhow::anyhow!("文件保存失败，已重试3次"));
                                        }
                                    }
                                }
                            }
                            Err(e) => {
                                tracing::error!("下载文件失败 (尝试 {}/3): {}", attempt + 1, e);
                                if attempt == 2 {
                                    return Err(anyhow::anyhow!("文件下载失败，已重试3次"));
                                }
                            }
                        },
                        Err(e) => {
                            tracing::error!("HTTP请求失败 (尝试 {}/3): {}", attempt + 1, e);
                            if attempt == 2 {
                                return Err(anyhow::anyhow!("HTTP请求失败，已重试3次"));
                            }
                        }
                    }

                    // 等待后重试
                    tokio::time::sleep(tokio::time::Duration::from_millis(
                        500 * (attempt + 1) as u64,
                    ))
                    .await;
                }

                local_file_id
            } else {
                return Err(anyhow::anyhow!(
                    "文件消息缺少必要的网络信息（HTTP端口或IP地址）"
                ));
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
            // 确定用于加密的公钥所属UUID
            // 如果消息是发给本机的，使用发送者的公钥（因为消息来自发送者）
            let target_uuid = if message.to_uuid == self.device_service.get_local_uuid() {
                &message.from_uuid
            } else {
                &message.to_uuid
            };

            // 将消息转换为 WebSocket 格式
            let shared_key = match self.crypto_service.derive_shared_key(
                &self
                    .device_service
                    .get_device(target_uuid)
                    .await?
                    .public_key,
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

            let encrypted_data = self
                .crypto_service
                .encrypt(content.as_bytes(), &shared_key)?;

            // 创建不包含签名的消息
            let unsigned_message = WebSocketMessage {
                r#type: "message".to_string(),
                from: message.from_uuid.clone(),
                to: message.to_uuid.clone(),
                message_type: message.message_type.clone().into(),
                encrypted_data,
                timestamp: message.timestamp.timestamp(),
                file_size: message.file_size,
                sender_ip: None,
                sender_http_port: None,
                signature: String::new(),
                ack_id: None,
            };

            // 对不包含签名的消息进行签名
            let message_json = serde_json::to_string(&unsigned_message)?;
            let signature = self
                .crypto_service
                .sign(message_json.as_bytes())
                .unwrap_or_else(|| {
                    tracing::warn!("签名生成失败，使用空签名");
                    String::new()
                });

            let signed_message = WebSocketMessage {
                signature,
                ..unsigned_message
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
