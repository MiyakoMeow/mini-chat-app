use super::crypto::get_local_ip;
use crate::models::DiscoveryPacket;
use anyhow::Result;

/// 创建发现包
pub fn create_discovery_packet(
    uuid: &str,
    nickname: &str,
    port: u16,
    http_port: u16,
    public_key: &str,
    signing_public_key: &str,
) -> Result<DiscoveryPacket> {
    let ip = get_local_ip()?;
    let timestamp = chrono::Utc::now().timestamp();

    Ok(DiscoveryPacket {
        r#type: "discovery".to_string(),
        uuid: uuid.to_string(),
        nickname: nickname.to_string(),
        ip,
        port,
        http_port,
        public_key: public_key.to_string(),
        signing_public_key: signing_public_key.to_string(),
        timestamp,
    })
}

/// 验证发现包
pub fn validate_discovery_packet(packet: &DiscoveryPacket) -> bool {
    // 验证时间戳（不能超过5分钟）
    let now = chrono::Utc::now().timestamp();
    let time_diff = (now - packet.timestamp).abs();

    if time_diff > 300 {
        return false;
    }

    // 验证UUID格式
    if uuid::Uuid::parse_str(&packet.uuid).is_err() {
        return false;
    }

    // 验证端口范围
    if packet.port == 0 || packet.http_port == 0 {
        return false;
    }

    true
}
