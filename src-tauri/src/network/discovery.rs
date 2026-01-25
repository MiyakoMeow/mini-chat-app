use crate::models::{Device, DiscoveryPacket};
use crate::services::DeviceService;
use crate::utils::{create_discovery_packet, validate_discovery_packet};
use anyhow::Result;
use serde_json;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::broadcast;

/// UDP发现服务
pub struct DiscoveryService {
    socket: Arc<UdpSocket>,
    device_service: Arc<DeviceService>,
    event_sender: broadcast::Sender<Device>,
    local_uuid: String,
    nickname: String,
    port: u16,
    http_port: u16,
    public_key: String,
    signing_public_key: String,
    broadcast_addr: SocketAddr,
}

impl DiscoveryService {
    /// 创建发现服务
    pub async fn new(
        device_service: Arc<DeviceService>,
        local_uuid: String,
        nickname: String,
        port: u16,
        http_port: u16,
        public_key: String,
        signing_public_key: String,
    ) -> Result<(Self, broadcast::Receiver<Device>)> {
        let broadcast_addr: SocketAddr = std::env::var("BROADCAST_ADDR")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| "255.255.255.255:8765".parse().unwrap());

        let socket = UdpSocket::bind("0.0.0.0:0").await?;
        let _addr = socket.local_addr()?;

        let (event_sender, event_receiver) = broadcast::channel(100);

        let service = Self {
            socket: Arc::new(socket),
            device_service,
            event_sender,
            local_uuid,
            nickname,
            port,
            http_port,
            public_key,
            signing_public_key,
            broadcast_addr,
        };

        Ok((service, event_receiver))
    }

    /// 启动发现服务
    pub async fn start(&self) -> Result<()> {
        let socket = Arc::clone(&self.socket);
        let device_service = Arc::clone(&self.device_service);
        let event_sender = self.event_sender.clone();

        // 启动广播线程
        let broadcast_socket = Arc::clone(&socket);
        let broadcast_addr = self.broadcast_addr;
        let local_uuid = self.local_uuid.clone();
        let nickname = self.nickname.clone();
        let port = self.port;
        let http_port = self.http_port;
        let public_key = self.public_key.clone();
        let signing_public_key = self.signing_public_key.clone();

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(30));

            loop {
                interval.tick().await;

                match create_discovery_packet(
                    &local_uuid,
                    &nickname,
                    port,
                    http_port,
                    &public_key,
                    &signing_public_key,
                ) {
                    Ok(packet) => {
                        if let Ok(json) = serde_json::to_string(&packet) {
                            let _ = broadcast_socket
                                .send_to(json.as_bytes(), broadcast_addr)
                                .await;
                        }
                    }
                    Err(e) => {
                        tracing::error!("创建发现包失败: {}", e);
                    }
                }
            }
        });

        // 启动接收线程
        let local_uuid_clone = self.local_uuid.clone();
        tokio::spawn(async move {
            let mut buf = [0; 1024];

            loop {
                match socket.recv_from(&mut buf).await {
                    Ok((len, _addr)) => {
                        let data = &buf[..len];

                        if let Ok(packet_str) = std::str::from_utf8(data) {
                            if let Ok(packet) = serde_json::from_str::<DiscoveryPacket>(packet_str)
                            {
                                // 跳过自己的包
                                if packet.uuid == local_uuid_clone {
                                    continue;
                                }

                                // 验证包
                                if !validate_discovery_packet(&packet) {
                                    tracing::warn!("无效的发现包: {:?}", packet);
                                    continue;
                                }

                                // 转换为设备对象
                                let device = Device {
                                    uuid: packet.uuid.clone(),
                                    nickname: packet.nickname.clone(),
                                    ip_address: packet.ip.clone(),
                                    port: packet.port,
                                    http_port: packet.http_port,
                                    public_key: packet.public_key.clone(),
                                    signing_public_key: packet.signing_public_key.clone(),
                                    last_seen: chrono::Utc::now(),
                                    is_online: true,
                                };

                                // 保存设备
                                if let Err(e) = device_service.save_device(&device).await {
                                    tracing::error!("保存设备失败: {}", e);
                                }

                                // 发送事件
                                let _ = event_sender.send(device);
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("接收UDP数据失败: {}", e);
                    }
                }
            }
        });

        Ok(())
    }

    /// 手动广播一次
    pub async fn broadcast(&self) -> Result<()> {
        let packet = create_discovery_packet(
            &self.local_uuid,
            &self.nickname,
            self.port,
            self.http_port,
            &self.public_key,
            &self.signing_public_key,
        )?;

        let json = serde_json::to_string(&packet)?;
        self.socket
            .send_to(json.as_bytes(), self.broadcast_addr)
            .await?;

        Ok(())
    }
}
