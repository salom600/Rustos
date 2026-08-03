#!/usr/bin/env bash
# =============================================================================
# verify-iso.sh — Post-build sanity check for a RustOS ISO
# =============================================================================
# Boots the ISO in QEMU (headless) for 90 seconds, captures the serial log,
# and searches for known boot markers. Exits 0 if the ISO appears bootable,
# 1 otherwise.  This is the same logic the CI workflow runs as a smoke-test.
#
# Usage: bash scripts/verify-iso.sh [ISO_PATH]
# =============================================================================
set -uo pipefail

ISO="${1:-rustos-x86_64.iso}"
LOG="${2:-boot.log}"

if [ ! -f "${ISO}" ]; then
  echo "::error::ISO not found: ${ISO}"
  exit 1
fi

if ! command -v qemu-system-x86_64 >/dev/null; then
  echo "::error::qemu-system-x86_64 not installed. Install with:"
  echo "   sudo apt install qemu-system-x86"
  exit 1
fi

echo "==> Booting ${ISO} in QEMU for 90s (headless)…"
set +e
timeout 90 qemu-system-x86_64 \
  -cdrom "${ISO}" \
  -m 2048 -smp 2 \
  -display none \
  -serial file:"${LOG}" \
  -boot d
echo "==> QEMU exited (or timed out)"

if [ ! -s "${LOG}" ]; then
  echo "::error::No boot log produced — QEMU may have failed to start."
  exit 1
fi

echo ""
echo "==> Boot log tail:"
tail -80 "${LOG}"

# Markers we accept as proof of a successful boot.
MARKERS=("RustOS" "redox" "orbital" "Welcome to RustOS" "login:")
HIT=0
for m in "${MARKERS[@]}"; do
  if grep -qi "$m" "${LOG}"; then
    echo "::notice::Boot marker found: '${m}'"
    HIT=1
    break
  fi
done

if [ "$HIT" -eq 1 ]; then
  echo ""
  echo "✅ ISO appears bootable."
  exit 0
else
  echo ""
  echo "::error::No known boot marker found in serial log."
  echo "::error::Inspect ${LOG} for the actual boot output."
  exit 1
fi
