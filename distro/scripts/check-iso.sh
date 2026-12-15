#!/usr/bin/env bash
set -Eeuo pipefail

ISO="${1:-distro/live-build/live-image-amd64.hybrid.iso}"

if [[ ! -s "$ISO" ]]; then
    echo "ISO not found or empty: $ISO" >&2
    exit 1
fi

command -v xorriso >/dev/null 2>&1 || {
    echo "xorriso is required to inspect the ISO." >&2
    exit 1
}

echo "[Diafragma]: inspecting $ISO"
file "$ISO"
xorriso -indev "$ISO" -report_el_torito as_mkisofs
sha256sum "$ISO"
