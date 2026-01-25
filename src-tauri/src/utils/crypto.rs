use anyhow::Result;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    XChaCha20Poly1305,
};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use pbkdf2::{hmac::Hmac, pbkdf2};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};

/// 生成密钥对（用于设备注册）
pub fn generate_keypair() -> (String, String) {
    let private_key = StaticSecret::random_from_rng(OsRng);
    let public_key = PublicKey::from(&private_key);

    (
        hex::encode(private_key.to_bytes()),
        hex::encode(public_key.as_bytes()),
    )
}

/// 从私钥字符串恢复密钥对
pub fn from_private_key(private_key_hex: &str) -> Result<CryptoService> {
    CryptoService::from_private_key_hex(private_key_hex)
}

/// 加密服务
pub struct CryptoService {
    private_key: StaticSecret,
    public_key: PublicKey,
    signing_service: Option<SigningService>,
}

impl Default for CryptoService {
    fn default() -> Self {
        Self::new()
    }
}

impl CryptoService {
    /// 创建新的加密服务实例
    pub fn new() -> Self {
        let private_key = StaticSecret::random_from_rng(OsRng);
        let public_key = PublicKey::from(&private_key);
        let signing_service = None;

        Self {
            private_key,
            public_key,
            signing_service,
        }
    }

    /// 从私钥字符串创建加密服务实例
    pub fn from_private_key_hex(private_key_hex: &str) -> Result<Self> {
        let private_bytes = hex::decode(private_key_hex)?;
        let private_array: [u8; 32] = private_bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("私钥长度错误"))?;
        let private_key = StaticSecret::from(private_array);
        let public_key = PublicKey::from(&private_key);

        let signing_service = match SigningService::from_x25519_private_key(private_key_hex) {
            Ok(svc) => Some(svc),
            Err(e) => {
                tracing::warn!("初始化签名服务失败: {}", e);
                None
            }
        };

        Ok(Self {
            private_key,
            public_key,
            signing_service,
        })
    }

    /// 获取公钥（hex格式）
    pub fn get_public_key(&self) -> String {
        hex::encode(self.public_key.as_bytes())
    }

    /// 获取私钥（hex格式）
    pub fn get_private_key(&self) -> String {
        hex::encode(self.private_key.to_bytes())
    }

    /// ECDH密钥交换（使用静态密钥）
    pub fn derive_shared_key(&self, peer_public_key_hex: &str) -> Result<Vec<u8>> {
        let peer_bytes = hex::decode(peer_public_key_hex)?;
        let peer_array: [u8; 32] = peer_bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("公钥长度错误"))?;
        let peer_public_key = PublicKey::from(peer_array);

        // 使用静态私钥进行密钥交换
        let shared_secret = self.private_key.diffie_hellman(&peer_public_key);

        // 使用共享密钥的前32字节作为密钥
        let key_bytes = shared_secret.as_bytes();
        let key = &key_bytes[..32];

        Ok(key.to_vec())
    }

    /// XChaCha20-Poly1305加密
    pub fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<String> {
        let cipher_key = chacha20poly1305::Key::from_slice(key);
        let cipher = XChaCha20Poly1305::new(cipher_key);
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
        let cipher = XChaCha20Poly1305::new(cipher_key);

        let plaintext = cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| anyhow::anyhow!("解密失败: {}", e))?;

        Ok(plaintext)
    }

    /// 对数据进行签名
    pub fn sign(&self, data: &[u8]) -> Option<String> {
        self.signing_service.as_ref().map(|svc| svc.sign(data))
    }

    /// 验证签名
    pub fn verify_signature(
        &self,
        public_key_hex: &str,
        data: &[u8],
        signature_base64: &str,
    ) -> Result<bool> {
        verify_signature(public_key_hex, data, signature_base64)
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

/// 从UUID派生加密密钥
pub fn derive_key_from_uuid(uuid: &str) -> [u8; 32] {
    let salt = format!("mini-chat-salt-{}", uuid);
    let mut key = [0u8; 32];

    let _ = pbkdf2::<Hmac<Sha256>>(uuid.as_bytes(), salt.as_bytes(), 100_000, &mut key);

    key
}

/// 加密私钥
pub fn encrypt_private_key(private_key: &str, uuid: &str) -> Result<String> {
    let key = derive_key_from_uuid(uuid);
    let cipher_key = chacha20poly1305::Key::from_slice(&key);
    let cipher = XChaCha20Poly1305::new(cipher_key);
    let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);

    let ciphertext = cipher
        .encrypt(&nonce, private_key.as_bytes())
        .map_err(|e| anyhow::anyhow!("私钥加密失败: {}", e))?;

    let mut combined = nonce.to_vec();
    combined.extend_from_slice(&ciphertext);

    Ok(STANDARD.encode(&combined))
}

/// 解密私钥
pub fn decrypt_private_key(encrypted_key: &str, uuid: &str) -> Result<String> {
    let key = derive_key_from_uuid(uuid);
    let combined = STANDARD.decode(encrypted_key)?;

    if combined.len() < 24 {
        return Err(anyhow::anyhow!("加密私钥格式错误"));
    }

    let (nonce_bytes, ciphertext) = combined.split_at(24);
    let nonce = chacha20poly1305::aead::Nonce::<XChaCha20Poly1305>::from_slice(nonce_bytes);

    let cipher_key = chacha20poly1305::Key::from_slice(&key);
    let cipher = XChaCha20Poly1305::new(cipher_key);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| anyhow::anyhow!("私钥解密失败: {}", e))?;

    String::from_utf8(plaintext).map_err(|e| anyhow::anyhow!("私钥解码失败: {}", e))
}

/// 签名服务
pub struct SigningService {
    signing_key: SigningKey,
}

impl SigningService {
    /// 从X25519私钥创建签名服务
    pub fn from_x25519_private_key(private_key_hex: &str) -> Result<Self> {
        let private_bytes = hex::decode(private_key_hex)?;
        let private_array: [u8; 32] = private_bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("私钥长度错误"))?;

        // 使用X25519私钥的哈希作为Ed25519的种子
        let seed: [u8; 32] = Sha256::digest(&private_array).into();
        let signing_key = SigningKey::from(seed);

        Ok(Self { signing_key })
    }

    /// 对消息进行签名
    pub fn sign(&self, data: &[u8]) -> String {
        let signature: Signature = self.signing_key.sign(data);
        STANDARD.encode(signature.to_bytes())
    }

    /// 获取验证公钥
    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing_key.verifying_key()
    }
}

/// 验证消息签名
pub fn verify_signature(public_key_hex: &str, data: &[u8], signature_base64: &str) -> Result<bool> {
    let public_bytes = hex::decode(public_key_hex)?;
    let public_array: [u8; 32] = public_bytes
        .try_into()
        .map_err(|_| anyhow::anyhow!("公钥长度错误"))?;

    // 使用X25519公钥的哈希作为Ed25519的公钥
    let seed: [u8; 32] = Sha256::digest(&public_array).into();
    let verifying_key =
        VerifyingKey::from_bytes(&seed).map_err(|e| anyhow::anyhow!("无效的公钥: {}", e))?;

    let signature_bytes = STANDARD.decode(signature_base64)?;
    let signature = Signature::from_slice(&signature_bytes)
        .map_err(|e| anyhow::anyhow!("无效的签名: {}", e))?;

    verifying_key
        .verify_strict(data, &signature)
        .map(|_| true)
        .map_err(|e| anyhow::anyhow!("签名验证失败: {}", e))
}
