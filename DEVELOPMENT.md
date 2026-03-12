# NekoCLAW 开发文档

## 目录
1. [架构概览](#1-架构概览)
2. [HTTP API 端点](#2-http-api-端点)
3. [WebSocket 协议](#3-websocket-协议)
4. [CLI/TUI 命令](#4-clitui-命令)
5. [配置文件结构](#5-配置文件结构)
6. [工具系统](#6-工具系统)
7. [WebUI 设置页面](#7-webui-设置页面)

---

## 1. 架构概览

```
┌─────────────────────────────────────────────────────────────┐
│                      NekoCLAW Gateway                        │
│                   (Axum Web Server)                         │
│                   Port: 18765 (默认)                       │
├─────────────────────────────────────────────────────────────┤
│  HTTP Endpoints          │  WebSocket /ws                 │
│  ├─ /health             │  ├─ 认证                         │
│  ├─ /api/status        │  ├─ 聊天                         │
│  ├─ /api/auth          │  ├─ 工具调用                      │
│  ├─ /app.js            │  ├─ 会话管理                     │
│  ├─ /style.css         │  └─ Ping/Pong                   │
│  └─ / (fallback)       │                                 │
└─────────────────────────────────────────────────────────────┘
```

---

## 2. HTTP API 端点

### 2.1 GET /health

健康检查端点。

**请求**: 无

**响应**:
```json
{
  "status": "ok"
}
```

---

### 2.2 GET /api/status

获取网关状态。

**请求**: 无

**响应**:
```json
{
  "status": "running",
  "version": "0.1.0",
  "gateway_url": "http://127.0.0.1:18765",
  "ws_url": "ws://127.0.0.1:18765/ws",
  "clients": 1,
  "sessions": 1
}
```

| 字段 | 类型 | 说明 |
|------|------|------|
| status | String | 运行状态 |
| version | String | 版本号 |
| gateway_url | String | HTTP 访问地址 |
| ws_url | String | WebSocket 访问地址 |
| clients | Number | 当前连接客户端数 |
| sessions | Number | 会话数量 |

---

### 2.3 POST /api/auth

设备认证接口。

**请求**:
```json
{
  "code": "123456",
  "device_name": "My Device",
  "device_type": "web"
}
```

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| code | String | 是 | 认证码（4位以上或 "demo"） |
| device_name | String | 是 | 设备名称 |
| device_type | String | 是 | 设备类型：`web`, `cli`, `mobile` |

**响应**:
```json
{
  "success": true,
  "token": "demo_token_79e3a2b8",
  "expires_at": "2026-03-12T18:02:31.259559+00:00",
  "error": null
}
```

| 字段 | 类型 | 说明 |
|------|------|------|
| success | Boolean | 是否成功 |
| token | String? | JWT Token（成功时） |
| expires_at | String? | 过期时间 |
| error | String? | 错误信息（失败时） |

---

### 2.4 GET /ws

WebSocket 升级端点。

**连接 URL**: `ws://127.0.0.1:18765/ws`

**认证方式**: 连接后发送认证消息（见下文）

---

### 2.5 静态资源

| 端点 | 说明 |
|------|------|
| GET / | 返回 index.html |
| GET /app.js | 前端 JavaScript |
| GET /style.css | 前端样式 |

---

## 3. WebSocket 协议

所有消息为 JSON 格式，使用 `type` 字段区分消息类型。

### 3.1 客户端消息 (ClientMessage)

#### 3.1.1 认证 (auth)

```json
{
  "type": "auth",
  "code": "demo_token_xxx",
  "device_name": "Web Browser",
  "device_type": "web"
}
```

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| type | String | 是 | `auth` |
| code | String | 是 | 认证码或 token |
| device_name | String | 是 | 设备名称 |
| device_type | String | 是 | 设备类型 |

---

#### 3.1.2 聊天 (chat)

```json
{
  "type": "chat",
  "session_id": "main",
  "content": "Hello, AI!"
}
```

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| type | String | 是 | `chat` |
| session_id | String? | 否 | 会话 ID，默认 `main` |
| content | String | 是 | 消息内容 |

---

#### 3.1.3 工具调用 (tool_call)

```json
{
  "type": "tool_call",
  "session_id": "main",
  "tool_name": "read",
  "arguments": {
    "path": "/path/to/file"
  }
}
```

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| type | String | 是 | `tool_call` |
| session_id | String? | 否 | 会话 ID |
| tool_name | String | 是 | 工具名称 |
| arguments | Object | 是 | 工具参数 |

---

#### 3.1.4 创建会话 (session_create)

```json
{
  "type": "session_create",
  "name": "my-session",
  "model": "gpt-4o"
}
```

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| type | String | 是 | `session_create` |
| name | String? | 否 | 会话名称 |
| model | String? | 否 | 模型名称 |

---

#### 3.1.5 切换会话 (session_switch)

```json
{
  "type": "session_switch",
  "name": "my-session"
}
```

---

#### 3.1.6 列出会话 (session_list)

```json
{
  "type": "session_list"
}
```

---

#### 3.1.7 删除会话 (session_delete)

```json
{
  "type": "session_delete",
  "name": "my-session"
}
```

---

#### 3.1.8 Ping

```json
{
  "type": "ping"
}
```

---

### 3.2 服务端消息 (ServerMessage)

#### 3.2.1 认证结果 (auth_result)

```json
{
  "type": "auth_result",
  "success": true,
  "token": "demo_token_xxx",
  "expires_at": "2026-03-12T18:02:31Z",
  "error": null
}
```

---

#### 3.2.2 聊天响应 (chat_response)

```json
{
  "type": "chat_response",
  "session_id": "main",
  "content": "Hello! How can I help you?",
  "done": true
}
```

| 字段 | 类型 | 说明 |
|------|------|------|
| type | String | `chat_response` |
| session_id | String | 会话 ID |
| content | String | 响应内容 |
| done | Boolean | 是否完成 |

---

#### 3.2.3 工具结果 (tool_result)

```json
{
  "type": "tool_result",
  "session_id": "main",
  "tool_name": "read",
  "result": { "output": "file content..." },
  "error": null
}
```

---

#### 3.2.4 会话创建结果 (session_created)

```json
{
  "type": "session_created",
  "id": "uuid",
  "name": "my-session"
}
```

---

#### 3.2.5 会话列表 (session_list)

```json
{
  "type": "session_list",
  "sessions": [
    {
      "id": "uuid",
      "name": "main",
      "model": "gpt-4o",
      "message_count": 10,
      "token_count": 500,
      "created_at": "2026-03-12T18:00:00Z",
      "updated_at": "2026-03-12T18:05:00Z"
    }
  ]
}
```

---

#### 3.2.6 错误 (error)

```json
{
  "type": "error",
  "code": "PARSE_ERROR",
  "message": "Invalid JSON"
}
```

---

#### 3.2.7 未授权 (unauthorized)

```json
{
  "type": "unauthorized",
  "message": "Please authenticate first"
}
```

---

#### 3.2.8 Pong

```json
{
  "type": "pong"
}
```

---

## 4. CLI/TUI 命令

### 4.1 认证命令

| 命令 | 说明 | 示例 |
|------|------|------|
| `/auth approve [id]` | 批准待授权请求 | `/auth approve` |
| `/auth reject [id]` | 拒绝待授权请求 | `/auth reject 1` |
| `/auth code` | 生成认证码 | `/auth code` |
| `/auth code -l -d 24` | 生成长期认证码 | `/auth code -l -d 24` |
| `/auth list` | 列出已授权设备 | `/auth list` |
| `/auth revoke <device_id>` | 撤销设备授权 | `/auth revoke abc123` |
| `/unlock` | 解锁网关 | `/unlock` |

### 4.2 会话命令

| 命令 | 说明 | 示例 |
|------|------|------|
| `/session new [name]` | 创建新会话 | `/session new work` |
| `/session switch <name>` | 切换会话 | `/session switch main` |
| `/session list` | 列出所有会话 | `/session list` |
| `/session delete <name>` | 删除会话 | `/session delete old` |

### 4.3 模型命令

| 命令 | 说明 | 示例 |
|------|------|------|
| `/model <name>` | 切换模型 | `/model gpt-4o` |
| `/model` | 列出模型 | `/model` |

### 4.4 供应商命令

| 命令 | 说明 | 示例 |
|------|------|------|
| `/provider` | 进入供应商选择 | `/provider` |
| `/provider list` | 列出供应商 | `/provider list` |
| `/provider use <name>` | 切换供应商 | `/provider use deepseek` |
| `/provider models` | 获取模型列表 | `/provider models` |

### 4.5 工具命令

| 命令 | 说明 | 示例 |
|------|------|------|
| `/read <path>` | 读取文件 | `/read /path/to/file` |
| `/write <path> <content>` | 写入文件 | `/write /path/to/file hello` |
| `/edit <path>` | 编辑文件 | `/edit /path/to/file` |
| `/ls [path]` | 列出目录 | `/ls /path/to/dir` |
| `/glob <pattern>` | 文件匹配 | `/glob **/*.rs` |
| `/grep <pattern> [path]` | 文本搜索 | `/grep TODO src` |
| `/exec <command>` | 执行命令 | `/exec ls -la` |
| `/websearch <query>` | 网页搜索 | `/websearch rust programming` |
| `/webfetch <url>` | 获取网页 | `/webfetch https://example.com` |

### 4.6 系统命令

| 命令 | 说明 | 示例 |
|------|------|------|
| `/status` | 显示状态 | `/status` |
| `/logs [level]` | 查看日志 | `/logs warn` |
| `/settings` | 打开设置 | `/settings` |
| `/help` | 显示帮助 | `/help` |
| `/quit` | 退出程序 | `/quit` |

---

## 5. 配置文件结构

配置文件位于: `~/.nekoclaw/config.toml`

### 5.1 完整配置示例

```toml
[agent]
model = "openai/gpt-4o"
workspace = "/home/user/.nekoclaw/workspace"
system_prompt_file = null

[gateway]
host = "127.0.0.1"
port = 18765

[llm]
default_provider = "openai"

[[llm.providers]]
name = "openai"
api_key_env = "OPENAI_API_KEY"
base_url = "https://api.openai.com/v1"
default_model = "gpt-4o"

[[llm.providers]]
name = "anthropic"
api_key_env = "ANTHROPIC_API_KEY"
base_url = "https://api.anthropic.com/v1"
default_model = "claude-3-5-sonnet-20241022"

[[llm.providers]]
name = "deepseek"
api_key_env = "DEEPSEEK_API_KEY"
base_url = "https://api.deepseek.com/v1"
default_model = "deepseek-chat"

[[llm.providers]]
name = "gemini"
api_key_env = "GEMINI_API_KEY"
base_url = "https://generativelanguage.googleapis.com/v1beta"
default_model = "gemini-1.5-flash"

[[llm.providers]]
name = "openrouter"
api_key_env = "OPENROUTER_API_KEY"
base_url = "https://openrouter.ai/api/v1"
default_model = "openai/gpt-4o"

[[llm.providers]]
name = "iflow"
api_key_env = "IFLOW_API_KEY"
base_url = "https://api.iflow.cn/v1"
default_model = "gpt-4o"

[tools]
enabled = ["read", "write", "edit", "exec", "glob", "grep", "ls", "web_fetch"]
sandbox = false
allow_commands = []
deny_paths = []

[security]
audit_log = true
jwt_expiration_hours = 168

[ui]
mode = "auto"
auto_open_browser = true
```

### 5.2 配置项说明

#### 5.2.1 [agent]

| 配置项 | 类型 | 默认值 | 说明 |
|--------|------|--------|------|
| model | String | `openai/gpt-4o` | 默认模型 |
| workspace | PathBuf | `~/.nekoclaw/workspace` | 工作目录 |
| system_prompt_file | Option<PathBuf> | `null` | 系统提示文件路径 |

#### 5.2.2 [gateway]

| 配置项 | 类型 | 默认值 | 说明 |
|--------|------|--------|------|
| host | String | `127.0.0.1` | 监听地址 |
| port | u16 | `18765` | 监听端口 |

#### 5.2.3 [llm]

| 配置项 | 类型 | 默认值 | 说明 |
|--------|------|--------|------|
| default_provider | String | `openai` | 默认供应商 |

#### 5.2.4 [[llm.providers]]

| 配置项 | 类型 | 说明 |
|--------|------|------|
| name | String | 供应商名称 |
| api_key | Option<String> | API Key（直接配置） |
| api_key_env | Option<String> | API Key 环境变量名 |
| base_url | Option<String> | API 基础 URL |
| default_model | Option<String> | 默认模型 |

**支持的供应商**:
- `openai` - OpenAI
- `anthropic` - Anthropic (Claude)
- `deepseek` - DeepSeek
- `gemini` - Google Gemini
- `openrouter` - OpenRouter
- `iflow` - iFlow

#### 5.2.5 [tools]

| 配置项 | 类型 | 默认值 | 说明 |
|--------|------|--------|------|
| enabled | Vec<String> | 见下方 | 启用的工具列表 |
| sandbox | bool | `false` | 沙箱模式 |
| allow_commands | Vec<String> | `[]` | 允许的命令 |
| deny_paths | Vec<String> | `[]` | 禁止访问的路径 |

**默认启用的工具**:
- `read` - 读取文件
- `write` - 写入文件
- `edit` - 编辑文件
- `ls` - 列出目录
- `glob` - 文件匹配
- `grep` - 文本搜索
- `exec` - 执行命令
- `web_fetch` - 获取网页

#### 5.2.6 [security]

| 配置项 | 类型 | 默认值 | 说明 |
|--------|------|--------|------|
| audit_log | bool | `true` | 启用审计日志 |
| jwt_expiration_hours | i64 | `168` | JWT 过期时间（小时） |

#### 5.2.7 [ui]

| 配置项 | 类型 | 默认值 | 说明 |
|--------|------|--------|------|
| mode | String | `auto` | UI 模式：`tui`, `web`, `auto` |
| auto_open_browser | bool | `true` | 自动打开浏览器 |

---

## 6. 工具系统

### 6.1 可用工具

| 工具名称 | 功能 | 参数 |
|----------|------|------|
| read | 读取文件 | `path: String` |
| write | 写入文件 | `path: String, content: String` |
| edit | 编辑文件 | `path: String, ...` |
| ls | 列出目录 | `path: Option<String>` |
| glob | 文件匹配 | `pattern: String` |
| grep | 文本搜索 | `pattern: String, path: Option<String>` |
| exec | 执行命令 | `command: String` |
| web_fetch | 获取网页 | `url: String` |
| web_search | 网页搜索 | `query: String` |

### 6.2 工具返回格式

```json
{
  "tool": "read",
  "success": true,
  "output": "file content here...",
  "error": null
}
```

---

## 7. WebUI 设置页面

### 7.1 功能概述

WebUI 设置页面提供了完整的配置管理功能，包括：

- **通用设置**: 默认模型、自动保存、上下文长度
- **模型提供商**: 支持预设和自定义 LLM 提供商
- **外观设置**: 主题切换（深色/浅色/跟随系统）、字体大小
- **关于页面**: 系统状态、版本信息

### 7.2 支持的模型提供商

#### 预设提供商
| 提供商 | ID | 支持模型 |
|--------|-----|----------|
| OpenAI | `openai` | gpt-4o, gpt-4-turbo, gpt-3.5-turbo |
| Anthropic | `anthropic` | claude-3-5-sonnet, claude-3-opus, claude-3-haiku |
| DeepSeek | `deepseek` | deepseek-chat, deepseek-coder |
| Google Gemini | `gemini` | gemini-1.5-pro, gemini-1.5-flash |
| OpenRouter | `openrouter` | openai/gpt-4o, anthropic/claude-3.5-sonnet, 等 |

#### 自定义提供商
支持添加任何兼容 OpenAI API 格式的自定义提供商：

**必需字段**:
- 提供商名称 (display name)
- 提供商 ID (唯一标识，小写字母、数字、连字符)
- API Base URL (如: `https://api.example.com/v1`)
- API Key
- 默认模型

**可选字段**:
- 模型列表 (每行一个模型名称)

### 7.3 设置 API 端点

#### GET /api/settings
获取当前设置

**响应**:
```json
{
  "theme": "dark",
  "font_size": 16,
  "auto_save": true,
  "context_length": 10,
  "default_model": "gpt-4o",
  "language": "zh-CN"
}
```

#### POST /api/settings
更新设置

**请求**:
```json
{
  "theme": "light",
  "font_size": 18
}
```

#### GET /api/providers
获取提供商列表

**响应**:
```json
{
  "providers": [
    {
      "name": "OpenAI",
      "id": "openai",
      "icon": "O",
      "models": ["gpt-4o", "gpt-4-turbo"],
      "default_model": "gpt-4o",
      "active": true,
      "configured": true
    }
  ]
}
```

#### POST /api/providers
添加提供商

**请求 - 预设提供商**:
```json
{
  "id": "openai",
  "api_key": "sk-...",
  "default_model": "gpt-4o",
  "provider_type": "preset"
}
```

**请求 - 自定义提供商**:
```json
{
  "id": "my-custom-ai",
  "api_key": "sk-...",
  "default_model": "custom-model",
  "base_url": "https://api.example.com/v1",
  "display_name": "My Custom AI",
  "provider_type": "custom",
  "models": ["model-1", "model-2"]
}
```

#### DELETE /api/providers/:name
删除提供商

#### GET /api/models
获取所有可用模型列表

**响应**:
```json
{
  "models": [
    {
      "id": "gpt-4o",
      "name": "GPT-4o",
      "provider": "openai",
      "description": "Most capable multimodal model",
      "max_tokens": 128000,
      "supports_vision": true,
      "supports_tools": true
    }
  ]
}
```

### 7.4 主题系统

支持三种主题模式：

| 主题 | 说明 |
|------|------|
| `dark` | 深色主题（默认） |
| `light` | 浅色主题 |
| `auto` | 跟随系统设置 |

主题通过 CSS 变量实现，切换时实时生效。

---

## 8. 环境变量

| 变量名 | 说明 |
|--------|------|
| OPENAI_API_KEY | OpenAI API Key |
| ANTHROPIC_API_KEY | Anthropic API Key |
| DEEPSEEK_API_KEY | DeepSeek API Key |
| GEMINI_API_KEY | Google Gemini API Key |
| OPENROUTER_API_KEY | OpenRouter API Key |
| IFLOW_API_KEY | iFlow API Key |

---

## 9. 错误码

| 错误码 | 说明 |
|--------|------|
| PARSE_ERROR | JSON 解析错误 |
| UNAUTHORIZED | 未认证 |
| SESSION_NOT_FOUND | 会话不存在 |
| FORBIDDEN | 禁止操作 |
| LLM_ERROR | LLM 调用错误 |
| TOOL_NOT_FOUND | 工具不存在 |
| INTERNAL_ERROR | 内部错误 |
