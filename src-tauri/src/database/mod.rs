use crate::models::{Conversation, Device, Message, MessageType, User};
use anyhow::Result;
use chrono::{DateTime, Utc};
use dirs::data_dir;
use rusqlite::{Connection, OptionalExtension};
use std::path::PathBuf;

/// 数据库管理器
pub struct Database {
    conn: Connection,
}

impl Database {
    /// 初始化数据库
    pub fn new() -> Result<Self> {
        let db_path = Self::get_db_path()?;
        std::fs::create_dir_all(db_path.parent().unwrap())?;

        let conn = Connection::open(db_path)?;

        // 启用外键约束
        conn.execute("PRAGMA foreign_keys = ON", [])?;

        let mut db = Self { conn };
        db.init_tables()?;

        Ok(db)
    }

    /// 获取数据库文件路径
    fn get_db_path() -> Result<PathBuf> {
        let mut path = data_dir().ok_or_else(|| anyhow::anyhow!("无法获取数据目录"))?;
        path.push("mini-chat");
        path.push("chat.db");
        Ok(path)
    }

    /// 初始化数据库表
    fn init_tables(&mut self) -> Result<()> {
        let schema = include_str!("schema.sql");
        self.conn.execute_batch(schema)?;
        Ok(())
    }

    /// 创建或获取用户
    pub fn get_or_create_user(&mut self, uuid: &str, nickname: &str) -> Result<User> {
        let mut stmt = self.conn.prepare(
            "SELECT uuid, nickname, public_key, private_key, signing_public_key, signing_private_key, encryption_salt, created_at, last_active
             FROM users WHERE uuid = ?",
        )?;

        let user_opt = stmt
            .query_row([uuid], |row| {
                let encrypted_private_key: String = row.get(3)?;
                let encrypted_signing_private_key: String = row.get(5)?;
                let encryption_salt_hex: Option<String> = row.get(6)?;

                let (private_key, signing_private_key) = if let Some(ref salt_hex) = encryption_salt_hex {
                    let salt_bytes = hex::decode(salt_hex)
                        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))?;

                    let private_key = crate::utils::crypto::decrypt_private_key(
                        &encrypted_private_key,
                        uuid,
                        &salt_bytes,
                    )
                    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))?;

