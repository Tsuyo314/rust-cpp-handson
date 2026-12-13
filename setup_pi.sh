#!/bin/bash
# Rust×C++ ハンズオン 環境準備スクリプト（Raspberry Pi OS 64bit / Pi 5 用）
# 使い方: リポジトリフォルダ（このスクリプトがある場所）で
#   bash setup_pi.sh
# 注意: root ではなく、普段のユーザーで実行してください（sudo は中で使います）
set -eu

info() { echo -e "\n\033[1;34m[setup] $*\033[0m"; }
warn() { echo -e "\033[1;33m[注意] $*\033[0m"; }
fail() { echo -e "\033[1;31m[エラー] $*\033[0m"; exit 1; }

# ---- 0. 前提チェック ----
[ "$(id -u)" -ne 0 ] || fail "root ではなく、普段のユーザーで実行してください"
if [ -r /etc/os-release ]; then
  . /etc/os-release
  case "${ID:-}" in
    debian|raspbian|ubuntu) ;;
    *) warn "Raspberry Pi OS / Debian 系以外です（検出: ${PRETTY_NAME:-不明}）" ;;
  esac
fi
ARCH="$(dpkg --print-architecture 2>/dev/null || echo unknown)"
case "$ARCH" in
  arm64) ;;
  armhf) warn "32bit 版 OS です。64bit 版（arm64）を推奨します" ;;
  *)     warn "想定外のアーキテクチャです: $ARCH" ;;
esac

info "sudo のパスワードを聞かれたら、Pi のユーザーのパスワードを入力してください"
sudo -v

# ---- 1. C++ コンパイラ ----
info "1/2 build-essential をインストール（g++ / make）"
sudo apt-get update -y
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y build-essential curl

# ---- 2. Rust（rustup、aarch64-unknown-linux-gnu は公式対応）----
info "2/2 rustup で Rust をインストール（stable、非対話）"
if command -v rustup >/dev/null 2>&1; then
  warn "rustup はインストール済みです（更新だけ行う）"
  rustup update stable || true
else
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
fi
# このスクリプト後のシェルでも使えるように
export PATH="$HOME/.cargo/bin:$PATH"

# ---- 検証 ----
info "検証（期待出力の例は 準備手順_Pi.md を参照）"
g++ --version | head -1
rustc --version
cargo --version

info "完了。ハンズオンの実行例（リポジトリフォルダから）:"
echo "  C++:  g++ -std=c++17 01_assignment/cpp/main.cpp -o /tmp/cpp_ex && /tmp/cpp_ex"
echo "  Rust: rustc 01_assignment/rust/exercise.rs -o /tmp/rust_ex && /tmp/rust_ex"
echo "  （Rust 側はコンパイル時拒否が期待されます: error[E0382] — 章 01 の観察点。clone への修正は章 §7 参照）"
echo "  ASan（ch04以降）: g++ -fsanitize=address -g <file>.cpp -o /tmp/asan_ex && /tmp/asan_ex"
echo "  （ASan の arm64 Linux 対応は公式だが、このスクリプトでは未検証 — 実機で確認すること）"