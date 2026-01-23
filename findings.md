# Findings & Decisions

## Requirements

- **实现方式**: 完全重构现有界面
- **桌面端布局**: 三栏布局（联系人列表 + 聊天列表 + 聊天窗口）
- **移动端布局**: 单栏布局（聊天列表页 ↔ 聊天详情页切换）
- **配色方案**: 保留当前渐变色主题（indigo到purple）
- **主题支持**: 支持亮色/暗色模式切换
- **核心功能**: 在线设备、聊天记录、实时消息、未读计数

## Research Findings

### 现有项目分析

- **技术栈**: Tauri 2.0 + SvelteKit + TypeScript + Tailwind CSS v4
- **主要页面**:
  - `src/routes/+page.svelte` - 设备列表和聊天记录主页（双栏布局）
  - `src/routes/chat/[uuid].svelte` - 聊天详情页
- **现有功能**:
  - 在线设备发现和显示
  - 聊天记录管理
  - 实时消息发送和接收
  - 设备在线/离线状态
  - 未读消息计数
- **API接口**:
  - `getDevices()`: 获取在线设备列表
  - `getConversations()`: 获取对话列表
  - `getMessages(conversationUuid)`: 获取消息
  - `sendTextMessage(toUuid, content)`: 发送文本消息
  - `sendFileMessage()`: 发送文件消息（图片/视频）
  - `markMessagesRead(conversationUuid)`: 标记已读
  - `getLocalUuid()`: 获取本地设备UUID
- **状态管理**:
  - Svelte stores管理devices, messages, conversations, selectedDevice
  - 两个store文件存在selectedDevice重复导出（chat.ts和device.ts）

### 现有界面特点

- 使用Tailwind CSS v4
- 渐变色头像（indigo到purple）
- 白色卡片背景
- 简单的hover效果
- 左右布局（设备列表 + 聊天列表）

### 类微信界面特点分析

根据微信UI模式：

