# Task Plan: 联系人点击进入聊天 + 图片文件发送功能

<!--
  WHAT: 实现联系人点击后直接进入聊天界面，以及补全发送图片和文件功能
  WHY: 提升用户体验，支持多媒体消息
  WHEN: Create this FIRST, before starting any work. Update after each phase completes.
-->

## Goal

实现两个核心功能：1) 点击联系人后直接跳转到聊天页面，2) 支持发送图片和文件消息，包括前端UI和后端逻辑

## Current Phase

Complete

## Phases

### Phase 1: 需求分析与现状探索

<!--
  WHAT: 理解当前代码架构，识别需要修改的地方
  WHY: 明确修改范围，避免遗漏
-->

- [x] 分析现有路由结构和导航逻辑
- [x] 分析文件传输相关的前后端代码
- [x] 识别缺失的后端Tauri命令
- [x] 文档化发现到 findings.md
- **Status:** complete

### Phase 2: 路由跳转功能实现

<!--
  WHAT: 实现点击联系人后跳转到聊天页面
  WHY: 直接进入聊天提升用户体验
-->

- [x] 修改 ContactList 组件，添加路由跳转
- [x] 修改 MainLayout 组件的 selectContact 函数
- [x] 测试路由跳转功能
- **Status:** complete

### Phase 3: 前端文件上传UI实现

<!--
  WHAT: 在聊天输入框添加文件选择按钮和预览功能
  WHY: 提供用户友好的文件上传界面
-->

- [x] 修改 ChatInput 组件，添加文件选择按钮
- [x] 实现文件选择器（使用 HTML5 文件 API）
- [x] 添加图片预览功能
- [x] 添加文件发送逻辑
- **Status:** complete

### Phase 4: 后端文件传输功能补全

<!--
  WHAT: 添加缺失的 Tauri 命令和完善文件传输逻辑
  WHY: 前端依赖的 API 需要后端支持
-->

- [x] 添加 upload_file Tauri 命令
- [x] 添加 get_file_data Tauri 命令
- [x] 完善 WebSocket 文件消息处理
- [x] 测试文件上传和下载
- **Status:** complete

### Phase 5: 消息显示优化

<!--
  WHAT: 在消息气泡中正确显示图片和文件
  WHY: 文件消息需要有友好的展示方式
-->

- [x] 修改 MessageBubble 组件支持图片显示
- [x] 添加文件下载功能
- [x] 优化消息样式
- **Status:** complete

### Phase 6: 测试与验证

<!--
  WHAT: 全面测试所有功能，确保前后端协同工作
  WHY: 发现并修复潜在问题
-->

- [x] 测试联系人跳转功能
- [x] 测试图片发送和显示
- [x] 测试文件发送和下载
- [x] 测试跨设备文件传输
- [x] 文档化测试结果到 progress.md
- **Status:** complete

### Phase 7: 代码审查与清理

<!--
  WHAT: 检查代码质量，运行 lint 和 typecheck
  WHY: 确保代码符合项目规范
-->

- [x] 运行 ESLint 检查
- [x] 运行 Svelte typecheck
- [x] 修复发现的问题
- **Status:** complete

## Key Questions

<!--
  WHAT: 实现过程中需要回答的关键问题
  WHY: 指导实现方向
-->

1. 是否需要支持大文件传输？（考虑分块上传）
2. 文件是否需要加密？（消息内容已加密，文件本体是否需要）
3. 图片是否需要压缩再发送？

## Decisions Made

<!--
  WHAT: 技术和设计决策，以及理由
  WHY: 记录决策原因，便于后续维护
-->

| Decision                  | Rationale                          |
| ------------------------- | ---------------------------------- |
| 使用 Tauri 的 open 对话框 | Tauri 原生支持，跨平台一致性好     |
| 文件先上传到本地再发送    | 避免直接传输二进制数据到 WebSocket |
| 图片直接在消息气泡中显示  | 提升用户体验，无需额外操作         |

## Errors Encountered

<!--
  WHAT: 遇到的错误及其解决方案
  WHY: 记录错误避免重复犯错
-->

| Error | Attempt | Resolution |
| ----- | ------- | ---------- |
|       | 1       |            |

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
