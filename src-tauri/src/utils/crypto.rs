use anyhow::Result;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    XChaCha20Poly1305,
};
use x25519_dalek::{EphemeralSecret, PublicKey, StaticSecret};

/// 生成密钥对（用于设备注册）
pub fn generate_keypair() -> (String, String) {
    let private_key = StaticSecret::random_from_rng(&mut OsRng);
    let public_key = PublicKey::from(&private_key);

    (
        hex::encode(private_key.to_bytes()),
        hex::encode(public_key.as_bytes()),
    )
}

/// 从私钥字符串恢复密钥对
pub fn from_private_key(private_key_hex: &str) -> Result<CryptoService> {
    let private_bytes = hex::decode(private_key_hex)?;
    let private_array: [u8; 32] = private_bytes
        .try_into()
        .map_err(|_| anyhow::anyhow!("私钥长度错误"))?;
    let private_key = StaticSecret::from(private_array);
    let public_key = PublicKey::from(&private_key);

    Ok(CryptoService {
        private_key,
        public_key,
    })
}

/// 加密服务
pub struct CryptoService {
    private_key: StaticSecret,
    public_key: PublicKey,
}

impl CryptoService {
    /// 创建新的加密服务实例
    pub fn new() -> Self {
        let private_key = StaticSecret::random_from_rng(&mut OsRng);
        let public_key = PublicKey::from(&private_key);

        Self {
            private_key,
            public_key,
        }
    }

    /// 获取公钥（hex格式）
    pub fn get_public_key(&self) -> String {
        hex::encode(self.public_key.as_bytes())
    }

    /// 获取私钥（hex格式）
    pub fn get_private_key(&self) -> String {
        hex::encode(self.private_key.to_bytes())
    }

    /// ECDH密钥交换（使用临时密钥）
    pub fn derive_shared_key(&self, peer_public_key_hex: &str) -> Result<Vec<u8>> {
        let peer_bytes = hex::decode(peer_public_key_hex)?;
        let peer_array: [u8; 32] = peer_bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("公钥长度错误"))?;
        let peer_public_key = PublicKey::from(peer_array);

        // 使用临时密钥进行密钥交换（更安全）
        let ephemeral_secret = EphemeralSecret::random_from_rng(&mut OsRng);
        let _ephemeral_public = PublicKey::from(&ephemeral_secret);

        // 计算共享密钥
        let shared_secret = ephemeral_secret.diffie_hellman(&peer_public_key);

        // 使用共享密钥的前32字节作为密钥
        let key_bytes = shared_secret.as_bytes();
        let key = &key_bytes[..32];

        Ok(key.to_vec())
    }

    /// XChaCha20-Poly1305加密
    pub fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<String> {
        let cipher_key = chacha20poly1305::Key::from_slice(key);
        let cipher = XChaCha20Poly1305::new(&cipher_key);
        let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);

        let ciphertext = cipher
            .encrypt(&nonce, plaintext)
            .map_err(|e| anyhow::anyhow!("加密失败: {}", e))?;

        // 返回 base64(nonce + ciphertext)
        let mut combined = nonce.to_vec();
        combined.extend_from_slice(&ciphertext);

        Ok(STANDARD.encode(&combined))
    }

    /// XChaCha20-Poly1305解密
    pub fn decrypt(&self, encrypted_b64: &str, key: &[u8]) -> Result<Vec<u8>> {
        let combined = STANDARD.decode(encrypted_b64)?;

        if combined.len() < 24 {
            return Err(anyhow::anyhow!("数据格式错误"));
        }

        let (nonce_bytes, ciphertext) = combined.split_at(24);
        let nonce = chacha20poly1305::aead::Nonce::<XChaCha20Poly1305>::from_slice(nonce_bytes);

        let cipher_key = chacha20poly1305::Key::from_slice(key);
        let cipher = XChaCha20Poly1305::new(&cipher_key);

        let plaintext = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| anyhow::anyhow!("解密失败: {}", e))?;

        Ok(plaintext)
    }
}

/// 生成随机UUID
pub fn generate_uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// 获取本机IP地址
pub fn get_local_ip() -> Result<String> {
    use std::net::UdpSocket;

    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect("8.8.8.8:80")?;
    let _local_addr = socket.local_addr()?;

    match _local_addr.ip() {
        std::net::IpAddr::V4(ipv4) => Ok(ipv4.to_string()),
        std::net::IpAddr::V6(_) => Err(anyhow::anyhow!("不支持IPv6")),
    }
}