- **移动端**: 单页面，聊天列表→聊天窗口切换
- **桌面端**: 三栏布局（联系人列表 + 聊天列表 + 聊天窗口）或双栏布局（聊天列表 + 聊天窗口）
- **绿色主题**: 微信绿色 (#07c160) 作为主色调
- **聊天消息气泡**:
  - 对方消息：白色气泡，左对齐
  - 自己消息：绿色气泡，右对齐
- **底部输入框**: 固定底部，包含输入框、表情、图片、发送按钮
- **顶部导航**: 显示当前对话信息，返回按钮
- **侧边栏**: 桌面端显示联系人列表

### 响应式设计策略

- **桌面端 (≥1024px)**: 三栏布局
  - 左栏（固定宽度）：联系人/在线设备列表
  - 中栏（固定宽度）：最近对话列表
  - 右栏（自适应）：聊天窗口（选中对话时显示）
- **平板端 (768px-1023px)**: 双栏布局
  - 左栏：联系人列表 + 聊天列表（可切换）
  - 右栏：聊天窗口
- **移动端 (<768px)**: 单栏布局
  - 聊天列表页 → 点击 → 聊天详情页（全屏切换）
  - 使用路由和浏览器前进/后退支持导航

## Technical Decisions

| Decision                     | Rationale                            |
| ---------------------------- | ------------------------------------ |
| 使用Tailwind响应式断点       | Tailwind内置响应式支持，无需额外配置 |
| 移动端采用全屏切换           | 符合移动应用UX，避免小屏幕下的拥挤   |
| 桌面端采用三栏布局           | 用户明确要求，类似微信PC版布局       |
| 保留渐变色主题               | 用户要求保持当前indigo/purple风格    |
| 支持暗色模式                 | 用户明确要求需要暗色模式支持         |
| 使用Svelte 5的$state和$props | 已在项目中使用，保持一致性           |
| 使用CSS变量实现主题切换      | 便于运行时切换亮色/暗色模式          |

## Issues Encountered

| Issue | Resolution |
| ----- | ---------- |
|       |            |

## Resources

- 项目依赖已包含Tailwind CSS v4
- 现有组件可作为参考
- Svelte 5文档: https://svelte.dev/docs
- Tailwind响应式设计: https://tailwindcss.com/docs/responsive-design

## 详细设计方案

### 组件结构规划

```
src/
├── routes/
│   ├── +page.svelte           # 主页面（桌面端三栏/移动端列表）
│   ├── +layout.svelte         # 全局布局（主题切换器、主题Provider）
│   └── chat/[uuid].svelte     # 聊天详情页（仅移动端使用）
├── components/
│   ├── theme/
│   │   ├── ThemeToggle.svelte # 主题切换按钮（亮色/暗色）
│   │   └── ThemeProvider.svelte # 主题Provider（CSS变量）
│   ├── layout/
│   │   ├── MainLayout.svelte  # 主布局容器（桌面端三栏）
│   │   ├── ContactList.svelte # 联系人列表（左栏）
│   │   ├── ConversationList.svelte # 聊天列表（中栏）
│   │   └── ChatWindow.svelte  # 聊天窗口（右栏）
│   └── chat/
│       ├── MessageBubble.svelte # 消息气泡组件
│       ├── ChatInput.svelte   # 聊天输入框
│       └── ChatHeader.svelte  # 聊天顶部导航
```

### 主题变量设计 (CSS Variables)

在 `src/app.css` 中定义：

```css
:root {
  /* 亮色模式 */
  --bg-primary: #ffffff;
  --bg-secondary: #f5f5f5;
  --bg-tertiary: #e5e5e5;
  --text-primary: #1a1a1a;
  --text-secondary: #666666;
  --border-color: #e0e0e0;
  --accent-from: #6366f1; /* indigo-500 */
  --accent-to: #9333ea; /* purple-600 */
  --bubble-self: linear-gradient(
    to right,
    var(--accent-from),
    var(--accent-to)
  );
  --bubble-other: #ffffff;
  --shadow-sm: 0 1px 2px 0 rgb(0 0 0 / 0.05);
  --shadow-md: 0 4px 6px -1px rgb(0 0 0 / 0.1);
}

.dark {
  /* 暗色模式 */
  --bg-primary: #1a1a1a;
  --bg-secondary: #2d2d2d;
  --bg-tertiary: #3d3d3d;
  --text-primary: #f5f5f5;
  --text-secondary: #a0a0a0;
  --border-color: #3d3d3d;
  --bubble-other: #2d2d2d;
}
```

### 响应式断点策略

使用Tailwind默认断点：

- `sm: 640px` - 小平板
- `md: 768px` - 平板
- `lg: 1024px` - 桌面（三栏布局）
- `xl: 1280px` - 大桌面

### 页面布局策略

#### 桌面端 (≥1024px) - 三栏布局

```
+----------------+----------------+-----------------------+
|  联系人列表    |   聊天列表     |      聊天窗口         |
|  (固定280px)  |   (固定320px)  |      (自适应)         |
|                |                |                       |
| - 在线设备     | - 最近对话     | - 消息列表            |
| - 离线设备     | - 未读计数     | - 消息气泡            |
|                | - 最后消息     | - 输入框              |
+----------------+----------------+-----------------------+
```

#### 平板端 (768px-1023px) - 双栏布局

```
+----------------+-----------------------+
| 联系人/聊天列表 |      聊天窗口         |
|   (可切换)     |      (自适应)         |
|                |                       |
| Tab1: 联系人   | - 消息列表            |
| Tab2: 聊天     | - 消息气泡            |
|                | - 输入框              |
+----------------+-----------------------+
```

#### 移动端 (<768px) - 单栏布局

```
+-------------------+
|    聊天列表页      |
|                   |
| - 最近对话        |
| - 未读计数        |
| - 最后消息        |
|                   |
| [点击进入聊天]     |
+-------------------+
        ↓ 路由切换
+-------------------+
|    聊天详情页      |
|                   |
| [← 返回] 对话标题 |
| ----------------  |
|                   |
|  消息列表         |
|  (滚动区域)       |
|                   |
| ----------------  |
| [输入框] [发送]   |
+-------------------+
```

### 组件职责说明

#### ThemeToggle.svelte

- 切换亮色/暗色模式
- 将主题保存到 localStorage
- 监听系统主题偏好（可选）

#### ThemeProvider.svelte

- 提供主题上下文
- 设置CSS变量
- 响应主题切换事件

#### MainLayout.svelte

- 响应式布局容器
- 根据屏幕尺寸显示不同组件
- 管理选中对话状态

#### ContactList.svelte

- 显示所有设备（在线/离线）
- 设备头像（渐变色）
- 在线状态指示器
- 点击开始新对话

#### ConversationList.svelte

- 显示最近对话
- 最后消息预览
- 未读消息计数
- 时间戳
- 点击打开聊天

#### ChatWindow.svelte

- 显示选中对话的消息列表
- 消息气泡组件
- 聊天输入框
- 顶部导航（桌面端显示）

#### MessageBubble.svelte

- 消息气泡渲染
- 自己消息（右对齐，渐变色）
- 对方消息（左对齐，白色）
- 时间戳显示
- 文件消息支持

#### ChatInput.svelte

- 文本输入框
- 发送按钮
- 支持回车发送
- 文件上传按钮（待实现）

#### ChatHeader.svelte

- 显示当前对话信息
- 返回按钮（移动端）
- 对话者昵称
- 在线状态

### 实现优先级

1. **Phase 3.1**: 基础结构
   - 创建 app.css 主题变量
   - 创建 ThemeProvider 组件
   - 创建 ThemeToggle 组件
   - 更新 +layout.svelte

2. **Phase 3.2**: 布局组件
   - 创建 MainLayout 组件
   - 创建 ContactList 组件
   - 创建 ConversationList 组件
   - 重构 +page.svelte 使用新布局

3. **Phase 3.3**: 聊天组件
   - 创建 ChatWindow 组件
   - 创建 MessageBubble 组件
   - 创建 ChatInput 组件
   - 创建 ChatHeader 组件
   - 重构 chat/[uuid].svelte

4. **Phase 3.4**: 响应式优化
   - 添加移动端/桌面端适配
   - 测试不同屏幕尺寸
   - 调整样式细节

## Visual/Browser Findings

- 查看现有+page.svelte: 双栏布局，设备列表和聊天记录并排显示
- 查看现有chat/[uuid].svelte: 单页面聊天窗口，包含消息列表和输入框
- 现有设计使用渐变色头像和现代卡片风格

## 已创建文件清单

### 主题组件

- `src/lib/components/theme/ThemeProvider.svelte` - 主题提供者组件
- `src/lib/components/theme/ThemeToggle.svelte` - 主题切换按钮
- `src/lib/components/theme/index.ts` - 主题组件导出

### 布局组件

- `src/lib/components/layout/ContactList.svelte` - 联系人列表组件
- `src/lib/components/layout/ConversationList.svelte` - 聊天列表组件
- `src/lib/components/layout/MainLayout.svelte` - 主布局组件
- `src/lib/components/layout/index.ts` - 布局组件导出

### 聊天组件

- `src/lib/components/chat/ChatWindow.svelte` - 聊天窗口组件
- `src/lib/components/chat/MessageBubble.svelte` - 消息气泡组件
- `src/lib/components/chat/ChatHeader.svelte` - 聊天头部组件
- `src/lib/components/chat/ChatInput.svelte` - 聊天输入框组件
- `src/lib/components/chat/index.ts` - 聊天组件导出

### 根导出

- `src/lib/components/index.ts` - 组件根导出
- `src/lib/index.ts` - lib 根导出

### 更新的文件

- `src/app.css` - 添加了主题变量（亮色/暗色模式）
- `src/routes/+layout.svelte` - 使用 ThemeProvider 包裹
- `src/routes/+page.svelte` - 使用 MainLayout
- `src/routes/chat/[uuid].svelte` - 使用新聊天组件
- `src/lib/stores/chat.ts` - 移除重复的 selectedDevice
- `svelte.config.ts` - 添加 $components 别名

---

_Update this file after every 2 view/browser/search operations_
_This prevents visual information from being lost_
