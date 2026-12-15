#!/usr/bin/env bash
set -Eeuo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "${SCRIPT_DIR}/../.." && pwd)"
BUILD_DIR="${REPO_ROOT}/distro/live-build"
ISO_NAME="live-image-amd64.hybrid.iso"

if [[ "$(id -u)" -ne 0 ]]; then
    if ! command -v sudo >/dev/null 2>&1; then
        echo "This build needs root privileges. Run it with sudo." >&2
        exit 1
    fi
    exec sudo -- "$0" "$@"
fi

for tool in lb debootstrap xorriso mksquashfs; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "Missing build dependency: $tool" >&2
        exit 1
    fi
done

mkdir -p "$BUILD_DIR"
cd "$BUILD_DIR"

echo "[Diafragma]: configuring Debian Trixie amd64 live image"
lb config \
    --distribution trixie \
    --architectures amd64 \
    --binary-images iso-hybrid \
    --bootloaders "grub-efi grub-pc" \
    --archive-areas "main contrib non-free non-free-firmware" \
    --debian-installer false \
    --apt-recommends true \
    --firmware-chroot true \
    --firmware-binary true \
    --checksums sha256 \
    --iso-application "Diafragma ROS" \
    --iso-publisher "JCDesigns" \
    --iso-volume "DIAFRAGMA_ROS"

echo "[Diafragma]: building live system (this can take a while)"
lb build

if [[ ! -s "$ISO_NAME" ]]; then
    echo "Build finished without the expected ISO: $ISO_NAME" >&2
    exit 1
fi

echo "[Diafragma]: validating ISO"
file "$ISO_NAME"
xorriso -indev "$ISO_NAME" -report_el_torito as_mkisofs >/dev/null
sha256sum "$ISO_NAME"
echo "[Diafragma]: ISO build completed"
