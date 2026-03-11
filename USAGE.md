# NekoCLAW 使用说明

NekoCLAW 是一个本地优先的 AI Agent 平台。

## 基本命令

```bash
nekoclaw [OPTIONS] [COMMAND]
```

### 全局选项
- `-v, --verbose` - 显示详细日志
- `-c, --config <CONFIG>` - 指定配置文件路径
- `-h, --help` - 显示帮助
- `-V, --version` - 显示版本

---

## 子命令

### 1. `start` - 启动服务

启动 NekoCLAW 网关服务。

```bash
nekoclaw start [OPTIONS]
```

**选项：**
- `-p, --port <PORT>` - 服务端口（默认：18765）
- `-h, --host <HOST>` - 服务地址（默认：127.0.0.1）
- `--no-tui` - 不使用 TUI 界面（仅命令行模式）

**示例：**
```bash
# 默认启动（带 TUI 界面）
ekoclaw start

# 指定端口启动
nekoclaw start -p 8080

# 后台运行（无 TUI）
ekoclaw start --no-tui
```

---

### 2. `auth` - 认证管理

管理设备和认证码。

```bash
nekoclaw auth [OPTIONS] <COMMAND>
```

**子命令：**

#### `auth code` - 生成认证码
```bash
nekoclaw auth code [OPTIONS]
```
- `-l, --long-term` - 生成长期有效的认证码
- `-d, --duration <HOURS>` - 设置有效期（小时）
- `--description <DESC>` - 添加描述

#### `auth list` - 列出已授权设备
```bash
nekoclaw auth list
```

#### `auth revoke` - 撤销设备授权
```bash
nekoclaw auth revoke <DEVICE_ID>
```

**示例：**
```bash
# 生成一次性认证码
nekoclaw auth code

# 生成 24 小时有效的认证码
nekoclaw auth code -l -d 24 --description "测试设备"

# 列出所有设备
nekoclaw auth list

# 撤销设备授权
nekoclaw auth revoke xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
```

---

### 3. `config` - 配置管理

管理 NekoCLAW 配置文件。

```bash
nekoclaw config [OPTIONS] <COMMAND>
```

**子命令：**

#### `config show` - 显示当前配置
```bash
nekoclaw config show
```

#### `config edit` - 编辑配置
```bash
nekoclaw config edit
```

#### `config init` - 初始化默认配置
```bash
nekoclaw config init
```

---

### 4. `session` - 会话管理

管理 AI 会话。

```bash
nekoclaw session [OPTIONS] <COMMAND>
```

**子命令：**

#### `session list` - 列出所有会话
```bash
nekoclaw session list
```

#### `session new` - 创建新会话
```bash
nekoclaw session new [NAME]
```

#### `session delete` - 删除会话
```bash
nekoclaw session delete <NAME>
```

#### `session clear` - 清空所有会话
```bash
nekoclaw session clear
```

---

### 5. `doctor` - 诊断检查

检查系统环境和依赖。

```bash
nekoclaw doctor
```

---

### 6. `version` - 版本信息

显示版本信息。

```bash
nekoclaw version
```

---

## 快速开始

### 1. 初始化配置
```bash
nekoclaw config init
```

### 2. 编辑配置（设置 API 密钥等）
```bash
nekoclaw config edit
```

### 3. 启动服务
```bash
nekoclaw start
```

### 4. 生成认证码（供客户端连接）
```bash
nekoclaw auth code
```

---

## TUI 界面快捷键

启动服务后进入 TUI 界面：

- `i` - 进入输入模式
- `q` - 退出
- `h` - 显示帮助
- `Enter` - 执行命令
- `Esc` - 返回正常模式
- `Ctrl+C`（输入模式下）- 取消输入

---

## 配置文件位置

- Linux: `~/.config/nekoclaw/config.toml`
- macOS: `~/Library/Application Support/nekoclaw/config.toml`

---

## 常用命令速查

```bash
# 启动服务（默认）
ekoclaw start

# 后台启动
nekoclaw start --no-tui

# 查看配置
nekoclaw config show

# 生成认证码
nekoclaw auth code

# 查看已连接设备
nekoclaw auth list

# 查看会话列表
nekoclaw session list

# 检查环境
nekoclaw doctor
```
