#!/usr/bin/env bash
set -Eeuo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

if [[ "$(id -u)" -eq 0 ]]; then
    echo "[Diafragma]: do not run makepkg as root; use an unprivileged build user" >&2
    exit 1
fi

for tool in makepkg git; do
    command -v "$tool" >/dev/null 2>&1 || {
        echo "[Diafragma]: missing build tool: $tool" >&2
        exit 1
    }
done

cd "$SCRIPT_DIR"
makepkg --syncdeps --cleanbuild --clean --noconfirm
