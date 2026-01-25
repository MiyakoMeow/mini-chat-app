use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;
use chrono::Utc;
use crate::database::Database;
use crate::models::Device;
use crate::utils::crypto::CryptoService;

/// 设备服务
pub struct DeviceService {
    db: Arc<Mutex<Database>>,
    crypto_service: Arc<CryptoService>,
    local_uuid: String,
}

impl DeviceService {
    /// 创建设备服务
    pub fn new(db: Arc<Mutex<Database>>, local_uuid: String) -> Result<Self> {
        let crypto_service = Arc::new(CryptoService::new());

        Ok(Self {
            db,
            crypto_service,
            local_uuid,
        })
    }
    
    /// 保存设备
    pub async fn save_device(&self, device: &Device) -> Result<()> {
        let mut db = self.db.lock().await;
        db.save_device(device)?;
        Ok(())
    }
    
    /// 获取设备
    pub async fn get_device(&self, uuid: &str) -> Result<Device> {
        let db = self.db.lock().await;
        let devices = db.get_online_devices()?;
        
        devices
            .into_iter()
            .find(|d| d.uuid == uuid)
            .ok_or_else(|| anyhow::anyhow!("设备未找到: {}", uuid))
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