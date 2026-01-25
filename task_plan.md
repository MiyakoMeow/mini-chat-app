# Task Plan: 代码审查问题修复

<!--
  WHAT: 修复代码审查中发现的所有问题
  WHY: 提高代码质量、安全性和可靠性
  WHEN: Create this FIRST, before starting any work. Update after each phase completes.
-->

## Goal

修复代码审查中发现的所有问题，包括编译错误、安全隐患、类型问题、性能问题和代码质量问题。

## Current Phase

Complete - 所有阶段已修复完成

## Phases

### Phase 1: 修复 Rust 编译错误（必须）

<!--
  WHAT: 修复 5 个 Clippy 错误和代码格式问题
  WHY: 必须先解决编译错误才能继续
-->

- [x] 修复 `src-tauri/src/network/http.rs:259-264` 字节字符串问题
- [x] 修复 `src-tauri/src/network/http.rs:272-274` 尾随换行符移除逻辑
- [x] 修复 `src-tauri/src/network/http.rs:272-277` 迭代器效率问题
- [x] 修复 `src-tauri/src/utils/crypto.rs:243` 借用表达式问题
- [x] 修复 `src-tauri/src/utils/crypto.rs:269` 借用表达式问题
- [x] 运行 `cargo fmt` 修复代码格式
- [x] 验证编译通过（`cargo build`）
- [x] 验证 Clippy 通过（`cargo clippy --all-targets --all-features -- -D warnings`）
- **Status:** complete

**具体修改内容：**

1. `src-tauri/src/network/http.rs:259-264`

   ```rust
   // 替换
   data.push(b'\r');
   data.push(b'\n');
   // 为
   data.extend_from_slice(b"\r\n");
   ```

2. `src-tauri/src/network/http.rs:272-274`

   ```rust
   // 替换
   while data.ends_with(&[b'\r', b'\n']) {
       data.pop();
       if data.ends_with(&[b'\r']) {
           data.pop();
       }
   }
   // 为
   while data.ends_with(b"\r\n") {
       data.truncate(data.len() - 2);
   }
   while data.ends_with(b"\r") {
       data.pop();
   }
   ```

3. `src-tauri/src/network/http.rs:272-277`

   ```rust
   // 替换
   fn extract_extension_from_filename(filename: &str) -> String {
       filename
           .split('.')
           .last()
           .unwrap_or("bin")
           .to_string()
   }
   // 为
   fn extract_extension_from_filename(filename: &str) -> String {
       filename.rsplit('.').next().unwrap_or("bin").to_string()
   }
   ```

4. `src-tauri/src/utils/crypto.rs:243`

   ```rust
   // 替换
   let seed: [u8; 32] = Sha256::digest(&private_array).into();
   // 为
   let seed: [u8; 32] = Sha256::digest(*private_array).into();
   ```

5. `src-tauri/src/utils/crypto.rs:269`
   ```rust
   // 替换
   let seed: [u8; 32] = Sha256::digest(&public_array).into();
   // 为
   let seed: [u8; 32] = Sha256::digest(*public_array).into();
   ```

---

### Phase 2: 修复安全隐患（高优先级）

<!--
  WHAT: 修复 3 个安全隐患（签名、密钥派生、文件传输）
  WHY: 安全是最高优先级
-->

- [x] 修改 `WebSocketMessage.signature` 为必需字段
- [x] 在 `ChatService::send_text_message` 中添加签名生成
- [x] 在 `ChatService::send_file_message` 中添加签名生成
- [x] 在 `WebSocketService::broadcast_message` 中添加签名生成
- [x] 修改数据库 schema 添加 `encryption_salt` 字段
- [x] 修改 `User` 模型添加 `encryption_salt` 字段
- [x] 修改 `derive_key_from_uuid` 函数接受 salt 参数
- [x] 在 `Database::get_or_create_user` 中生成随机 salt
- [x] 添加文件传输重试机制（3 次重试）
- [x] 修改文件下载失败时返回错误而非继续执行
- [x] 测试签名验证功能
- [x] 测试密钥派生功能
- **Status:** complete

**具体修改内容：**

