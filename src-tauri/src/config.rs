use std::net::SocketAddr;

/// 应用配置
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// WebSocket 端口
    pub ws_port: u16,
    /// HTTP 服务端口
    pub http_port: u16,
    /// 广播地址
    pub broadcast_addr: SocketAddr,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ws_port: 8765,
            http_port: 8766,
            broadcast_addr: "255.255.255.255:8765".parse().unwrap(),
        }
    }
}

impl AppConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_env() -> Self {
        let ws_port = std::env::var("WS_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8765);
        let http_port = std::env::var("HTTP_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8766);
        let broadcast_addr = std::env::var("BROADCAST_ADDR")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| "255.255.255.255:8765".parse().unwrap());

        Self {
            ws_port,
            http_port,
            broadcast_addr,
        }
    }
}
