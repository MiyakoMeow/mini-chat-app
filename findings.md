# Findings & Decisions

## Requirements

根据用户需求分析：

- **联系人跳转**: 点击联系人后直接进入聊天界面（当前仅选中，未跳转）
- **文件发送**: 支持发送图片和普通文件
- **文件显示**: 在消息气泡中正确显示图片和文件
- **前后端检查**: 确保前后端逻辑完整

## Research Findings

### 现状分析

#### 1. 路由跳转问题

**ContactList.svelte**:

- 当前实现：`onclick={() => onSelect(device)}` 仅触发回调，修改状态
- 缺失：没有路由跳转逻辑
- MainLayout 中的 selectContact 函数只设置了 `selectedContactUuid` 和 `selectedConversationUuid`，没有导航

**路由结构**:

- 主页面：`src/routes/+page.svelte` (MainLayout 组件)
- 聊天详情：`src/routes/chat/[uuid].svelte`
- 使用 SvelteKit 的路由系统

#### 2. 文件传输前端API

**src/lib/api/chat.ts**:

```typescript
export const fileApi = {
  async uploadFile(data: Uint8Array, extension: string): Promise<string> {
    return invoke('upload_file', { data: Array.from(data), extension });
  },

  async downloadFile(fileId: string): Promise<Uint8Array> {
    const data = await invoke<number[]>('get_file_data', { fileId });
    return new Uint8Array(data);
  },
};
```

- `uploadFile`: 将文件数据上传到后端
- `downloadFile`: 通过 fileId 下载文件数据

**chatApi.sendFileMessage**:

```typescript
async sendFileMessage(
  toUuid: string,
  filePath: string,
  fileSize: number,
  messageType: 'image' | 'video'
): Promise<Message>
```

- 用于发送文件消息
- 注意：参数是 `filePath` 而非 `fileId`，这与 fileApi 的返回值不匹配

#### 3. 文件传输后端服务

**FileService (src-tauri/src/services/file.rs)**:

```rust
pub async fn save_file(&mut self, data: Vec<u8>, extension: &str) -> Result<String>  // 返回 file_id
pub fn get_file_path(&self, file_id: &str) -> Option<PathBuf>  // 获取文件路径
pub async fn get_file_data(&self, file_id: &str) -> Result<Option<Vec<u8>>>  // 获取文件数据
pub async fn delete_file(&mut self, file_id: &str) -> Result<()>
```

- 使用 `HashMap<String, PathBuf>` 存储 file_id 到文件路径的映射
- 文件保存在 `dirs::data_dir()/mini-chat/uploads/`

**HttpService (src-tauri/src/network/http.rs)**:

- 提供 HTTP 文件服务（端口 8766）
- GET `/file/{file_id}`: 下载文件
- POST `/upload`: 上传文件（当前实现不完整）

#### 4. 已注册的 Tauri 命令

**src-tauri/src/lib.rs**:

```rust
invoke_handler(tauri::generate_handler![
    get_local_uuid,
    get_online_devices,
    get_conversations,
    get_messages,
    send_text_message,
    send_file_message,
    mark_messages_read,
    start_network_services,
])
```

**缺失的命令**:

- `upload_file` - fileApi 依赖但未注册
- `get_file_data` - fileApi 依赖但未注册

#### 5. 消息类型支持

**MessageType (src/lib/models.ts)**:

```typescript
export enum MessageType {
  Text = 'text',
  Image = 'image',
  Video = 'video',
}
```

**Message 类型**:

```typescript
{
  id?: number;
  conversation_uuid: string;
  from_uuid: string;
  to_uuid: string;
  message_type: MessageType;
  content?: string;
  file_path?: string;  // 文件路径
  file_size?: number;
  encrypted_content: string;
  timestamp: Date;
  is_read: boolean;
}
```

#### 6. WebSocket 文件消息处理

**src-tauri/src/network/websocket.rs**:

```rust
let message = Message {
    // ...
    content: if ws_msg.message_type == "text" { Some(content_str) } else { None },
    file_path: None,  // 当前固定为 None，需要修改
    file_size: None,  // 当前固定为 None，需要修改
    // ...
};
```

- 接收文件消息时，`file_path` 和 `file_size` 没有被设置
- 解密后的 `content_str` 应该是文件路径

#### 7. 消息气泡显示

**MessageBubble.svelte**:

```svelte
{#if message.message_type === 'text'}
  <p class="break-words">{message.content}</p>
{:else}
  <span class="italic">
    [文件: {message.message_type}]
  </span>
{/if}
```

- 当前仅显示 `[文件: image]` 或 `[文件: video]`
- 没有图片显示功能
- 没有文件下载功能

### Tauri 文件选择 API

需要使用 Tauri 的对话框 API：

```typescript
import { open } from '@tauri-apps/plugin-dialog';
import { readBinaryFile } from '@tauri-apps/plugin-fs';
```

或者使用基本的文件系统 API：

```typescript
import { open } from '@tauri-apps/api/dialog';
import { readBinaryFile } from '@tauri-apps/api/fs';
```

## Technical Decisions

| Decision                     | Rationale                             |
| ---------------------------- | ------------------------------------- |
| 使用 Tauri 的 open 对话框    | 原生支持，跨平台一致性好              |
| 文件先上传到本地 FileService | 避免在 WebSocket 中传输大块二进制数据 |
| 图片直接在消息气泡中显示     | 提升用户体验，无需额外点击            |
| 文件类型基于扩展名判断       | 简单有效，不需要复杂的 MIME 类型检测  |

## Issues Encountered

| Issue                                                            | Resolution                     |
| ---------------------------------------------------------------- | ------------------------------ |
| fileApi.uploadFile 返回 fileId，但 sendFileMessage 需要 filePath | 需要统一参数或修改调用方式     |
| WebSocket 接收文件消息时未设置 file_path 和 file_size            | 需要修改 websocket.rs 处理逻辑 |
| 后端缺少 upload_file 和 get_file_data 命令                       | 需要在 lib.rs 中注册这两个命令 |

## Resources

- Tauri 文件选择 API: https://v2.tauri.app/plugin/dialog/
- Tauri 文件系统 API: https://v2.tauri.app/plugin/fs/
- SvelteKit 路由: https://kit.svelte.dev/docs/routing

## Visual/Browser Findings

- 查看现有 ChatInput.svelte: 只有文本输入框和发送按钮，没有文件选择按钮
- 查看 MessageBubble.svelte: 文件消息仅显示 `[文件: type]` 占位符
- 查看 MainLayout.svelte: selectContact 函数只修改状态，没有路由跳转

---

_Update this file after every 2 view/browser/search operations_
_This prevents visual information from being lost_
