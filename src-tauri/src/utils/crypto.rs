use anyhow::Result;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng};
use chacha20poly1305::XChaCha20Poly1305;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use x25519_dalek::{PublicKey, StaticSecret};

pub fn generate_keypair() -> (String, String) {
    let private_key = StaticSecret::random_from_rng(OsRng);
    let public_key = PublicKey::from(&private_key);
    (
        hex::encode(private_key.to_bytes()),
        hex::encode(public_key.as_bytes()),
    )
}

pub fn generate_signing_keypair() -> (String, String) {
    let secret = rand::random::<[u8; 32]>();
    let signing_key = SigningKey::from_bytes(&secret);
    (
        hex::encode(signing_key.as_bytes()),
        hex::encode(signing_key.verifying_key().as_bytes()),
    )
}

pub struct CryptoService {
    private_key: StaticSecret,
    pub public_key: PublicKey,
    signing_key: Option<SigningKey>,
}

impl Default for CryptoService {
    fn default() -> Self {
        Self::new()
    }
}

impl CryptoService {
    pub fn new() -> Self {
        let private_key = StaticSecret::random_from_rng(OsRng);
        let public_key = PublicKey::from(&private_key);
        let secret = rand::random::<[u8; 32]>();
        let signing_key = Some(SigningKey::from_bytes(&secret));
        Self {
            private_key,
            public_key,
            signing_key,
        }
    }

    pub fn from_private_key_hex(private_key_hex: &str) -> Result<Self> {
        let private_bytes = hex::decode(private_key_hex)?;
        let private_array: [u8; 32] = private_bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("私钥长度错误"))?;
        let private_key = StaticSecret::from(private_array);
        let public_key = PublicKey::from(&private_key);
        let secret = rand::random::<[u8; 32]>();
        let signing_key = Some(SigningKey::from_bytes(&secret));
        Ok(Self {
            private_key,
            public_key,
            signing_key,
        })
    }

    pub fn from_keys(private_key_hex: &str, signing_private_key_hex: &str) -> Result<Self> {
        let private_bytes = hex::decode(private_key_hex)?;
        let private_array: [u8; 32] = private_bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("私钥长度错误"))?;
        let private_key = StaticSecret::from(private_array);
        let public_key = PublicKey::from(&private_key);
        let signing_bytes = hex::decode(signing_private_key_hex)?;
        let signing_key = Some(SigningKey::from_keypair_bytes(
            signing_bytes
                .as_slice()
                .try_into()
                .map_err(|_| anyhow::anyhow!("签名私钥长度错误"))?,
        )?);
        Ok(Self {
            private_key,
            public_key,
            signing_key,
        })
    }

    pub fn get_public_key(&self) -> String {
        hex::encode(self.public_key.as_bytes())
    }
    pub fn get_private_key(&self) -> String {
        hex::encode(self.private_key.to_bytes())
    }

    pub fn derive_shared_key(&self, peer_public_key_hex: &str) -> Result<Vec<u8>> {
        let peer_bytes = hex::decode(peer_public_key_hex)?;
        let peer_array: [u8; 32] = peer_bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("公钥长度错误"))?;
        let peer_public_key = PublicKey::from(peer_array);
        let shared_secret = self.private_key.diffie_hellman(&peer_public_key);
        Ok(shared_secret.as_bytes()[..32].to_vec())
    }

    pub fn encrypt(&self, plaintext: &[u8], key: &[u8]) -> Result<String> {
        let cipher_key = chacha20poly1305::Key::from_slice(key);
        let cipher = XChaCha20Poly1305::new(cipher_key);
        let nonce = XChaCha20Poly1305::generate_nonce(OsRng);
        let ciphertext = cipher
            .encrypt(&nonce, plaintext)
            .map_err(|e| anyhow::anyhow!("加密失败: {}", e))?;
        let mut combined = nonce.to_vec();
        combined.extend_from_slice(&ciphertext);
        Ok(STANDARD.encode(&combined))
    }

    pub fn decrypt(&self, encrypted_b64: &str, key: &[u8]) -> Result<Vec<u8>> {
        let combined = STANDARD.decode(encrypted_b64)?;
        if combined.len() < 24 {
            return Err(anyhow::anyhow!("数据格式错误"));
        }
        let (nonce_bytes, ciphertext) = combined.split_at(24);
        let nonce = chacha20poly1305::aead::Nonce::<XChaCha20Poly1305>::from_slice(nonce_bytes);
        let cipher_key = chacha20poly1305::Key::from_slice(key);
        let cipher = XChaCha20Poly1305::new(cipher_key);
        cipher
            .decrypt(nonce, ciphertext)
            .map_err(|e| anyhow::anyhow!("解密失败: {}", e))
    }

    pub fn sign(&self, data: &[u8]) -> Option<String> {
        self.signing_key
            .as_ref()
            .map(|key| STANDARD.encode(key.sign(data).to_bytes()))
    }

    pub fn get_signing_public_key(&self) -> String {
        self.signing_key
            .as_ref()
            .map(|k| hex::encode(k.verifying_key().as_bytes()))
            .unwrap_or_default()
    }

    pub fn get_signing_private_key(&self) -> String {
        self.signing_key
            .as_ref()
            .map(|k| hex::encode(k.as_bytes()))
            .unwrap_or_default()
    }

    pub fn verify_signature(
        &self,
        public_key_hex: &str,
        data: &[u8],
        signature_base64: &str,
    ) -> Result<bool> {
        verify_signature(public_key_hex, data, signature_base64)
    }
}

