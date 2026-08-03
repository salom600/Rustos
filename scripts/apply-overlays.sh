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

echo "::group::Patching podman/redox-base-containerfile"
# Master already uses debian:trixie, but for completeness we ensure it.
# 0.9.0 used debian:bookworm-20240513-slim which ships glibc 2.36, but
# the Rust toolchain Redox pins requires glibc 2.38+.
#
# We also append a step to install rustup + the Redox-pinned Rust
# toolchain INSIDE the container. Master's containerfile does NOT install
# rustup — it assumes the host's rustup gets volume-mounted via PATH.
# That doesn't work on GitHub Actions because the host's $HOME/.cargo/bin
# is not in the /root volume mount. So we install rustup in the container
# explicitly.
CONTAINERFILE="${REDOX_DIR}/podman/redox-base-containerfile"
if [ -f "${CONTAINERFILE}" ]; then
  # Patch 1: ensure Debian Trixie (not Bookworm)
  if grep -q "debian:bookworm" "${CONTAINERFILE}"; then
    sed -i 's|debian:bookworm-20240513-slim|debian:trixie|g' "${CONTAINERFILE}"
    sed -i 's|FROM debian:bookworm|FROM debian:trixie|g' "${CONTAINERFILE}"
    echo "  Patched: FROM debian:bookworm -> FROM debian:trixie"
  fi

  # Patch 2: append rustup + cbindgen + nasm + just install step
  # (Master's containerfile doesn't do this — it assumes the host's tools
  #  get volume-mounted. That breaks on CI runners.)
  if ! grep -q "Install rustup + Rust host tools" "${CONTAINERFILE}"; then
    cat >> "${CONTAINERFILE}" <<'RUSTUP_EOF'

# Install rustup + Rust toolchain + host tools INSIDE the container.
# (Master's containerfile doesn't do this — it assumes the host's rustup,
#  cbindgen, nasm, just get volume-mounted via PATH. That breaks on CI
#  runners where $HOME/.cargo/bin is not in the container's /root volume.)
# nasm is already apt-installed above, but we ensure cbindgen + just
# via cargo install.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | \
        sh -s -- -y --default-toolchain nightly --profile minimal
ENV PATH="/root/.cargo/bin:${PATH}"
RUN /root/.cargo/bin/cargo install --locked cbindgen just
RUSTUP_EOF
    echo "  Patched: appended rustup + cbindgen + just install step"
  fi

  echo "  First 3 lines of patched containerfile:"
  head -3 "${CONTAINERFILE}"
  echo "  ..."
  tail -10 "${CONTAINERFILE}"
else
  echo "  (no podman/redox-base-containerfile in Redox tree — skipping patch)"
fi
echo "::endgroup::"

echo ""
echo "✅ Overlays applied successfully to ${REDOX_DIR}"
