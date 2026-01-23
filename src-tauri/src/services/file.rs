use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;
use uuid::Uuid;

/// 文件服务
pub struct FileService {
    files: HashMap<String, PathBuf>,
}

impl FileService {
    /// 创建文件服务
    pub fn new() -> Result<Self> {
        Ok(Self {
            files: HashMap::new(),
        })
    }
    
    /// 保存文件
    pub async fn save_file(&mut self, data: Vec<u8>, extension: &str) -> Result<String> {
        let file_id = Uuid::new_v4().to_string();
        let mut file_path = self.get_upload_dir()?;
        file_path.push(format!("{}.{}", file_id, extension));
        
        // 确保目录存在
        tokio::fs::create_dir_all(file_path.parent().unwrap()).await?;
        
        // 写入文件
        tokio::fs::write(&file_path, data).await?;
        
        // 保存映射关系
        self.files.insert(file_id.clone(), file_path);
        
        Ok(file_id)
    }
    
    /// 获取文件路径
    pub fn get_file_path(&self, file_id: &str) -> Option<PathBuf> {
        self.files.get(file_id).cloned()
    }
    
    /// 获取文件数据
    pub async fn get_file_data(&self, file_id: &str) -> Result<Option<Vec<u8>>> {
        if let Some(file_path) = self.get_file_path(file_id) {
            let data = tokio::fs::read(file_path).await?;
            Ok(Some(data))
        } else {
            Ok(None)
        }
    }
    
    /// 删除文件
    pub async fn delete_file(&mut self, file_id: &str) -> Result<()> {
        if let Some(file_path) = self.files.remove(file_id) {
            tokio::fs::remove_file(file_path).await?;
        }
        Ok(())
    }
    
    /// 获取上传目录
    fn get_upload_dir(&self) -> Result<PathBuf> {
        let mut path = dirs::data_dir()
            .ok_or_else(|| anyhow::anyhow!("无法获取数据目录"))?;
        path.push("mini-chat");
        path.push("uploads");
        Ok(path)
    }
    
    /// 清理临时文件
    pub async fn cleanup_temp_files(&self) -> Result<()> {
        let upload_dir = self.get_upload_dir()?;
        
        if upload_dir.exists() {
            let mut entries = tokio::fs::read_dir(upload_dir).await?;
            let now = chrono::Utc::now();
            
            while let Some(entry) = entries.next_entry().await? {
                let metadata = entry.metadata().await?;
                
                if let Ok(modified) = metadata.modified() {
                    let modified_time = chrono::DateTime::from_timestamp(
                        modified.duration_since(std::time::UNIX_EPOCH)?.as_secs() as i64,
                        0
                    ).unwrap_or_else(|| chrono::Utc::now());
                    
                    // 删除24小时前的文件
                    if now.signed_duration_since(modified_time).num_hours() > 24 {
                        tokio::fs::remove_file(entry.path()).await?;
                    }
                }
            }
        }
        
        Ok(())
    }
}