                    let signing_private_key = crate::utils::crypto::decrypt_private_key(
                        &encrypted_signing_private_key,
                        uuid,
                        &salt_bytes,
                    )
                    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))?;

                    (private_key, signing_private_key)
                } else {
                    // 旧数据兼容：使用 UUID 作为 salt
                    let salt_bytes = uuid.as_bytes();
                    let private_key = crate::utils::crypto::decrypt_private_key(
                        &encrypted_private_key,
                        uuid,
                        salt_bytes,
                    )
                    .map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))?;

                    // 对于旧数据，签名私钥可能不存在
                    let signing_private_key = if !encrypted_signing_private_key.is_empty() {
                        crate::utils::crypto::decrypt_private_key(
                            &encrypted_signing_private_key,
                            uuid,
                            salt_bytes,
                        )
                        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(e.into()))?
                    } else {
                        // 生成新的签名密钥对
                        let (signing_private, signing_public) =
                            crate::utils::crypto::generate_signing_keypair();
                        // 保存到数据库
                        self.conn.execute(
                            "UPDATE users SET signing_public_key = ?, signing_private_key = ? WHERE uuid = ?",
                            rusqlite::params![&signing_public, &signing_private, uuid],
                        )?;
                        signing_private
                    };

                    (private_key, signing_private_key)
                };

                Ok(User {
                    uuid: row.get(0)?,
                    nickname: row.get(1)?,
                    public_key: row.get(2)?,
                    private_key,
                    signing_public_key: row.get(4)?,
                    signing_private_key,
                    encryption_salt: encryption_salt_hex,
                    created_at: DateTime::from_timestamp(row.get(7)?, 0).unwrap_or_else(Utc::now),
                    last_active: DateTime::from_timestamp(row.get(8)?, 0).unwrap_or_else(Utc::now),
                })
            })
            .optional()?;

        if let Some(user) = user_opt {
            Ok(user)
        } else {
            // 生成密钥对
            let (private_key, public_key) = crate::utils::crypto::generate_keypair();
            // 生成签名密钥对
            let (signing_private_key, signing_public_key) =
                crate::utils::crypto::generate_signing_keypair();

            // 生成随机 salt
            let salt: [u8; 32] = rand::random();
            let salt_hex = hex::encode(salt);

            // 加密私钥后再存储
            let encrypted_private_key =
                crate::utils::crypto::encrypt_private_key(&private_key, uuid, &salt)?;
            let encrypted_signing_private_key =
                crate::utils::crypto::encrypt_private_key(&signing_private_key, uuid, &salt)?;

            let now = Utc::now().timestamp();

            self.conn.execute(
                "INSERT INTO users (uuid, nickname, public_key, private_key, signing_public_key, signing_private_key, encryption_salt, created_at, last_active)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                rusqlite::params![&uuid, &nickname, &public_key, &encrypted_private_key, &signing_public_key, &encrypted_signing_private_key, &salt_hex, now, now]
            )?;

            Ok(User {
                uuid: uuid.to_string(),
                nickname: nickname.to_string(),
                public_key: public_key.clone(),
                private_key,
                signing_public_key,
                signing_private_key,
                encryption_salt: Some(salt_hex),
                created_at: Utc::now(),
                last_active: Utc::now(),
            })
        }
    }

    /// 保存设备信息
    pub fn save_device(&mut self, device: &Device) -> Result<()> {
        let timestamp = device.last_seen.timestamp();
        let is_online = if device.is_online {
            "1".to_string()
        } else {
            "0".to_string()
        };

        self.conn.execute(
            "INSERT OR REPLACE INTO devices 
             (uuid, nickname, ip_address, port, http_port, public_key, signing_public_key, last_seen, is_online)
              VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            rusqlite::params![
                &device.uuid,
                &device.nickname,
                &device.ip_address,
                &device.port,
                &device.http_port,
                &device.public_key,
                &device.signing_public_key,
                &timestamp.to_string(),
                &is_online,
            ],
        )?;

        Ok(())
    }

    /// 获取在线设备列表
    pub fn get_online_devices(&self) -> Result<Vec<Device>> {
        let mut stmt = self.conn.prepare(
            "SELECT uuid, nickname, ip_address, port, http_port, public_key, signing_public_key, last_seen, is_online
             FROM devices WHERE is_online = 1 ORDER BY last_seen DESC",
        )?;

        let devices = stmt
            .query_map([], |row| {
                Ok(Device {
                    uuid: row.get(0)?,
                    nickname: row.get(1)?,
                    ip_address: row.get(2)?,
                    port: row.get(3)?,
                    http_port: row.get(4)?,
                    public_key: row.get(5)?,
                    signing_public_key: row.get(6)?,
                    last_seen: DateTime::from_timestamp(row.get(7)?, 0).unwrap_or_else(Utc::now),
                    is_online: row.get::<_, i32>(8)? == 1,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(devices)
    }

    /// 根据UUID获取设备
    pub fn get_device(&self, uuid: &str) -> Result<Option<Device>> {
        let mut stmt = self.conn.prepare(
            "SELECT uuid, nickname, ip_address, port, http_port, public_key, signing_public_key, last_seen, is_online
             FROM devices WHERE uuid = ?",
        )?;

        let device = stmt
            .query_row([uuid], |row| {
                Ok(Device {
                    uuid: row.get(0)?,
                    nickname: row.get(1)?,
                    ip_address: row.get(2)?,
                    port: row.get(3)?,
                    http_port: row.get(4)?,
                    public_key: row.get(5)?,
                    signing_public_key: row.get(6)?,
                    last_seen: DateTime::from_timestamp(row.get(7)?, 0).unwrap_or_else(Utc::now),
                    is_online: row.get::<_, i32>(8)? == 1,
                })
            })
            .optional()?;

        Ok(device)
    }

    /// 保存消息
    pub fn save_message(&mut self, message: &Message) -> Result<i64> {
        let timestamp = message.timestamp.timestamp();
        let is_read = if message.is_read { 1 } else { 0 };
        let message_type: String = message.message_type.clone().into();

        let rowid = self.conn.execute(
            "INSERT INTO messages 
             (conversation_uuid, from_uuid, to_uuid, message_type, content, file_path, 
              file_size, encrypted_content, timestamp, is_read)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            rusqlite::params![
                message.conversation_uuid,
                message.from_uuid,
                message.to_uuid,
                message_type,
                message.content,
                message.file_path,
                message.file_size,
                message.encrypted_content,
                timestamp,
                is_read,
            ],
        )?;
        // 更新对话信息
        self.update_conversation(message)?;

        Ok(rowid as i64)
    }

    /// 更新对话信息
    fn update_conversation(&mut self, message: &Message) -> Result<()> {
        let peer_uuid = if message.from_uuid == self.get_local_uuid()? {
            &message.to_uuid
        } else {
            &message.from_uuid
        };

        let conversation_uuid = Self::get_conversation_uuid(&self.get_local_uuid()?, peer_uuid);
        let timestamp = message.timestamp.timestamp();

        // 获取设备昵称
        let peer_nickname = self.get_device_nickname(peer_uuid)?;

        // 计算未读数：如果是对方发送的消息，在当前基础上+1
        let unread_count = if message.from_uuid != self.get_local_uuid()? {
            let existing = self.get_conversation_unread_count(&conversation_uuid)?;
            existing + 1
        } else {
            0
        };

        self.conn.execute(
            "INSERT OR REPLACE INTO conversations
             (uuid, peer_uuid, peer_nickname, last_message, last_message_time, unread_count)
             VALUES (?, ?, ?, ?, ?, ?)",
            rusqlite::params![
                conversation_uuid,
                peer_uuid,
                peer_nickname,
                message.content.as_deref().unwrap_or("[文件]"),
                timestamp,
                unread_count,
            ],
        )?;

        Ok(())
    }

    /// 获取对话UUID
    fn get_conversation_uuid(local_uuid: &str, peer_uuid: &str) -> String {
        let mut uuids = [local_uuid.to_string(), peer_uuid.to_string()];
        uuids.sort();
        uuids.join("-")
    }

    /// 获取本地UUID
    fn get_local_uuid(&self) -> Result<String> {
        let mut stmt = self.conn.prepare("SELECT uuid FROM users LIMIT 1")?;
        let uuid: String = stmt.query_row([], |row| row.get(0))?;
        Ok(uuid)
    }

    /// 获取设备昵称
    fn get_device_nickname(&self, uuid: &str) -> Result<String> {
        let mut stmt = self
            .conn
            .prepare("SELECT nickname FROM devices WHERE uuid = ?")?;

        let nickname = stmt
            .query_row([uuid], |row| row.get(0))
            .unwrap_or_else(|_| "未知设备".to_string());

        Ok(nickname)
    }

    /// 统计未读消息
    #[allow(dead_code)]
    fn count_unread_messages(&self, conversation_uuid: &str) -> Result<i64> {
        let mut stmt = self
            .conn
            .prepare("SELECT COUNT(*) FROM messages WHERE conversation_uuid = ? AND is_read = 0")?;

        let count: i64 = stmt.query_row([conversation_uuid], |row| row.get(0))?;
        Ok(count)
    }

    /// 获取对话当前未读数
    fn get_conversation_unread_count(&self, conversation_uuid: &str) -> Result<i64> {
        let mut stmt = self
            .conn
            .prepare("SELECT unread_count FROM conversations WHERE uuid = ?")?;

        let count: i64 = stmt
            .query_row([conversation_uuid], |row| row.get(0))
            .unwrap_or(0);
        Ok(count)
    }

    /// 获取对话列表
    pub fn get_conversations(&self) -> Result<Vec<Conversation>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, uuid, peer_uuid, peer_nickname, last_message, last_message_time, unread_count
             FROM conversations ORDER BY last_message_time DESC"
        )?;

        let conversations = stmt
            .query_map([], |row| {
                Ok(Conversation {
                    id: Some(row.get(0)?),
                    uuid: row.get(1)?,
                    peer_uuid: row.get(2)?,
                    peer_nickname: row.get(3)?,
                    last_message: row.get(4)?,
                    last_message_time: DateTime::from_timestamp(row.get(5)?, 0)
                        .unwrap_or_else(Utc::now),
                    unread_count: row.get(6)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(conversations)
    }

    /// 获取对话消息
    pub fn get_messages(
        &self,
        conversation_uuid: &str,
        limit: Option<i64>,
    ) -> Result<Vec<Message>> {
        let limit_clause = limit.map(|l| format!(" LIMIT {}", l)).unwrap_or_default();
        let sql = format!(
            "SELECT id, conversation_uuid, from_uuid, to_uuid, message_type, content, 
                    file_path, file_size, encrypted_content, timestamp, is_read
             FROM messages WHERE conversation_uuid = ? 
             ORDER BY timestamp DESC{}",
            limit_clause
        );

        let mut stmt = self.conn.prepare(&sql)?;
        let messages = stmt
            .query_map([conversation_uuid], |row| {
                Ok(Message {
                    id: Some(row.get(0)?),
                    conversation_uuid: row.get(1)?,
                    from_uuid: row.get(2)?,
                    to_uuid: row.get(3)?,
                    message_type: MessageType::from(row.get::<_, String>(4)?.as_str()),
                    content: row.get(5)?,
                    file_path: row.get(6)?,
                    file_size: row.get(7)?,
                    encrypted_content: row.get(8)?,
                    timestamp: DateTime::from_timestamp(row.get(9)?, 0).unwrap_or_else(Utc::now),
                    is_read: row.get::<_, i32>(10)? == 1,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(messages)
    }

    /// 标记消息为已读
    pub fn mark_messages_read(&mut self, conversation_uuid: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE messages SET is_read = 1 WHERE conversation_uuid = ? AND is_read = 0",
            [conversation_uuid],
        )?;

        // 重置未读计数
        self.conn.execute(
            "UPDATE conversations SET unread_count = 0 WHERE uuid = ?",
            [conversation_uuid],
        )?;

        Ok(())
    }

    /// 更新设备在线状态
    pub fn update_device_online_status(&mut self, last_seen: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE devices SET is_online = 0 WHERE last_seen < ?",
            [last_seen],
        )?;
        Ok(())
    }
}
