use std::net::{IpAddr, Ipv4Addr, SocketAddr};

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
    /// 创建新的配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 从环境变量加载配置，如果未设置则使用默认值或自动检测
    pub fn from_env() -> Self {
        let ws_port = std::env::var("WS_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8765);
        let http_port = std::env::var("HTTP_PORT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(8766);

        let broadcast_addr = match std::env::var("BROADCAST_ADDR")
            .ok()
            .and_then(|s| s.parse().ok())
        {
            Some(addr) => addr,
            None => Self::auto_detect_broadcast_addr()
                .unwrap_or_else(|_| "255.255.255.255:8765".parse().unwrap()),
        };

        Self {
            ws_port,
            http_port,
            broadcast_addr,
        }
    }

    /// 自动检测合适的广播地址
    ///
    /// 基于本机IP地址自动计算广播地址
    /// 例如: 192.168.1.100 -> 192.168.1.255
    fn auto_detect_broadcast_addr() -> Result<SocketAddr, std::io::Error> {
        use std::net::UdpSocket;

        // 创建一个 UDP socket 来获取本机 IP
        let socket = UdpSocket::bind("0.0.0.0:0")?;
        socket.connect("8.8.8.8:80")?;

        let local_addr = socket.local_addr()?;
        let local_ip = match local_addr.ip() {
            IpAddr::V4(ip) => ip,
            IpAddr::V6(_) => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "IPv6 not supported",
                ));
            }
        };

        // 计算广播地址：将主机部分设置为 255
        let broadcast_ip = Ipv4Addr::new(
            local_ip.octets()[0],
            local_ip.octets()[1],
            local_ip.octets()[2],
            255,
        );

        let broadcast_addr = SocketAddr::new(IpAddr::V4(broadcast_ip), 8765);

        tracing::info!("自动检测到广播地址: {}", broadcast_addr);
        Ok(broadcast_addr)
    }
}
