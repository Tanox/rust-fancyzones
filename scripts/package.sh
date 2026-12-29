#!/usr/bin/env bash
# 组装 macOS/Linux 发布归档（仅外壳）：rust-fancyzones-v<版本>-<os>-<arch>.zip|tar.gz
# 用法：scripts/package.sh <rust-target-triple> [版本]
# 归档内容：顶层目录 rust-fancyzones/，内含 rust-fancyzones + LICENSE + THIRD-PARTY-NOTICES.md，中转目录用 .tmp/package/。
set -euo pipefail

target="${1:?用法: scripts/package.sh <rust-target-triple> [版本]}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="${2:-}"
if [[ -z "$version" ]]; then
  version="$(awk '/^\[package\]/{f=1;next} /^\[/{f=0} f && $1=="version"{gsub(/"/,"",$3); print $3; exit}' "$root/Cargo.toml")"
fi
[[ -n "$version" ]] || { echo "无法从 Cargo.toml 读取版本号" >&2; exit 1; }

case "$target" in
  x86_64-*) arch=x64 ;;
  aarch64-*) arch=arm64 ;;
  *) echo "不支持的架构：$target" >&2; exit 1 ;;
esac
case "$target" in
  *-apple-darwin) os=macos; ext=zip ;;
  *-linux-*) os=linux; ext=tar.gz ;;
  *) echo "不支持的平台：$target" >&2; exit 1 ;;
esac

bin="$root/target/$target/release/rust-fancyzones"
[[ -f "$bin" ]] || { echo "缺少编译产物：${bin}（先运行 cargo build --release --locked --target ${target}）" >&2; exit 1; }

name="rust-fancyzones-v${version}-${os}-${arch}"
# 归档内固定一层顶层目录 rust-fancyzones/，避免解压时文件散落且不随版本改名
top="rust-fancyzones"
parent="$root/.tmp/package/$target"
stage="$parent/$top"
rm -rf "$parent"
mkdir -p "$stage" "$root/dist"
cp "$bin" "$stage/rust-fancyzones"
chmod 0755 "$stage/rust-fancyzones"
for doc in LICENSE THIRD-PARTY-NOTICES.md; do
  [[ -f "$root/$doc" ]] || { echo "缺少合规文件：$root/$doc" >&2; exit 1; }
  cp "$root/$doc" "$stage/$doc"
done

archive="$root/dist/${name}.${ext}"
rm -f "$archive"
if [[ "$ext" == "zip" ]]; then
  # macOS 自带 zip；压缩包内顶层为 rust-fancyzones/，与 Windows 归档结构一致
  (cd "$parent" && zip -q -r "$archive" "$top")
else
  tar -czf "$archive" -C "$parent" "$top"
fi
echo "已打包：${archive}（$(wc -c < "$archive" | tr -d ' ') 字节）"
