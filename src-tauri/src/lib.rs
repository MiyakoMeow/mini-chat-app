pub mod config;
pub mod database;
pub mod models;
pub mod network;
pub mod services;
pub mod utils;

use anyhow::Result;
use std::sync::Arc;
use tauri::{Manager, State};
use tokio::sync::Mutex;

use crate::config::AppConfig;
use crate::database::Database;
use crate::network::{DiscoveryService, HttpService, WebSocketClient, WebSocketService};
use crate::services::{ChatService, DeviceService, FileService};
use crate::utils::crypto::CryptoService;

/// 应用状态
#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Database>>,
    pub chat_service: Arc<ChatService>,
    pub device_service: Arc<DeviceService>,
    pub file_service: Arc<FileService>,
    pub discovery_service: Arc<Mutex<Option<DiscoveryService>>>,
    pub websocket_service: Arc<Mutex<Option<WebSocketService>>>,
    pub http_service: Arc<Mutex<Option<HttpService>>>,
    pub websocket_client: Arc<Mutex<Option<WebSocketClient>>>,
}

impl AppState {
    /// 初始化应用状态
    pub async fn new() -> Result<Self> {
        let mut db = Database::new()?;

        let local_uuid = crate::utils::crypto::generate_uuid();
        let user = db.get_or_create_user(&local_uuid, "默认用户")?;

        tracing::info!("用户已创建: {} ({})", user.nickname, user.uuid);

        let db = Arc::new(Mutex::new(db));

        // 使用用户的签名密钥创建 crypto_service
        let device_service = Arc::new(DeviceService::from_user(
            db.clone(),
            local_uuid.clone(),
            &user.private_key,
            &user.signing_private_key,
        )?);
        let websocket_client = Arc::new(Mutex::new(Some(WebSocketClient::new())));

        let chat_service = Arc::new(ChatService::new(
            db.clone(),
            device_service.clone(),
            websocket_client.clone(),
        )?);
        let file_service = Arc::new(FileService::new()?);

        Ok(Self {
            db,
            chat_service,
            device_service,
            file_service,
            discovery_service: Arc::new(Mutex::new(None)),
            websocket_service: Arc::new(Mutex::new(None)),
            http_service: Arc::new(Mutex::new(None)),
            websocket_client,
        })
    }

    /// 启动网络服务
    pub async fn start_network_services(&self) -> Result<()> {
        tracing::info!("启动网络服务...");

        let config = AppConfig::from_env();
        let mut db = self.db.lock().await;
        let local_uuid = db.get_or_create_user(self.device_service.get_local_uuid(), "默认用户")?;
        drop(db);

        let local_uuid_str = local_uuid.uuid.clone();
        let nickname = local_uuid.nickname.clone();
        let port = config.ws_port;
        let http_port = config.http_port;

        // 使用用户的密钥创建 crypto_service
        let crypto_service = Arc::new(CryptoService::from_keys(
            &local_uuid.private_key,
            &local_uuid.signing_private_key,
        )?);
        let public_key = crypto_service.get_public_key();
        let signing_public_key = crypto_service.get_signing_public_key();

        // 启动UDP发现服务
        let (discovery_service, _discovery_rx) = DiscoveryService::new(
            self.device_service.clone(),
            local_uuid_str.clone(),
            nickname.clone(),
            port,
            http_port,
            public_key.clone(),
            signing_public_key,
        )
        .await?;
        discovery_service.start().await?;
        {
            let mut service = self.discovery_service.lock().await;
            *service = Some(discovery_service);
        }
        tracing::info!("UDP发现服务已启动");

        // 启动WebSocket服务
        let (websocket_service, _ws_rx) = WebSocketService::new(
            self.device_service.clone(),
            self.chat_service.clone(),
            crypto_service.clone(),
            self.file_service.clone(),
        );
        let ws_service = websocket_service.clone();
        tokio::spawn(async move {
            if let Err(e) = ws_service.start(port).await {
                tracing::error!("WebSocket服务错误: {}", e);
            }
        });
        {
            let mut service = self.websocket_service.lock().await;
            *service = Some(websocket_service);
        }
        tracing::info!("WebSocket服务已启动");

        // 启动HTTP服务
        let http_service = HttpService::new(self.file_service.clone());
        let http_service_clone = http_service.clone();
        tokio::spawn(async move {
            if let Err(e) = http_service_clone.start(http_port).await {
                tracing::error!("HTTP服务错误: {}", e);
            }
        });
        {
            let mut service = self.http_service.lock().await;
            *service = Some(http_service);
        }
        tracing::info!("HTTP服务已启动");

        Ok(())
    }
}

// ==================== Tauri 命令 ====================