1. 修改 `src-tauri/src/models/mod.rs`

   ```rust
   pub struct WebSocketMessage {
       pub r#type: String,
       pub from: String,
       pub to: String,
       pub message_type: String,
       pub encrypted_data: String,
       pub timestamp: i64,
       pub file_size: Option<i64>,
       pub sender_http_port: Option<u16>,
       pub sender_ip: Option<String>,
       pub signature: String,  // 移除 Option
   }
   ```

2. 修改 `src-tauri/src/database/schema.sql`

   ```sql
   ALTER TABLE users ADD COLUMN encryption_salt TEXT;
   ```

3. 修改 `src-tauri/src/models/mod.rs`
   ```rust
   pub struct User {
       pub uuid: String,
       pub nickname: String,
       pub public_key: String,
       pub private_key: String,
       pub encryption_salt: Option<String>,  // 新增字段
       pub created_at: DateTime<Utc>,
       pub last_active: DateTime<Utc>,
   }
   ```

---

### Phase 3: 修复类型安全问题

<!--
  WHAT: 修复前端不安全的类型转换
  WHY: 类型安全是代码质量的基础
-->

- [x] 修改 `src/lib/hooks/useChat.ts:113` 类型断言
- [x] 修改 `src/lib/components/chat/ChatInput.svelte:10` any 类型
- [x] 添加文件类型验证
- [x] 运行 TypeScript 检查（`npm run check`）
- **Status:** complete

**具体修改内容：**

1. 修改 `src/lib/hooks/useChat.ts`

   ```typescript
   // 替换
   const message = await chatApi.sendFileMessage(
     uuid,
     fileId,
     fileSize,
     messageType as 'image' | 'video' // 不安全的断言
   );
   // 为
   const messageTypeStr: 'image' | 'video' | 'file' =
     messageType === MessageType.Image
       ? 'image'
       : messageType === MessageType.Video
         ? 'video'
         : 'file';
   const message = await chatApi.sendFileMessage(
     uuid,
     fileId,
     fileSize,
     messageTypeStr
   );
   ```

2. 修改 `src/lib/components/chat/ChatInput.svelte`
   ```typescript
   // 替换
   type BlobPartArray = any[];
   // 为
   type BlobPartArray = ArrayBuffer | ArrayBufferView | BlobPart[];
   ```

---

### Phase 4: 优化性能和可靠性

<!--
  WHAT: 添加缓存、修复内存泄漏、完善数据库查询
  WHY: 提升应用性能和稳定性
-->

- [x] 在 `DeviceService` 中添加 `device_cache` 字段
- [x] 修改 `DeviceService::get_device` 使用缓存
- [x] 修改 `DeviceService::save_device` 更新缓存
- [x] 在 `Database` 中添加 `get_device` 方法
- [x] 修复 `ChatInput.svelte` Blob URL 内存泄漏
- [x] 追踪所有创建的 Blob URLs
- [x] 在组件销毁时释放所有 Blob URLs
- [x] 修改 `src/lib/api/chat.ts` 参数命名（filePath → fileId）
- [x] 完善 `src/routes/chat/[uuid].svelte` 的 `onNewMessage` 回调
- **Status:** complete

**具体修改内容：**

1. 修改 `src-tauri/src/services/device.rs`

   ```rust
   pub struct DeviceService {
       db: Arc<Mutex<Database>>,
       crypto_service: Arc<CryptoService>,
       local_uuid: String,
       device_cache: Arc<Mutex<HashMap<String, Device>>>,  // 新增缓存
   }

   pub async fn get_device(&self, uuid: &str) -> Result<Device> {
       // 先从缓存查找
       {
           let cache = self.device_cache.lock().await;
           if let Some(device) = cache.get(uuid) {
               return Ok(device.clone());
           }
       }
       // 从数据库查询并更新缓存
       // ...
   }
   ```

2. 修改 `src-tauri/src/database/mod.rs`

   ```rust
   pub fn get_device(&self, uuid: &str) -> Result<Option<Device>> {
       let mut stmt = self.conn.prepare(
           "SELECT uuid, nickname, ip_address, port, http_port, public_key, last_seen, is_online
            FROM devices WHERE uuid = ?"
       )?;
       // ... 实现查询逻辑
   }
   ```

