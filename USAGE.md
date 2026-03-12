# NekoCLAW 使用说明

NekoCLAW 是一个本地优先的 AI Agent 平台，支持多种 LLM 供应商（OpenAI、Anthropic、DeepSeek、Gemini、OpenRouter、iFlow 等）。

---

## 目录

1. [安装与首次运行](#1-安装与首次运行)
2. [配置 API 密钥](#2-配置-api-密钥)
3. [启动服务](#3-启动服务)
4. [TUI 界面操作](#4-tui-界面操作)
5. [与 AI 对话](#5-与-ai-对话)
6. [切换供应商和模型](#6-切换供应商和模型)
7. [后台运行](#7-后台运行)
8. [常用命令](#8-常用命令)

---

## 1. 安装与首次运行

### 1.1 检查安装

```bash
nekoclaw version
```

### 1.2 初始化配置

第一次运行时，初始化配置文件：

```bash
nekoclaw config init
```

这会在 `~/.nekoclaw/config.toml` 创建默认配置。

### 1.3 检查环境

```bash
nekoclaw doctor
```

这会显示：
- 配置目录位置
- 网关设置
- LLM 供应商配置状态
- 工具配置
- 目录权限

---

## 2. 配置 API 密钥

### 2.1 方式一：环境变量（推荐）

根据你想使用的供应商，设置对应的环境变量：

```bash
# OpenAI
export OPENAI_API_KEY="sk-xxxxxxxxxxxxxxxxxxxxxxxx"

# Anthropic (Claude)
export ANTHROPIC_API_KEY="sk-ant-xxxxxxxxxxxxxxxx"

# DeepSeek
export DEEPSEEK_API_KEY="sk-xxxxxxxxxxxxxxxx"

# Gemini (Google)
export GEMINI_API_KEY="xxxxxxxxxxxxxxxx"

# OpenRouter
export OPENROUTER_API_KEY="sk-or-xxxxxxxxxxxxxxxx"

# iFlow
export IFLOW_API_KEY="xxxxxxxxxxxxxxxx"
```

将上述命令添加到你的 `~/.bashrc` 或 `~/.zshrc` 中，使其永久生效。

### 2.2 方式二：配置文件

直接编辑配置文件：

```bash
nekoclaw config edit
```

或者手动修改 `~/.nekoclaw/config.toml`：

```toml
[llm]
default_provider = "openai"

[[llm.providers]]
name = "openai"
api_key_env = "OPENAI_API_KEY"
base_url = "https://api.openai.com/v1"
default_model = "gpt-4o"
```

### 2.3 验证配置

```bash
nekoclaw config show
```

---

## 3. 启动服务

### 3.1 带 TUI 界面启动（推荐）

```bash
nekoclaw start
```

这会启动网关服务并打开 TUI 界面。

### 3.2 指定端口

```bash
nekoclaw start -p 8080
```

### 3.3 后台运行

```bash
# 后台启动
nekoclaw start --daemon

# 查看状态
nekoclaw status

# 停止后台服务
nekoclaw stop
```

---

## 4. TUI 界面操作

启动 TUI 后，你会看到以下界面：

```
┌─────────────────────────────────────────────────────────┐
│ NekoCLAW v0.1.0 │ 🔒 Locked │ ws://127.0.0.1:18765     │
├─────────────────────────────────────────────────────────┤
│ Sessions                                                │
│ ● main       │ gpt-4o      │    0 msgs │     0 tokens  │
├─────────────────────────────────────────────────────────┤
│ Logs                    │ Auth & Info                   │
│ [Info] NekoCLAW Gateway │ No pending requests           │
│ [Warn] Gateway is lock- │                               │
├─────────────────────────────────────────────────────────┤
│ Command (press 'i' to edit, Esc to cancel)              │
└─────────────────────────────────────────────────────────┘
```

### 4.1 基本快捷键

| 按键 | 功能 |
|------|------|
| `i` | 进入输入模式 |
| `q` | 退出 TUI |
| `h` | 显示帮助 |
| `Enter` | 执行命令 |
| `Esc` | 返回正常模式 |
| `Ctrl+C` | 取消输入（输入模式下）|

### 4.2 输入命令

按 `i` 进入输入模式，输入命令后按 `Enter` 执行。

---

## 5. 与 AI 对话

### 5.1 解锁网关

首次启动时网关是锁定的，需要解锁：

```
/unlock
```

或者生成认证码：

```
/auth code
```

### 5.2 使用 Web 界面

NekoCLAW 启动后会自动提供 Web 界面：

1. 打开浏览器访问 `http://127.0.0.1:18765`
2. 输入认证码（如果有）
3. 开始与 AI 对话

### 5.3 使用 API

NekoCLAW 提供 WebSocket API：

```javascript
const ws = new WebSocket('ws://127.0.0.1:18765');

ws.onopen = () => {
  // 认证
  ws.send(JSON.stringify({
    type: 'auth',
    code: '你的认证码'
  }));
};

ws.onmessage = (event) => {
  const data = JSON.parse(event.data);
  console.log('收到消息:', data);
};

// 发送消息
ws.send(JSON.stringify({
  type: 'chat',
  session_id: 'main',
  content: '你好，AI！'
}));
```

---

## 6. 切换供应商和模型

### 6.1 查看可用供应商

**CLI 方式：**
```bash
nekoclaw provider list
```

**TUI 方式：**
```
/provider list
```

### 6.2 切换供应商

**CLI 方式：**
```bash
nekoclaw provider use deepseek
```

**TUI 方式：**
```
/provider use deepseek
```

或者在 TUI 中直接输入 `/provider` 进入选择界面，用方向键选择后按 Enter。

### 6.3 查看可用模型

**CLI 方式：**
```bash
nekoclaw provider models
```

**TUI 方式：**
```
/provider models
```

### 6.4 切换模型

**CLI 方式：**
```bash
nekoclaw config set model claude-3-5-sonnet-20241022
```

**TUI 方式：**
```
/model claude-3-5-sonnet-20241022
```

### 6.5 支持的供应商

| 供应商 | 环境变量 | 默认模型 |
|--------|----------|----------|
| OpenAI | `OPENAI_API_KEY` | gpt-4o |
| Anthropic | `ANTHROPIC_API_KEY` | claude-3-5-sonnet-20241022 |
| DeepSeek | `DEEPSEEK_API_KEY` | deepseek-chat |
| Gemini | `GEMINI_API_KEY` | gemini-1.5-flash |
| OpenRouter | `OPENROUTER_API_KEY` | openai/gpt-4o |
| iFlow | `IFLOW_API_KEY` | gpt-4o |

---

## 7. 后台运行

### 7.1 启动后台服务

```bash
nekoclaw start --daemon
```

### 7.2 查看状态

```bash
nekoclaw status
```

### 7.3 停止后台服务

```bash
nekoclaw stop
```

---

## 8. 常用命令

### 8.1 认证管理

```bash
# 生成一次性认证码
nekoclaw auth code

# 生成长期认证码（24小时）
ekoclaw auth code -l -d 24

# 列出已授权设备
nekoclaw auth list

# 撤销设备授权
nekoclaw auth revoke <device_id>
```

### 8.2 会话管理

```bash
# 列出所有会话
nekoclaw session list

# 创建新会话
nekoclaw session new my-session

# 删除会话
nekoclaw session delete my-session

# 清空会话
nekoclaw session clear
```

### 8.3 配置管理

```bash
# 显示配置
nekoclaw config show

# 编辑配置
nekoclaw config edit

# 设置默认供应商
nekoclaw config set provider openai

# 设置默认模型
nekoclaw config set model gpt-4o

# 获取配置值
nekoclaw config get provider
```

### 8.4 供应商管理

```bash
# 列出供应商
nekoclaw provider list

# 切换供应商
nekoclaw provider use openai

# 查看当前供应商
nekoclaw provider current

# 获取模型列表
nekoclaw provider models

# 添加自定义供应商
nekoclaw provider add my-provider \
  --base-url https://api.example.com/v1 \
  --api-key-env MY_API_KEY \
  --default-model gpt-4
```

### 8.5 TUI 命令

在 TUI 中输入以下命令：

```
/provider              # 进入供应商选择界面
/provider list         # 列出供应商
/provider use <name>   # 切换供应商
/provider models       # 获取模型列表

/model                 # 列出模型
/model <name>          # 切换模型

/session list          # 列出会话
/session new [name]    # 创建会话
/session switch <name> # 切换会话

/settings              # 打开设置页面

/auth code             # 生成认证码
/auth list             # 列出设备
/unlock                # 解锁网关

/status                # 显示状态
/help                  # 显示帮助
/quit                  # 退出
```

---

## 9. 完整示例流程

### 第一次使用到与 AI 对话的完整流程：

```bash
# 1. 检查版本
nekoclaw version

# 2. 初始化配置
nekoclaw config init

# 3. 设置 API 密钥（以 OpenAI 为例）
export OPENAI_API_KEY="sk-xxxxxxxxxxxxxxxxxxxxxxxx"

# 4. 检查环境
nekoclaw doctor

# 5. 启动服务（带 TUI）
ekoclaw start

# 6. 在 TUI 中解锁网关
# 按 'i' 进入输入模式
# 输入 /unlock
# 按 Enter

# 7. 查看可用供应商
# 输入 /provider list

# 8. 切换供应商（如需要）
# 输入 /provider use deepseek

# 9. 查看可用模型
# 输入 /provider models

# 10. 切换模型
# 输入 /model gpt-4o

# 11. 打开 Web 界面
# 浏览器访问 http://127.0.0.1:18765
# 开始与 AI 对话

# 12. 退出 TUI
# 输入 /quit 或按 'q'
```

---

## 10. 故障排除

### 10.1 无法启动服务

```bash
# 检查端口是否被占用
lsof -i :18765

# 使用其他端口
nekoclaw start -p 8080
```

### 10.2 API 密钥无效

```bash
# 检查环境变量是否设置
echo $OPENAI_API_KEY

# 检查配置是否正确
nekoclaw config show

# 重新初始化配置
nekoclaw config init
```

### 10.3 无法获取模型列表

某些供应商（如 Anthropic、Gemini、iFlow）不支持 `/models` API 端点，会返回预定义的模型列表。

### 10.4 TUI 显示异常

```bash
# 尝试无 TUI 模式
nekoclaw start --no-tui
```

---

## 配置文件示例

完整的 `~/.nekoclaw/config.toml` 示例：

```toml
[agent]
model = "openai/gpt-4o"
workspace = "/home/username/.nekoclaw/workspace"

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
name = "iflow"
api_key_env = "IFLOW_API_KEY"
base_url = "https://api.iflow.cn/v1"
default_model = "gpt-4o"

[tools]
enabled = ["read", "write", "edit", "exec", "glob", "grep", "ls", "web_fetch"]
sandbox = false

[security]
audit_log = true
jwt_expiration_hours = 168
```

---

## 更多信息

- 项目地址：https://github.com/yourusername/nekoclaw
- 问题反馈：https://github.com/yourusername/nekoclaw/issues
