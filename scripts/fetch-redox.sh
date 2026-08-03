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
# =============================================================================
set -euo pipefail

REDOX_DIR="${1:-./redox}"
REDOX_TAG="${REDOX_TAG:-0.9.0}"

if [ -d "${REDOX_DIR}/.git" ]; then
  echo "==> Updating existing Redox clone at ${REDOX_DIR}"
  cd "${REDOX_DIR}"
  git fetch --tags --depth=1 origin "${REDOX_TAG}"
  git checkout "${REDOX_TAG}"
  git submodule update --init --depth=1 --recursive
else
  echo "==> Cloning Redox OS ${REDOX_TAG} into ${REDOX_DIR}"
  git clone --depth=1 --branch "${REDOX_TAG}" \
    https://gitlab.redox-os.org/redox-os/redox.git "${REDOX_DIR}"
  cd "${REDOX_DIR}"
  git submodule update --init --depth=1 --recursive
fi

echo ""
echo "✅ Redox OS ${REDOX_TAG} ready at ${REDOX_DIR}"
echo ""
echo "Submodule status:"
git submodule status