pub fn generate_uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub fn get_local_ip() -> Result<String> {
    use std::net::UdpSocket;
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect("8.8.8.8:80")?;
    match socket.local_addr()?.ip() {
        std::net::IpAddr::V4(ipv4) => Ok(ipv4.to_string()),
        _ => Err(anyhow::anyhow!("不支持IPv6")),
    }
}

pub fn derive_key_from_uuid(uuid: &str, salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    let _ = pbkdf2::pbkdf2::<pbkdf2::hmac::Hmac<sha2::Sha256>>(
        uuid.as_bytes(),
        salt,
        100_000,
        &mut key,
    );
    key
}

pub fn encrypt_private_key(private_key: &str, uuid: &str, salt: &[u8]) -> Result<String> {
    let key = derive_key_from_uuid(uuid, salt);
    let cipher_key = chacha20poly1305::Key::from_slice(&key);
    let cipher = XChaCha20Poly1305::new(cipher_key);
    let nonce = XChaCha20Poly1305::generate_nonce(OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, private_key.as_bytes())
        .map_err(|e| anyhow::anyhow!("私钥加密失败: {}", e))?;
    Ok(STANDARD.encode([nonce.to_vec(), ciphertext].concat()))
}

pub fn decrypt_private_key(encrypted_key: &str, uuid: &str, salt: &[u8]) -> Result<String> {
    let key = derive_key_from_uuid(uuid, salt);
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

pub fn verify_signature(public_key_hex: &str, data: &[u8], signature_base64: &str) -> Result<bool> {
    let public_bytes = hex::decode(public_key_hex)?;
    let public_array: [u8; 32] = public_bytes
        .try_into()
        .map_err(|_| anyhow::anyhow!("公钥长度错误"))?;
    let verifying_key = VerifyingKey::from_bytes(&public_array)
        .map_err(|e| anyhow::anyhow!("无效的公钥: {}", e))?;
    let signature_bytes = STANDARD.decode(signature_base64)?;
    let signature = Signature::from_slice(&signature_bytes)
        .map_err(|e| anyhow::anyhow!("无效的签名: {}", e))?;
    verifying_key
        .verify_strict(data, &signature)
        .map(|_| true)
        .map_err(|e| anyhow::anyhow!("签名验证失败: {}", e))
}
