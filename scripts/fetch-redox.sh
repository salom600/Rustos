#!/usr/bin/env bash
# =============================================================================
# fetch-redox.sh — Clone or update the upstream Redox source tree
# =============================================================================
# Used by build-local.sh and for development exploration. Does NOT apply
# any RustOS overlays — this is purely the upstream fetch.
# =============================================================================
set -euo pipefail

REDOX_DIR="${1:-./redox}"
REDOX_TAG="${REDOX_TAG:-0.9.0}"

if [ -d "${REDOX_DIR}/.git" ]; then
  echo "==> Updating existing Redox clone at ${REDOX_DIR}"
  cd "${REDOX_DIR}"
  git fetch --tags --depth=1 origin "${REDOX_TAG}"
  git checkout "${REDOX_TAG}"
else
  echo "==> Cloning Redox OS ${REDOX_TAG} into ${REDOX_DIR}"
  git clone --depth=1 --branch "${REDOX_TAG}" \
    https://gitlab.redox-os.org/redox-os/redox.git "${REDOX_DIR}"
fi

echo ""
echo "✅ Redox OS ${REDOX_TAG} ready at ${REDOX_DIR}"
