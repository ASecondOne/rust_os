#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

scripts/build_iso.sh
qemu-system-x86_64 -cdrom target/rust_os.iso -boot d -display gtk
