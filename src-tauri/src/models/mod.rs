use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 用户信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub uuid: String,
    pub nickname: String,
    pub public_key: String,          // X25519 公钥（用于加密）
    pub private_key: String,         // X25519 私钥（加密）
    pub signing_public_key: String,  // Ed25519 公钥（用于签名）
    pub signing_private_key: String, // Ed25519 私钥（签名）
    pub encryption_salt: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_active: DateTime<Utc>,
}

/// 设备信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub uuid: String,
    pub nickname: String,
    pub ip_address: String,
    pub port: u16,
    pub http_port: u16,
    pub public_key: String,         // X25519 公钥（用于加密）
    pub signing_public_key: String, // Ed25519 公钥（用于签名）
    pub last_seen: DateTime<Utc>,
    pub is_online: bool,
}

/// 消息类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageType {
    Text,
    Image,
    Video,
    File,
}

impl From<&str> for MessageType {
    fn from(s: &str) -> Self {
        match s {
            "image" => MessageType::Image,
            "video" => MessageType::Video,
            "file" => MessageType::File,
            _ => MessageType::Text,
        }
    }
}

impl From<MessageType> for String {
    fn from(t: MessageType) -> Self {
        match t {
            MessageType::Text => "text".to_string(),
            MessageType::Image => "image".to_string(),
            MessageType::Video => "video".to_string(),
            MessageType::File => "file".to_string(),
        }
    }
}

/// 消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: Option<i64>,
    pub conversation_uuid: String,
    pub from_uuid: String,
    pub to_uuid: String,
    pub message_type: MessageType,
    pub content: Option<String>,
    pub file_path: Option<String>,
    pub file_size: Option<i64>,
    pub encrypted_content: String,
    pub timestamp: DateTime<Utc>,
    pub is_read: bool,
}

/// 对话
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    pub id: Option<i64>,
    pub uuid: String,
    pub peer_uuid: String,
    pub peer_nickname: String,
    pub last_message: Option<String>,
    pub last_message_time: DateTime<Utc>,
    pub unread_count: i64,
}

/// UDP广播包
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryPacket {
    pub r#type: String, // "discovery"
    pub uuid: String,
    pub nickname: String,
    pub ip: String,
    pub port: u16,
    pub http_port: u16,
    pub public_key: String,         // X25519 公钥（用于加密）
    pub signing_public_key: String, // Ed25519 公钥（用于签名）
    pub timestamp: i64,
}

/// WebSocket消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketMessage {
    pub r#type: String, // "message" | "ack" | "ping" | "pong"
    pub from: String,
    pub to: String,
    pub message_type: String,
    pub encrypted_data: String,
    pub timestamp: i64,
    pub file_size: Option<i64>,
    pub sender_http_port: Option<u16>,
    pub sender_ip: Option<String>,
    pub signature: String,
    pub ack_id: Option<String>, // 用于消息确认
}

/// ACK确认消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AckMessage {
    pub r#type: String, // "ack"
    pub ack_id: String,
    pub from: String,
    pub to: String,
    pub timestamp: i64,
}

/// 新消息事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewMessageEvent {
    pub message: Message,
    pub conversation_uuid: String,
}

/// 设备状态变更事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceStatusEvent {
    pub device: Device,
    pub is_online: bool,
}
