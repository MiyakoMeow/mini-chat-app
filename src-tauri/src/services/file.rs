use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

/// 文件服务
pub struct FileService {
    files: Arc<Mutex<HashMap<String, PathBuf>>>,
}

impl FileService {
    /// 创建文件服务
    pub fn new() -> Result<Self> {
        Ok(Self {
            files: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    /// 保存文件
    pub async fn save_file(&self, data: Vec<u8>, extension: &str) -> Result<String> {
        const MAX_FILE_SIZE: usize = 100 * 1024 * 1024; // 100MB

        // 检查文件大小
        if data.len() > MAX_FILE_SIZE {
            return Err(anyhow::anyhow!("文件过大，最大支持 100MB"));
        }

        let file_id = Uuid::new_v4().to_string();
        let mut file_path = Self::get_upload_dir()?;
        file_path.push(format!("{}.{}", file_id, extension));

        tokio::fs::create_dir_all(file_path.parent().unwrap()).await?;
        tokio::fs::write(&file_path, data).await?;

        let mut files = self.files.lock().await;
        files.insert(file_id.clone(), file_path);

        Ok(file_id)
    }

    /// 获取文件路径
    pub async fn get_file_path(&self, file_id: &str) -> Option<PathBuf> {
        let files = self.files.lock().await;
        files.get(file_id).cloned()
    }

    /// 获取文件数据
    pub async fn get_file_data(&self, file_id: &str) -> Result<Option<Vec<u8>>> {
        if let Some(file_path) = self.get_file_path(file_id).await {
            let data = tokio::fs::read(file_path).await?;
            Ok(Some(data))
        } else {
            Ok(None)
        }
    }

    /// 删除文件
    pub async fn delete_file(&self, file_id: &str) -> Result<()> {
        let mut files = self.files.lock().await;
        if let Some(file_path) = files.remove(file_id) {
            tokio::fs::remove_file(file_path).await?;
        }
        Ok(())
    }

    /// 获取上传目录
    fn get_upload_dir() -> Result<PathBuf> {
        let mut path = dirs::data_dir().ok_or_else(|| anyhow::anyhow!("无法获取数据目录"))?;
        path.push("mini-chat");
        path.push("uploads");
        Ok(path)
    }

    /// 清理临时文件
    pub async fn cleanup_temp_files(&self) -> Result<()> {
        let upload_dir = Self::get_upload_dir()?;

        if upload_dir.exists() {
            let mut entries = tokio::fs::read_dir(upload_dir).await?;
            let now = chrono::Utc::now();

            while let Some(entry) = entries.next_entry().await? {
                let metadata = entry.metadata().await?;

                if let Ok(modified) = metadata.modified() {
                    let modified_time = chrono::DateTime::from_timestamp(
                        modified.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64,
                        0,
                    )
                    .unwrap_or_else(chrono::Utc::now);

                    if now.signed_duration_since(modified_time).num_hours() > 24 {
                        tokio::fs::remove_file(entry.path()).await?;
                    }
                }
            }
        }

        Ok(())
    }
}
