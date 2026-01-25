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
        if let Some(file_id) = path.strip_prefix("/file/") {
            if let Some(file_path) = file_service.get_file_path(file_id).await {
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
            } else {
                Self::send_error(stream, 404, "File Not Found").await?;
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
        file_service: Arc<FileService>,
    ) -> Result<()> {
        const MAX_FILE_SIZE: usize = 100 * 1024 * 1024; // 100MB

        // 提取boundary和Content-Length
        let boundary = Self::extract_boundary(request);
        let content_length = Self::extract_content_length(request);

        // 检查文件大小
        if let Some(len) = content_length {
            if len > MAX_FILE_SIZE {
                let response = "HTTP/1.1 413 Payload Too Large\r\nContent-Type: application/json\r\n\r\n{\"error\":\"File too large\"}";
                stream.write_all(response.as_bytes()).await?;
                return Ok(());
            }
        }

        if let Some(boundary) = boundary {
            // 读取完整的请求体
            let mut buffer = Vec::new();
            if let Some(len) = content_length {
                buffer.resize(len.saturating_sub(request.len()), 0);
                let _ = stream.read_exact(&mut buffer).await;
            }

            // 将请求体与头部合并
            let full_request = format!("{}\n{}", request, String::from_utf8_lossy(&buffer));

            // 解析 multipart/form-data
            match Self::parse_multipart(&full_request, &boundary, file_service).await {
                Ok(file_id) => {
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{{\"file_id\":\"{}\"}}",
                        file_id
                    );
                    stream.write_all(response.as_bytes()).await?;
                }
                Err(e) => {
                    tracing::error!("文件上传失败: {}", e);
                    let response = "HTTP/1.1 500 Internal Server Error\r\nContent-Type: application/json\r\n\r\n{\"error\":\"Upload failed\"}";
                    stream.write_all(response.as_bytes()).await?;
                }
            }
        } else {
            let response = "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\n\r\n{\"error\":\"Invalid multipart request\"}";
            stream.write_all(response.as_bytes()).await?;
        }

        Ok(())
    }

    /// 提取Content-Length
    fn extract_content_length(request: &str) -> Option<usize> {
        for line in request.lines() {
            if line.to_lowercase().starts_with("content-length:") {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() == 2 {
                    return parts[1].trim().parse().ok();
                }
            }
        }
        None
    }

    /// 解析multipart/form-data并保存文件
    async fn parse_multipart(
        request: &str,
        boundary: &str,
        file_service: Arc<FileService>,
    ) -> Result<String> {
        // 查找文件数据部分
        let boundary_marker = format!("--{}", boundary);
        let parts: Vec<&str> = request.split(&boundary_marker).collect();

        for part in parts {
            if part.contains("Content-Disposition") && part.contains("filename=") {
                // 提取文件名
                let filename = Self::extract_filename(part);
                if filename.is_none() {
                    continue;
                }

                // 提取文件数据
                let file_data = Self::extract_file_data(part);
                if file_data.is_empty() {
                    continue;
                }

                // 提取文件扩展名
                let extension = Self::extract_extension_from_filename(filename.as_ref().unwrap());

                // 保存文件
                let file_id = file_service.save_file(file_data, &extension).await?;
                return Ok(file_id);
            }
        }

        Err(anyhow::anyhow!("未找到有效的文件数据"))
    }

    /// 提取文件名
    fn extract_filename(part: &str) -> Option<String> {
        for line in part.lines() {
            if line.contains("filename=") {
                let parts: Vec<&str> = line.split("filename=").collect();
                if parts.len() >= 2 {
                    let filename = parts[1].trim().trim_matches('"');
                    return Some(filename.to_string());
                }
            }
        }
        None
    }

    /// 提取文件数据
    fn extract_file_data(part: &str) -> Vec<u8> {
        let lines: Vec<&str> = part.lines().collect();
        let mut data_started = false;
        let mut data = Vec::new();

        for line in lines.iter().skip(1) {
            if data_started {
                if line.is_empty() || line.starts_with("--") {
                    break;
                }
                data.extend_from_slice(line.as_bytes());
                data.push(b'\r');
                data.push(b'\n');
            } else if line.is_empty() {
                data_started = true;
            }
        }

        // 移除末尾的 \r\n
        while data.ends_with(&[b'\r', b'\n']) {
            data.pop();
            if data.ends_with(&[b'\r']) {
                data.pop();
            }
        }

        data
    }

    /// 从文件名提取扩展名
    fn extract_extension_from_filename(filename: &str) -> String {
        filename
            .split('.')
            .last()
            .unwrap_or("bin")
            .to_string()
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