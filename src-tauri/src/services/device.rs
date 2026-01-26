use crate::database::Database;
use crate::models::Device;
use crate::utils::crypto::CryptoService;
use anyhow::Result;
use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// 设备服务
pub struct DeviceService {
    db: Arc<Mutex<Database>>,
    crypto_service: Arc<CryptoService>,
    local_uuid: String,
    device_cache: Arc<Mutex<HashMap<String, Device>>>,
}

impl DeviceService {
    /// 创建设备服务
    pub fn new(db: Arc<Mutex<Database>>, local_uuid: String) -> Result<Self> {
        let crypto_service = Arc::new(CryptoService::new());

        Ok(Self {
            db,
            crypto_service,
            local_uuid,
            device_cache: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// 从用户信息创建设备服务
    pub fn from_user(
        db: Arc<Mutex<Database>>,
        local_uuid: String,
        private_key: &str,
        signing_private_key: &str,
    ) -> Result<Self> {
        let crypto_service = Arc::new(CryptoService::from_keys(private_key, signing_private_key)?);

        Ok(Self {
            db,
            crypto_service,
            local_uuid,
            device_cache: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// 保存设备
    pub async fn save_device(&self, device: &Device) -> Result<()> {
        let mut db = self.db.lock().await;
        db.save_device(device)?;

        // 更新缓存
        let mut cache = self.device_cache.lock().await;
        cache.insert(device.uuid.clone(), device.clone());

        Ok(())
    }

    /// 获取设备
    pub async fn get_device(&self, uuid: &str) -> Result<Device> {
        // 先从缓存查找
        {
            let cache = self.device_cache.lock().await;
            if let Some(device) = cache.get(uuid) {
                return Ok(device.clone());
            }
        }

        // 缓存未命中，从数据库查询
        let db = self.db.lock().await;
        let device = db
            .get_device(uuid)?
            .ok_or_else(|| anyhow::anyhow!("设备未找到: {}", uuid))?;

        // 更新缓存
        let mut cache = self.device_cache.lock().await;
        cache.insert(uuid.to_string(), device.clone());

        Ok(device)
    }

    /// 获取所有在线设备
    pub async fn get_online_devices(&self) -> Result<Vec<Device>> {
        let db = self.db.lock().await;
        db.get_online_devices()
    }

    /// 获取本地UUID
    pub fn get_local_uuid(&self) -> &str {
        &self.local_uuid
    }

    /// 获取加密服务
    pub fn get_crypto_service(&self) -> Arc<CryptoService> {
        Arc::clone(&self.crypto_service)
    }

    /// 清理超时设备
    pub async fn cleanup_offline_devices(&self, timeout_seconds: i64) -> Result<()> {
        let mut db = self.db.lock().await;
        let timeout_timestamp = Utc::now().timestamp() - timeout_seconds;

        db.update_device_online_status(timeout_timestamp)?;

        tracing::info!("已清理超时设备，超时时间: {} 秒", timeout_seconds);

        Ok(())
    }
}
