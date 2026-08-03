#!/usr/bin/env bash
# =============================================================================
# fetch-redox.sh — Clone or update the upstream Redox source tree
# =============================================================================
# Used by build-local.sh and for development exploration. Does NOT apply
# any RustOS overlays — this is purely the upstream fetch.
#
# IMPORTANT: Redox has 5 git submodules (cookbook, installer, rust, redoxfs,
# relibc). Without them, `make all` fails immediately with:
#   error: manifest path `installer/Cargo.toml` does not exist
# We init them all shallowly here.
#
# NOTE: We use master branch instead of 0.9.0 tag because 0.9.0 has a
# broken relibc/Rust toolchain version mismatch (relibc 0.9.0 expects
# Rust 1.88+ features, but 0.9.0 pins Rust 1.80).
# =============================================================================
set -euo pipefail

REDOX_DIR="${1:-./redox}"
REDOX_BRANCH="${REDOX_BRANCH:-master}"

if [ -d "${REDOX_DIR}/.git" ]; then
  echo "==> Updating existing Redox clone at ${REDOX_DIR}"
  cd "${REDOX_DIR}"
  git fetch --depth=1 origin "${REDOX_BRANCH}"
  git checkout "${REDOX_BRANCH}"
  git submodule update --init --depth=1 --recursive
else
  echo "==> Cloning Redox OS (${REDOX_BRANCH}) into ${REDOX_DIR}"
  git clone --depth=1 --branch "${REDOX_BRANCH}" \
    https://gitlab.redox-os.org/redox-os/redox.git "${REDOX_DIR}"
  cd "${REDOX_DIR}"
  git submodule update --init --depth=1 --recursive
fi

echo ""
echo "✅ Redox OS (${REDOX_BRANCH}) ready at ${REDOX_DIR}"
echo ""
echo "Submodule status:"
git submodule status
echo ""
echo "Rust toolchain pin:"
cat rust-toolchain.toml