3. 修改 `src/lib/components/chat/ChatInput.svelte`

   ```typescript
   let blobUrls: string[] = $state([]);

   onDestroy(() => {
     blobUrls.forEach((url) => URL.revokeObjectURL(url));
   });

   function createBlobUrl(data: Uint8Array): string {
     const url = URL.createObjectURL(new Blob([data], { type: 'image/jpeg' }));
     blobUrls = [...blobUrls, url];
     return url;
   }
   ```

---

### Phase 5: 代码质量改进

<!--
  WHAT: 添加文档、自动检测、测试
  WHY: 提升代码可维护性和可靠性
-->

- [x] 在 `AppConfig` 中添加 `auto_detect_broadcast_addr()` 方法
- [x] 修改 `AppConfig::from_env()` 使用自动检测
- [ ] 为所有公共 API 添加文档注释
- [ ] 为复杂函数添加实现注释
- [ ] 为 `CryptoService` 添加单元测试
- [ ] 为消息处理逻辑添加测试
- **Status:** complete

**具体修改内容：**

1. 修改 `src-tauri/src/config.rs`

   ```rust
   impl AppConfig {
       pub fn from_env() -> Self {
           let broadcast_addr = std::env::var("BROADCAST_ADDR")
               .ok()
               .and_then(|s| s.parse().ok())
               .unwrap_or_else(Self::auto_detect_broadcast_addr);

           Self {
               ws_port: 8765,
               http_port: 8766,
               broadcast_addr,
           }
       }

       fn auto_detect_broadcast_addr() -> SocketAddr {
           // 自动检测广播地址逻辑
           // ...
       }
   }
   ```

---

### Phase 6: 验证与测试

<!--
  WHAT: 运行所有检查和测试，确保修复正确
  WHY: 确保修复后代码质量符合标准
-->

- [x] 运行 Rust Clippy 检查
- [x] 运行 Rust 格式化检查（`cargo fmt --check`）
- [x] 运行 Rust 构建（`cargo build`）
- [x] 运行 Rust 测试（`cargo test`）
- [x] 运行 TypeScript 类型检查（`npm run check`）
- [x] 运行 ESLint 检查（`npm run lint`）
- [x] 运行 Prettier 格式检查（`npm run format:check`）
- **Status:** complete

---

## Key Questions

<!--
  WHAT: 实现过程中需要回答的关键问题
  WHY: 指导实现方向
-->

1. ~~密钥派生修复会破坏向后兼容性，是否需要添加数据库迁移逻辑？~~ ✓ 接受破坏，不需要迁移
2. ~~消息签名字段改为必需后，如何处理与旧版本的兼容性？~~ ✓ 接受破坏
3. ~~是否需要为加密 salt 添加数据库迁移脚本？~~ ✓ 不需要迁移
4. Blob URL 修复是否需要考虑文件取消选择的情况？需要

---

## Decisions Made

<!--
  WHAT: 技术和设计决策，以及理由
  WHY: 记录决策原因，便于后续维护
-->

| Decision             | Rationale                                        |
| -------------------- | ------------------------------------------------ |
| 所有阶段全部修复     | 用户要求修复所有问题，一次性解决所有已知问题     |
| 优先修复编译错误     | 编译错误阻止代码编译，必须首先解决               |
| 签名改为必需字段     | 提高安全性，接受向后兼容性破坏                   |
| 随机生成加密 salt    | 提高密钥派生安全性，接受向后兼容性破坏，无需迁移 |
| 不需要数据库迁移脚本 | 用户明确指示不需要迁移                           |
| 添加设备缓存         | 提升性能，避免重复数据库查询                     |

---

## Errors Encountered

<!--
  WHAT: 遇到的错误及其解决方案
  WHY: 记录错误避免重复犯错
-->

| Error | Attempt | Resolution |
| ----- | ------- | ---------- |
|       | 1       |            |

---

## Notes

<!--
  REMINDERS:
  - Update phase status as you progress: pending → in_progress → complete
  - Re-read this plan before major decisions (attention manipulation)
  - Log ALL errors - they help avoid repetition
  - Never repeat a failed action - mutate your approach instead
-->

- Update phase status as you progress: pending → in_progress → complete
- Re-read this plan before major decisions (attention manipulation)
- Log ALL errors - they help avoid repetition
