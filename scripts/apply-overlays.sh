#!/usr/bin/env bash
# =============================================================================
# apply-overlays.sh — Inject RustOS overlays into a freshly-cloned Redox tree
# =============================================================================
# Usage:  bash scripts/apply-overlays.sh [REDOX_DIR]
# Default REDOX_DIR is ./redox
#
# What this does:
#   1. Copies our custom .config into the Redox root (selects our variant).
#   2. Copies config/x86_64/rustos.toml into Redox's config tree.
#   3. Copies our custom cookbook recipes (./packages/*) into Redox's
#      cookbook/recipes/ directory so `make` can find them.
#   4. Copies branding assets (wallpapers, logos) into the right places.
#   5. Patches Redox's mk/config.mk to point FILESYSTEM_CONFIG at our TOML.
# =============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
REDOX_DIR="${1:-${REPO_ROOT}/redox}"

if [ ! -d "${REDOX_DIR}" ]; then
  echo "::error::Redox source not found at ${REDOX_DIR}"
  echo "Run: git clone https://gitlab.redox-os.org/redox-os/redox.git ${REDOX_DIR}"
  exit 1
fi

echo "::group::Copying .config"
cp "${REPO_ROOT}/.config" "${REDOX_DIR}/.config"
cat "${REDOX_DIR}/.config"
echo "::endgroup::"

echo "::group::Copying filesystem config"
mkdir -p "${REDOX_DIR}/config/x86_64"
cp "${REPO_ROOT}/config/x86_64/rustos.toml" \
   "${REDOX_DIR}/config/x86_64/rustos.toml"
echo "Installed: ${REDOX_DIR}/config/x86_64/rustos.toml"
echo "::endgroup::"

echo "::group::Copying custom cookbook recipes"
RECIPES_DIR="${REDOX_DIR}/cookbook/recipes"
mkdir -p "${RECIPES_DIR}"
for pkg in "${REPO_ROOT}/packages"/*/; do
  name=$(basename "${pkg}")
  if [ -f "${pkg}recipe.toml" ]; then
    rm -rf "${RECIPES_DIR}/${name}"
    cp -r "${pkg}" "${RECIPES_DIR}/${name}"
    echo "  recipe: ${name} -> ${RECIPES_DIR}/${name}"
  fi
done
echo "::endgroup::"

echo "::group::Copying branding assets"
# Boot logo / wallpaper land in the Orbital assets directory.
ASSETS_SRC="${REPO_ROOT}/assets/branding"
ASSETS_DST="${REDOX_DIR}/recipes/orbital/res"
mkdir -p "${ASSETS_DST}"
if [ -d "${ASSETS_SRC}" ]; then
  cp -r "${ASSETS_SRC}/." "${ASSETS_DST}/" || true
  echo "  copied assets -> ${ASSETS_DST}"
else
  echo "  (no assets directory — skipping)"
fi
echo "::endgroup::"

echo "::group::Patching mk/config.mk (if needed)"
CONFIG_MK="${REDOX_DIR}/mk/config.mk"
if [ -f "${CONFIG_MK}" ]; then
  # If the user's .config doesn't override FILESYSTEM_CONFIG, we add it.
  if ! grep -q '^FILESYSTEM_CONFIG?=' "${REDOX_DIR}/.config"; then
    echo 'FILESYSTEM_CONFIG?=config/$(ARCH)/$(CONFIG_NAME).toml' \
      >> "${REDOX_DIR}/.config"
  fi
  echo "  patched: .config now contains:"
  cat "${REDOX_DIR}/.config"
else
  echo "  (no mk/config.mk in Redox tree — skipping patch)"
fi
echo "::endgroup::"

echo ""
echo "✅ Overlays applied successfully to ${REDOX_DIR}"
