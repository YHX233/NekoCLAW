#!/bin/bash
# 在 Orange Pi 3B 上编译 NekoCLAW 的脚本

set -e

echo "=== NekoCLAW 编译脚本 ==="

# 检查是否已安装 Rust
if ! command -v cargo &> /dev/null; then
    echo "正在安装 Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source $HOME/.cargo/env
fi

# 显示系统信息
echo ""
echo "系统信息:"
echo "  设备: $(cat /proc/device-tree/model 2>/dev/null || echo 'Unknown')"
echo "  架构: $(uname -m)"
echo "  系统: $(uname -a)"

# 进入项目目录
cd ~/NekoClaw

echo ""
echo "开始编译..."
cargo build --release

echo ""
echo "=== 编译完成 ==="
echo "可执行文件: target/release/nekoclaw"
echo ""
ls -lh target/release/nekoclaw