/// 获取本地UUID
#[tauri::command]
async fn get_local_uuid(state: State<'_, AppState>) -> Result<String, String> {
    Ok(state.device_service.get_local_uuid().to_string())
}

/// 获取所有在线设备
#[tauri::command]
async fn get_online_devices(
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::Device>, String> {
    state
        .device_service
        .get_online_devices()
        .await
        .map_err(|e| e.to_string())
}

/// 保存设备
#[tauri::command]
async fn save_device(
    device: crate::models::Device,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .device_service
        .save_device(&device)
        .await
        .map_err(|e| e.to_string())
}

/// 获取对话列表
#[tauri::command]
async fn get_conversations(
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::Conversation>, String> {
    state
        .chat_service
        .get_conversations()
        .await
        .map_err(|e| e.to_string())
}

/// 获取对话消息
#[tauri::command]
async fn get_messages(
    conversation_uuid: String,
    limit: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<crate::models::Message>, String> {
    state
        .chat_service
        .get_messages(&conversation_uuid, limit)
        .await
        .map_err(|e| e.to_string())
}

/// 发送文本消息
#[tauri::command]
async fn send_text_message(
    to_uuid: String,
    content: String,
    state: State<'_, AppState>,
) -> Result<crate::models::Message, String> {
    state
        .chat_service
        .send_text_message(&to_uuid, &content)
        .await
        .map_err(|e| e.to_string())
}

/// 发送文件消息
#[tauri::command]
async fn send_file_message(
    to_uuid: String,
    file_id: String,
    file_size: i64,
    message_type: String,
    state: State<'_, AppState>,
) -> Result<crate::models::Message, String> {
    let msg_type = match message_type.as_str() {
        "image" => crate::models::MessageType::Image,
        "video" => crate::models::MessageType::Video,
        "file" => crate::models::MessageType::File,
        _ => return Err("不支持的消息类型".to_string()),
    };
    state
        .chat_service
        .send_file_message(&to_uuid, &file_id, file_size, msg_type)
        .await
        .map_err(|e| e.to_string())
}

/// 标记消息为已读
#[tauri::command]
async fn mark_messages_read(
    conversation_uuid: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state
        .chat_service
        .mark_messages_read(&conversation_uuid)
        .await
        .map_err(|e| e.to_string())
}

/// 上传文件
#[tauri::command]
async fn upload_file(
    data: Vec<u8>,
    extension: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    state
        .file_service
        .save_file(data, &extension)
        .await
        .map_err(|e| e.to_string())
}

/// 获取文件数据
#[tauri::command]
async fn get_file_data(file_id: String, state: State<'_, AppState>) -> Result<Vec<u8>, String> {
    state
        .file_service
        .get_file_data(&file_id)
        .await
        .map_err(|e| e.to_string())
        .and_then(|opt| opt.ok_or_else(|| "文件不存在".to_string()))
}

/// 启动网络服务
#[tauri::command]
async fn start_network_services(state: State<'_, AppState>) -> Result<(), String> {
    state
        .start_network_services()
        .await
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let state = tauri::async_runtime::block_on(async {
                AppState::new().await.expect("初始化应用状态失败")
            });
            app.manage(state.clone());

            let handle = app.handle().clone();
            let device_service = state.device_service.clone();

            // 启动网络服务
            tauri::async_runtime::spawn(async move {
                let state_handle = handle.state::<AppState>();
                if let Err(e) = state_handle.start_network_services().await {
                    tracing::error!("启动网络服务失败: {}", e);
                }
            });

            // 启动设备在线状态清理任务（每5分钟清理一次）
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(300));
                loop {
                    interval.tick().await;
                    if let Err(e) = device_service.cleanup_offline_devices(120).await {
                        tracing::error!("清理离线设备失败: {}", e);
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_local_uuid,
            get_online_devices,
            save_device,
            get_conversations,
            get_messages,
            send_text_message,
            send_file_message,
            mark_messages_read,
            start_network_services,
            upload_file,
            get_file_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_crypto_service() {
        let crypto = crate::utils::crypto::CryptoService::new();
        let public_key = crypto.get_public_key();
        let private_key = crypto.get_private_key();

        assert!(!public_key.is_empty());
        assert!(!private_key.is_empty());
        assert_eq!(public_key.len(), 64); // 32字节的hex字符串
        assert_eq!(private_key.len(), 64);
    }

    #[test]
    fn test_encryption() {
        let crypto = crate::utils::crypto::CryptoService::new();
        let key = [0u8; 32];

        let plaintext = b"Hello, world!";
        let encrypted = crypto.encrypt(plaintext, &key).unwrap();
        let decrypted = crypto.decrypt(&encrypted, &key).unwrap();

        assert_eq!(plaintext, decrypted.as_slice());
    }
}
