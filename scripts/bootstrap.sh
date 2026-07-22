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

# Prebuilt PDFium (with V8) for linux-x64, pinned by release tag + sha256.
# Source: bblanchon/pdfium-binaries. The `pdfium_7881` ABI here must match the
# `pdfium-render` default feature (`pdfium_latest`) declared in Cargo.toml.
# Extracts to vendor/pdfium/lib/libpdfium.so, which the ffi module loads at
# runtime. Idempotent: re-runs skip the download when the checksum matches.
pdfium_tag="chromium/7881"
pdfium_asset="pdfium-v8-linux-x64.tgz"
pdfium_sha256="e67cd8ef6d32e30db254003340b82d32281451dd0482453dbab2d641a089e685"
pdfium_url="https://github.com/bblanchon/pdfium-binaries/releases/download/${pdfium_tag}/${pdfium_asset}"
pdfium_dir="vendor/pdfium"
pdfium_lib="${pdfium_dir}/lib/libpdfium.so"
pdfium_stamp="${pdfium_dir}/.sha256"

mkdir -p vendor

if [ -f "$pdfium_lib" ] && [ -f "$pdfium_stamp" ] \
  && [ "$(cat "$pdfium_stamp")" = "$pdfium_sha256" ]; then
  echo "==> PDFium already vendored ($pdfium_tag), skipping download"
else
  echo "==> downloading PDFium $pdfium_tag ($pdfium_asset)"
  tmp_archive="$(mktemp --suffix=.tgz)"
  trap 'rm -f "$tmp_archive"' EXIT
  curl -fSL --retry 3 -o "$tmp_archive" "$pdfium_url"

  echo "==> verifying sha256"
  echo "${pdfium_sha256}  ${tmp_archive}" | sha256sum --check --status \
    || { echo "ERROR: PDFium sha256 mismatch — refusing to install" >&2; exit 1; }

  echo "==> extracting into ${pdfium_dir}"
  rm -rf "$pdfium_dir"
  mkdir -p "$pdfium_dir"
  tar -xzf "$tmp_archive" -C "$pdfium_dir"
  [ -f "$pdfium_lib" ] || { echo "ERROR: ${pdfium_lib} not found after extract" >&2; exit 1; }
  printf '%s' "$pdfium_sha256" > "$pdfium_stamp"

  rm -f "$tmp_archive"
  trap - EXIT
  echo "==> PDFium installed at ${pdfium_lib}"
fi

echo "==> bootstrap OK"
