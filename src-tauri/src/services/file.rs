use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

pub struct FileService {
    files: Arc<Mutex<HashMap<String, PathBuf>>>,
}

impl FileService {
    pub fn new() -> Result<Self> {
        let service = Self {
            files: Arc::new(Mutex::new(HashMap::new())),
        };

        let files_clone = service.files.clone();
        tokio::spawn(async move {
            let _ = Self::rebuild_file_index(&files_clone).await;
        });

        Ok(service)
    }

    async fn rebuild_file_index(files: &Arc<Mutex<HashMap<String, PathBuf>>>) -> Result<()> {
        let upload_dir = Self::get_upload_dir()?;

        if !upload_dir.exists() {
            return Ok(());
        }

        let mut entries = tokio::fs::read_dir(upload_dir).await?;
        let mut files = files.lock().await;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.is_file() {
                if let Some(file_name) = path.file_name() {
                    if let Some(file_id) = file_name.to_str() {
                        if let Some(id) = file_id.split('.').next() {
                            if uuid::Uuid::parse_str(id).is_ok() {
                                files.insert(id.to_string(), path);
                            }
                        }
                    }
                }
            }
        }

        tracing::info!("文件索引已重建，共 {} 个文件", files.len());
        Ok(())
    }

    pub async fn save_file(&self, data: Vec<u8>, extension: &str) -> Result<String> {
        const MAX_FILE_SIZE: usize = 100 * 1024 * 1024;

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

    pub async fn get_file_path(&self, file_id: &str) -> Option<PathBuf> {
        let files = self.files.lock().await;
        files.get(file_id).cloned()
    }

    pub async fn get_file_data(&self, file_id: &str) -> Result<Option<Vec<u8>>> {
        if let Some(file_path) = self.get_file_path(file_id).await {
            let data = tokio::fs::read(file_path).await?;
            Ok(Some(data))
        } else {
            Ok(None)
        }
    }

    pub async fn delete_file(&self, file_id: &str) -> Result<()> {
        let mut files = self.files.lock().await;
        if let Some(file_path) = files.remove(file_id) {
            tokio::fs::remove_file(file_path).await?;
        }
        Ok(())
    }

    fn get_upload_dir() -> Result<PathBuf> {
        let mut path = dirs::data_dir().ok_or_else(|| anyhow::anyhow!("无法获取数据目录"))?;
        path.push("mini-chat");
        path.push("uploads");
        Ok(path)
    }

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
