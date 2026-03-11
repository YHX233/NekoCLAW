#!/bin/bash
set -e

echo "======================================"
echo "NekoClaw Linux ARM 交叉编译脚本"
echo "======================================"

# 加载环境变量
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
source $HOME/.cargo/env 2>/dev/null || true

# 确保 cargo-zigbuild 可用
if ! command -v cargo-zigbuild &> /dev/null; then
    echo "错误: cargo-zigbuild 未安装"
    echo "请先安装: cargo install cargo-zigbuild"
    exit 1
fi

# 确保目标已添加
rustup target add aarch64-unknown-linux-musl 2>/dev/null || true
rustup target add armv7-unknown-linux-musleabihf 2>/dev/null || true

# 创建 output 目录
mkdir -p output

echo ""
echo "[1/2] 编译 ARM64 (aarch64-unknown-linux-musl)..."
cargo zigbuild --release --target aarch64-unknown-linux-musl
cp target/aarch64-unknown-linux-musl/release/nekoclaw output/nekoclaw-linux-arm64
echo "✓ ARM64 编译完成: output/nekoclaw-linux-arm64"

echo ""
echo "[2/2] 编译 ARM32 (armv7-unknown-linux-musleabihf)..."
cargo zigbuild --release --target armv7-unknown-linux-musleabihf
cp target/armv7-unknown-linux-musleabihf/release/nekoclaw output/nekoclaw-linux-armv7
echo "✓ ARM32 编译完成: output/nekoclaw-linux-armv7"

echo ""
echo "======================================"
echo "编译完成!"
echo "======================================"
echo ""
ls -lh output/nekoclaw-linux-arm64 output/nekoclaw-linux-armv7
echo ""
echo "文件信息:"
file output/nekoclaw-linux-arm64
file output/nekoclaw-linux-armv7
