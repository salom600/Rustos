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

echo "::group::Copying custom recipes"
# Redox master uses 'redox/recipes/' directly (no cookbook submodule).
# Redox 0.9.0 used 'redox/cookbook/recipes/'. Support both layouts.
if [ -d "${REDOX_DIR}/recipes" ] && [ -d "${REDOX_DIR}/recipes/core" ]; then
  # Master layout: recipes/<category>/<pkg>/
  RECIPES_DIR="${REDOX_DIR}/recipes/dev"
  echo "  Detected master layout — copying to ${RECIPES_DIR}/"
elif [ -d "${REDOX_DIR}/cookbook/recipes" ]; then
  # Legacy 0.9.0 layout: cookbook/recipes/<pkg>/
  RECIPES_DIR="${REDOX_DIR}/cookbook/recipes"
  echo "  Detected 0.9.0 layout — copying to ${RECIPES_DIR}/"
else
  RECIPES_DIR="${REDOX_DIR}/recipes/dev"
  echo "  Unknown layout — defaulting to ${RECIPES_DIR}/"
fi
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
# In master, orbital recipe is at recipes/core/orbital/
# In 0.9.0, it was at cookbook/recipes/orbital/
ASSETS_SRC="${REPO_ROOT}/assets/branding"
ASSETS_DST=""
for candidate in "${REDOX_DIR}/recipes/core/orbital/res" \
                  "${REDOX_DIR}/recipes/orbital/res" \
                  "${REDOX_DIR}/cookbook/recipes/orbital/res"; do
  if [ -d "$(dirname "${candidate}")" ]; then
    ASSETS_DST="${candidate}"
    break
  fi
done
if [ -n "${ASSETS_DST}" ]; then
  mkdir -p "${ASSETS_DST}"
  if [ -d "${ASSETS_SRC}" ]; then
    cp -r "${ASSETS_SRC}/." "${ASSETS_DST}/" || true
    echo "  copied assets -> ${ASSETS_DST}"
  else
    echo "  (no assets directory — skipping)"
  fi
else
  echo "  (orbital recipe not found — skipping branding assets)"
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

echo "::group::Patching podman/redox-base-containerfile (Debian Trixie)"
# Redox 0.9.0's containerfile uses debian:bookworm-20240513-slim which
# ships glibc 2.36. The Rust toolchain pinned by Redox (nightly-2024-05-11,
# Rust 1.80.0) requires glibc 2.38+. Inside the container, cargo fails with:
#   cargo: /lib/x86_64-linux-gnu/libc.so.6: version `GLIBC_2.38' not found
#
# Fix: replace 'bookworm-20240513-slim' with 'trixie' (Debian 13), which
# ships glibc 2.40+. This is what Redox master does as of late 2025.
CONTAINERFILE="${REDOX_DIR}/podman/redox-base-containerfile"
if [ -f "${CONTAINERFILE}" ]; then
  if grep -q "debian:bookworm" "${CONTAINERFILE}"; then
    sed -i 's|debian:bookworm-20240513-slim|debian:trixie|g' "${CONTAINERFILE}"
    echo "  Patched: FROM debian:bookworm-20240513-slim -> FROM debian:trixie"
    echo "  First line of patched containerfile:"
    head -3 "${CONTAINERFILE}"
  else
    echo "  (containerfile doesn't reference bookworm — already patched or different)"
  fi
else
  echo "  (no podman/redox-base-containerfile in Redox tree — skipping patch)"
fi
echo "::endgroup::"

echo ""
echo "✅ Overlays applied successfully to ${REDOX_DIR}"
