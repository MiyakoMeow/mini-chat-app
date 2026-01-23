use anyhow::Result;
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;
use crate::services::FileService;
use mime_guess;

/// HTTP文件传输服务
#[derive(Clone)]
pub struct HttpService {
    file_service: Arc<FileService>,
}

impl HttpService {
    /// 创建HTTP服务
    pub fn new(file_service: Arc<FileService>) -> Self {
        Self { file_service }
    }
    
    /// 启动HTTP服务
    pub async fn start(&self, port: u16) -> Result<()> {
        let addr = format!("0.0.0.0:{}", port);
        let listener = TcpListener::bind(&addr).await?;
        
        tracing::info!("HTTP文件服务启动在: {}", addr);
        
        while let Ok((stream, addr)) = listener.accept().await {
            let file_service = Arc::clone(&self.file_service);
            
            tokio::spawn(async move {
                if let Err(e) = Self::handle_connection(stream, file_service).await {
                    tracing::error!("处理HTTP连接失败 {}: {}", addr, e);
                }
            });
        }
        
        Ok(())
    }
    
    /// 处理HTTP连接
    async fn handle_connection(
        mut stream: tokio::net::TcpStream,
        file_service: Arc<FileService>,
    ) -> Result<()> {
        let mut buffer = [0; 8192];
        let bytes_read = stream.read(&mut buffer).await?;
        
        if bytes_read == 0 {
            return Ok(());
        }
        
        let request = String::from_utf8_lossy(&buffer[..bytes_read]);
        let lines: Vec<&str> = request.lines().collect();
        
        if lines.is_empty() {
            return Ok(());
        }
        
        let request_line = lines[0];
        let parts: Vec<&str> = request_line.split_whitespace().collect();
        
        if parts.len() < 3 {
            return Ok(());
        }
        
        let method = parts[0];
        let path = parts[1];
        
        match method {
            "GET" => {
                Self::handle_get_request(&mut stream, path, file_service).await?;
            }
            "POST" => {
                if path == "/upload" {
                    Self::handle_upload_request(&mut stream, &request, file_service).await?;
                }
            }
            _ => {
                Self::send_error(&mut stream, 404, "Not Found").await?;
            }
        }
        
        Ok(())
    }
    
    /// 处理GET请求
    async fn handle_get_request(
        stream: &mut tokio::net::TcpStream,
        path: &str,
        file_service: Arc<FileService>,
    ) -> Result<()> {
        if path.starts_with("/file/") {
            let file_id = &path[6..]; // 移除 "/file/" 前缀
            
            match file_service.get_file_path(file_id) {
                Some(file_path) => {
                    if let Ok(contents) = tokio::fs::read(&file_path).await {
                        let mime_type = mime_guess::from_path(&file_path)
                            .first_or_octet_stream()
                            .to_string();
                        
                        let headers = format!(
                            "HTTP/1.1 200 OK\r\n\
                             Content-Type: {}\r\n\
                             Content-Length: {}\r\n\
                             Connection: close\r\n\r\n",
                            mime_type,
                            contents.len()
                        );
                        
                        stream.write_all(headers.as_bytes()).await?;
                        stream.write_all(&contents).await?;
                    } else {
                        Self::send_error(stream, 404, "File Not Found").await?;
                    }
                }
                None => {
                    Self::send_error(stream, 404, "File Not Found").await?;
                }
            }
        } else {
            Self::send_error(stream, 404, "Not Found").await?;
        }
        
        Ok(())
    }
    
    /// 处理上传请求
    async fn handle_upload_request(
        stream: &mut tokio::net::TcpStream,
        request: &str,
        _file_service: Arc<FileService>,
    ) -> Result<()> {
        // 简化的multipart解析
        // 在实际实现中需要更完整的multipart解析
        let _boundary = Self::extract_boundary(request);
        
        // 暂时返回成功响应
        let response = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"file_id\":\"temp\"}";
        stream.write_all(response.as_bytes()).await?;
        
        Ok(())
    }
    
    /// 提取boundary
    fn extract_boundary(request: &str) -> Option<String> {
        for line in request.lines() {
            if line.to_lowercase().starts_with("content-type:") && line.contains("multipart/form-data") {
                let parts: Vec<&str> = line.split("boundary=").collect();
                if parts.len() == 2 {
                    return Some(parts[1].trim().to_string());
                }
            }
        }
        None
    }
    
    /// 发送错误响应
    async fn send_error(
        stream: &mut tokio::net::TcpStream,
        status: u16,
        message: &str,
    ) -> Result<()> {
        let response = format!(
            "HTTP/1.1 {} {}\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n{}",
            status,
            message,
            message
        );
        
        stream.write_all(response.as_bytes()).await?;
        Ok(())
    }
}