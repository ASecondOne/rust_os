#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

cargo build --target i686-unknown-none.json

ISO_ROOT="target/iso-root"
KERNEL_ELF="target/i686-unknown-none/debug/rust_os"

rm -rf "$ISO_ROOT"
mkdir -p "$ISO_ROOT/boot/grub"

cp iso/boot/grub/grub.cfg "$ISO_ROOT/boot/grub/grub.cfg"
cp "$KERNEL_ELF" "$ISO_ROOT/boot/rust_os.elf"

grub-mkrescue -o target/rust_os.iso "$ISO_ROOT" >/dev/null

echo "ISO created at: target/rust_os.iso"
