#!/usr/bin/env bash
set -Eeuo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
OUT_DIR="$(cd -- "${SCRIPT_DIR}/../archiso/out" && pwd)"
shopt -s nullglob
images=("$OUT_DIR"/diafragma-ros-*.iso)

(( ${#images[@]} > 0 )) || { echo "[Diafragma]: no ISO found in $OUT_DIR" >&2; exit 1; }
for iso in "${images[@]}"; do
    [[ -s "$iso" ]] || { echo "[Diafragma]: empty ISO: $iso" >&2; exit 1; }
    xorriso -indev "$iso" -report_el_torito as_mkisofs >/dev/null
    if [[ -f "$iso.sha256" ]]; then
        (cd "$OUT_DIR" && sha256sum --check "$(basename "$iso").sha256")
    fi
    echo "[Diafragma]: validated $iso"
done
