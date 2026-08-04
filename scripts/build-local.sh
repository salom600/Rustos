#!/usr/bin/env bash
# =============================================================================
# build-local.sh — Local developer build of RustOS
# =============================================================================
# Clones Redox (if not present), applies our overlays, and runs the build.
# This is the same sequence the GitHub Actions workflow runs — so a passing
# local build strongly predicts a passing CI build.
#
# Prerequisites (Ubuntu 24.04 / Debian 13):
#   sudo apt install podman fuse genext2fs make m4 perl qemu-system-x86 \
#     qemu-utils tar wget autoconf autopoint bison build-essential flex \
#     gperf libfuse-dev libssl-dev pkg-config rsync unzip git
#
# Usage:
#   bash scripts/build-local.sh          # full build
#   bash scripts/build-local.sh --qemu   # build then boot in QEMU
# =============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
REDOX_DIR="${REPO_ROOT}/redox"
REDOX_TAG=0.9.0

RUN_QEMU=0
for arg in "$@"; do
  case "$arg" in
    --qemu) RUN_QEMU=1 ;;
    *) echo "Unknown arg: $arg" ; exit 2 ;;
  esac
done

echo "==> [1/5] Clone Redox OS master (if missing)"
if [ ! -d "${REDOX_DIR}" ]; then
  git clone --depth=1 --branch master \
    https://gitlab.redox-os.org/redox-os/redox.git "${REDOX_DIR}"
  cd "${REDOX_DIR}"
  # CRITICAL: Redox has 5 submodules (cookbook, installer, rust, redoxfs, relibc)
  # Without these, `make all` fails with:
  #   error: manifest path `installer/Cargo.toml` does not exist
  git submodule update --init --depth=1 --recursive
  cd "${REPO_ROOT}"
else
  echo "  (already present — skipping clone)"
fi

echo "==> [2/5] Apply RustOS overlays"
bash "${SCRIPT_DIR}/apply-overlays.sh" "${REDOX_DIR}"

echo "==> [3/5] Bootstrap (Podman)"
cd "${REDOX_DIR}"
if [ ! -d cookbook/prefix ]; then
  ./podman_bootstrap.sh -d
else
  echo "  (cookbook prefix exists — skipping bootstrap)"
fi

echo "==> [4/5] Build (make all)"
make all CONFIG_NAME=rustos ARCH=x86_64
PODMAN_USERNS=keep-id

echo "==> [5/5] Build ISO (make live)"
# Master's Makefile uses 'make live' (not 'make iso') to build the bootable
# ISO. The output file is build/<arch>/redox-live.iso
make live CONFIG_NAME=rustos ARCH=x86_64

ISO=$(find "${REDOX_DIR}/build" -maxdepth 2 -name '*.iso' | head -n1)
if [ -z "${ISO}" ]; then
  echo "::error::No ISO produced."
  exit 1
fi

cp "${ISO}" "${REPO_ROOT}/rustos-x86_64.iso"
sha256sum "${REPO_ROOT}/rustos-x86_64.iso" | tee "${REPO_ROOT}/rustos-x86_64.iso.sha256"

echo ""
echo "✅ Build complete: ${REPO_ROOT}/rustos-x86_64.iso"
ls -lh "${REPO_ROOT}/rustos-x86_64.iso"

if [ "${RUN_QEMU}" -eq 1 ]; then
  echo ""
  echo "==> Booting in QEMU (Ctrl-A X to quit)…"
  qemu-system-x86_64 \
    -cdrom "${REPO_ROOT}/rustos-x86_64.iso" \
    -m 2048 -smp 2 \
    -serial stdio \
    -boot d
fi
