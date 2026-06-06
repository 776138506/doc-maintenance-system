#!/usr/bin/env bash
# doc-gov install-hook 跨平台 wrapper
# 实际功能由 `doc-gov install-hook` 命令提供
# 此脚本作为 fallback：用户没有 cargo 装 binary 时可用

set -e

# 1. 找 doc-gov binary
DOC_GOV=""
if command -v doc-gov >/dev/null 2>&1; then
    DOC_GOV="$(command -v doc-gov)"
elif [ -x "$HOME/.local/bin/doc-gov" ]; then
    DOC_GOV="$HOME/.local/bin/doc-gov"
elif [ -x "$HOME/.cargo/bin/doc-gov" ]; then
    DOC_GOV="$HOME/.cargo/bin/doc-gov"
fi

if [ -z "$DOC_GOV" ]; then
    echo "doc-gov: error — binary not found"
    echo "  Install: cargo install --path <skill-src>/doc-maintenance-system"
    echo "  Or: download binary from GitHub releases"
    exit 1
fi

# 2. 调 doc-gov install-hook
exec "$DOC_GOV" install-hook
