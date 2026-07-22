#!/usr/bin/env bash
# Bootstrap — make a fresh checkout / worktree runnable (see docs/workflow.md).
# Idempotent; safe to re-run.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

# System prerequisites (install once, machine-level — needs sudo):
#   sudo apt install build-essential pkg-config
# Phase 1 GUI deps (egui/eframe) will additionally need, e.g.:
#   sudo apt install libxkbcommon-dev libwayland-dev libx11-dev
missing=()
command -v cc >/dev/null 2>&1 || missing+=("build-essential (cc)")
command -v pkg-config >/dev/null 2>&1 || missing+=("pkg-config")
if [ "${#missing[@]}" -gt 0 ]; then
  echo "WARNING: missing system prerequisites: ${missing[*]}" >&2
  echo "         install with: sudo apt install build-essential pkg-config" >&2
fi

echo "==> cargo fetch"
cargo fetch

# Phase 1: download the prebuilt PDFium (V8) shared library into ./vendor.
# Placeholder until Phase 1 adds the pinned version + checksum:
#   vendor/pdfium/lib/libpdfium.so  (from bblanchon/pdfium-binaries, pdfium-v8-linux-x64)
mkdir -p vendor

echo "==> bootstrap OK"
