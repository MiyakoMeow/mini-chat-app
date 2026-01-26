-- 用户表（本机设备信息）
CREATE TABLE IF NOT EXISTS users (
    uuid TEXT PRIMARY KEY NOT NULL,
    nickname TEXT NOT NULL,
    public_key TEXT NOT NULL,
    private_key TEXT NOT NULL,  -- 存储私钥（安全加密）
    signing_public_key TEXT NOT NULL,  -- Ed25519 签名公钥
    signing_private_key TEXT NOT NULL, -- Ed25519 签名私钥（安全加密）
    encryption_salt TEXT,  -- 密钥派生使用的随机盐
    created_at INTEGER NOT NULL,
    last_active INTEGER NOT NULL
);

-- 设备表（局域网内发现的设备）
CREATE TABLE IF NOT EXISTS devices (
    uuid TEXT PRIMARY KEY NOT NULL,
    nickname TEXT NOT NULL,
    ip_address TEXT NOT NULL,
    port INTEGER NOT NULL,
    http_port INTEGER NOT NULL,
    public_key TEXT NOT NULL,        -- X25519 公钥（用于加密）
    signing_public_key TEXT NOT NULL, -- Ed25519 公钥（用于签名）
    last_seen INTEGER NOT NULL,
    is_online INTEGER NOT NULL DEFAULT 1
);

-- 消息表
CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    conversation_uuid TEXT NOT NULL,
    from_uuid TEXT NOT NULL,
    to_uuid TEXT NOT NULL,
    message_type TEXT NOT NULL, -- 'text', 'image', 'video'
    content TEXT,               -- 文字内容（可选）
    file_path TEXT,             -- 文件存储路径
    file_size INTEGER,          -- 文件大小（字节）
    encrypted_content TEXT NOT NULL, -- 加密后的内容（base64）
    timestamp INTEGER NOT NULL,
    is_read INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (from_uuid) REFERENCES devices(uuid),
    FOREIGN KEY (to_uuid) REFERENCES devices(uuid)
);

-- 对话表
CREATE TABLE IF NOT EXISTS conversations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    uuid TEXT UNIQUE NOT NULL,
    peer_uuid TEXT NOT NULL,
    peer_nickname TEXT NOT NULL,
    last_message TEXT,
    last_message_time INTEGER NOT NULL,
    unread_count INTEGER NOT NULL DEFAULT 0
);

-- 创建索引
CREATE INDEX IF NOT EXISTS idx_messages_conversation ON messages(conversation_uuid);
CREATE INDEX IF NOT EXISTS idx_messages_timestamp ON messages(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_devices_last_seen ON devices(last_seen);
CREATE INDEX IF NOT EXISTS idx_conversations_peer ON conversations(peer_uuid);
CREATE INDEX IF NOT EXISTS idx_conversations_time ON conversations(last_message_time DESC);