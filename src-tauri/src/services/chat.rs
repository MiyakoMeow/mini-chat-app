use crate::database::Database;
use crate::models::{Conversation, Message, WebSocketMessage};
use crate::network::WebSocketClient;
use crate::services::DeviceService;
use crate::utils::crypto::get_local_ip;
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

/// 聊天服务
pub struct ChatService {
    db: Arc<Mutex<Database>>,
    device_service: Arc<DeviceService>,
    websocket_client: Arc<Mutex<Option<WebSocketClient>>>,
}

impl ChatService {
    /// 创建聊天服务
    pub fn new(
        db: Arc<Mutex<Database>>,
        device_service: Arc<DeviceService>,
        websocket_client: Arc<Mutex<Option<WebSocketClient>>>,
    ) -> Result<Self> {
        Ok(Self {
            db,
            device_service,
            websocket_client,
        })
    }

    /// 保存消息
    pub async fn save_message(&self, message: &Message) -> Result<()> {
        let mut db = self.db.lock().await;
        db.save_message(message)?;
        Ok(())
    }

    /// 获取对话列表
    pub async fn get_conversations(&self) -> Result<Vec<Conversation>> {
        let db = self.db.lock().await;
        db.get_conversations()
    }

    /// 获取对话消息
    pub async fn get_messages(
        &self,
        conversation_uuid: &str,
        limit: Option<i64>,
    ) -> Result<Vec<Message>> {
        let db = self.db.lock().await;
        let mut messages = db.get_messages(conversation_uuid, limit)?;
        messages.reverse();
        Ok(messages)
    }

    /// 标记消息为已读
    pub async fn mark_messages_read(&self, conversation_uuid: &str) -> Result<()> {
        let mut db = self.db.lock().await;
        db.mark_messages_read(conversation_uuid)?;
        Ok(())
    }

    /// 生成对话UUID
    pub fn get_conversation_uuid(&self, local_uuid: &str, peer_uuid: &str) -> String {
        let mut uuids = [local_uuid.to_string(), peer_uuid.to_string()];
        uuids.sort();
        uuids.join("-")
    }

    /// 发送文本消息
    pub async fn send_text_message(&self, to_uuid: &str, content: &str) -> Result<Message> {
        let local_uuid = self.device_service.get_local_uuid();
        let conversation_uuid = self.get_conversation_uuid(local_uuid, to_uuid);

        // 获取接收者设备
        let device = self.device_service.get_device(to_uuid).await?;

        // 获取加密服务
        let crypto_service = self.device_service.get_crypto_service();

        // 加密消息
        let shared_key = crypto_service.derive_shared_key(&device.public_key)?;
        let encrypted_content = crypto_service.encrypt(content.as_bytes(), &shared_key)?;

        // 创建WebSocket消息（不包含签名）
        let ack_id = Uuid::new_v4().to_string();
        let unsigned_message = WebSocketMessage {
            r#type: "message".to_string(),
            from: local_uuid.to_string(),
            to: to_uuid.to_string(),
            message_type: "text".to_string(),
            encrypted_data: encrypted_content.clone(),
            timestamp: chrono::Utc::now().timestamp(),
            file_size: None,
            sender_http_port: None,
            sender_ip: None,
            signature: String::new(),
            ack_id: Some(ack_id.clone()),
        };

        // 对不包含签名的消息进行签名
        let message_json = serde_json::to_string(&unsigned_message)?;
        let signature = crypto_service
            .sign(message_json.as_bytes())
            .ok_or_else(|| anyhow::anyhow!("签名生成失败"))?;

        let ws_message = WebSocketMessage {
            signature,
            ..unsigned_message
        };

        // 发送WebSocket消息并等待确认
        if let Some(ws_client) = self.websocket_client.lock().await.as_ref() {
            if let Err(e) = ws_client
                .send_message_with_ack(&device, &ws_message, &ack_id)
                .await
            {
                tracing::error!("发送WebSocket消息失败: {}", e);
                return Err(anyhow::anyhow!("发送消息失败: {}", e));
            }
        }

        let message = Message {
            id: None,
            conversation_uuid,
            from_uuid: local_uuid.to_string(),
            to_uuid: to_uuid.to_string(),
            message_type: crate::models::MessageType::Text,
            content: Some(content.to_string()),
            file_path: None,
            file_size: None,
            encrypted_content,
            timestamp: chrono::Utc::now(),
            is_read: false,
        };

        self.save_message(&message).await?;

        Ok(message)
    }

    /// 发送文件消息
    pub async fn send_file_message(
        &self,
        to_uuid: &str,
        file_path: &str,
        file_size: i64,
        message_type: crate::models::MessageType,
    ) -> Result<Message> {
        let local_uuid = self.device_service.get_local_uuid();
        let conversation_uuid = self.get_conversation_uuid(local_uuid, to_uuid);

        // 获取接收者设备
        let device = self.device_service.get_device(to_uuid).await?;

        // 获取加密服务
        let crypto_service = self.device_service.get_crypto_service();

        // 加密文件路径作为消息内容
        let shared_key = crypto_service.derive_shared_key(&device.public_key)?;
        let encrypted_content = crypto_service.encrypt(file_path.as_bytes(), &shared_key)?;

        // 创建WebSocket消息
        let message_type_str = match message_type {
            crate::models::MessageType::Text => "text",
            crate::models::MessageType::Image => "image",
            crate::models::MessageType::Video => "video",
            crate::models::MessageType::File => "file",
        };

        // 获取本机IP和HTTP端口
        let local_ip = get_local_ip()?;
        let http_port = 8766u16;

        // 创建WebSocket消息（不包含签名）
        let ack_id = Uuid::new_v4().to_string();
        let unsigned_message = WebSocketMessage {
            r#type: "message".to_string(),
            from: local_uuid.to_string(),
            to: to_uuid.to_string(),
            message_type: message_type_str.to_string(),
            encrypted_data: encrypted_content.clone(),
            timestamp: chrono::Utc::now().timestamp(),
            file_size: Some(file_size),
            sender_http_port: Some(http_port),
            sender_ip: Some(local_ip),
            signature: String::new(),
            ack_id: Some(ack_id.clone()),
        };

        // 对不包含签名的消息进行签名
        let message_json = serde_json::to_string(&unsigned_message)?;
        let signature = crypto_service
            .sign(message_json.as_bytes())
            .ok_or_else(|| anyhow::anyhow!("签名生成失败"))?;

        let ws_message = WebSocketMessage {
            signature,
            ..unsigned_message
        };

        // 发送WebSocket消息并等待确认
        if let Some(ws_client) = self.websocket_client.lock().await.as_ref() {
            if let Err(e) = ws_client
                .send_message_with_ack(&device, &ws_message, &ack_id)
                .await
            {
                tracing::error!("发送WebSocket消息失败: {}", e);
                return Err(anyhow::anyhow!("发送文件消息失败: {}", e));
            }
        }

        let message = Message {
            id: None,
            conversation_uuid,
            from_uuid: local_uuid.to_string(),
            to_uuid: to_uuid.to_string(),
            message_type,
            content: None,
            file_path: Some(file_path.to_string()),
            file_size: Some(file_size),
            encrypted_content,
            timestamp: chrono::Utc::now(),
            is_read: false,
        };

        self.save_message(&message).await?;

        Ok(message)
    }
}
