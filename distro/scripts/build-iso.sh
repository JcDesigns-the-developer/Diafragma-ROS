#!/usr/bin/env bash
set -Eeuo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "${SCRIPT_DIR}/../.." && pwd)"
PROFILE_DIR="${REPO_ROOT}/distro/archiso"
WORK_DIR="${REPO_ROOT}/distro/archiso/work"
OUT_DIR="${REPO_ROOT}/distro/archiso/out"

if [[ "$(id -u)" -ne 0 ]]; then
    command -v sudo >/dev/null 2>&1 || { echo "[Diafragma]: build requires root" >&2; exit 1; }
    exec sudo -- "$0" "$@"
fi

for tool in mkarchiso xorriso sha256sum; do
    command -v "$tool" >/dev/null 2>&1 || { echo "[Diafragma]: missing dependency: $tool" >&2; exit 1; }
done

mkdir -p "$WORK_DIR" "$OUT_DIR"
echo "[Diafragma]: building Arch Linux live image"
mkarchiso -v -w "$WORK_DIR" -o "$OUT_DIR" "$PROFILE_DIR"

shopt -s nullglob
images=("$OUT_DIR"/diafragma-ros-*.iso)
(( ${#images[@]} > 0 )) || { echo "[Diafragma]: no ISO was produced" >&2; exit 1; }
ISO_PATH="${images[-1]}"

echo "[Diafragma]: validating $ISO_PATH"
file "$ISO_PATH"
xorriso -indev "$ISO_PATH" -report_el_torito as_mkisofs >/dev/null
sha256sum "$ISO_PATH" | tee "$ISO_PATH.sha256"
echo "[Diafragma]: ISO build completed"
