#!/usr/bin/env bash
# =============================================================================
# push-to-github.sh — One-time push of RustOS to your GitHub repo
# =============================================================================
# This script helps you push the initial RustOS commit to your GitHub repo.
# It does NOT use any hardcoded token — tokens must be provided via env var
# or interactive prompt, never committed to the repo.
#
# Usage:
#   GH_TOKEN=ghp_xxxxxxxxxxxx bash scripts/push-to-github.sh
#
# Or interactively (it will prompt for the token):
#   bash scripts/push-to-github.sh
# =============================================================================
set -euo pipefail

REPO_URL="https://github.com/salom600/Rustos.git"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

cd "${REPO_ROOT}"

# --- 1. Get token from env or prompt ---------------------------------------
if [ -z "${GH_TOKEN:-}" ]; then
  echo "==> No GH_TOKEN env var set. You'll need to paste a fresh token."
  echo "    (Create one at https://github.com/settings/tokens with repo scope."
  echo "     Do NOT reuse any previously-exposed token — revoke those first.)"
  echo ""
  read -rsp "Paste token (hidden): " GH_TOKEN
  echo ""
fi

if [ -z "${GH_TOKEN}" ]; then
  echo "::error::No token provided. Aborting."
  exit 1
fi

# --- 2. Validate that we're in the RustOS repo -----------------------------
if [ ! -f .config ] || [ ! -f config/x86_64/rustos.toml ]; then
  echo "::error::Not in a RustOS repo root. Aborting."
  exit 1
fi

# --- 3. Check that the GitHub repo exists; create it if not ---------------
echo "==> Checking if GitHub repo exists…"
HTTP_CODE=$(curl -s -o /dev/null -w "%{http_code}" \
  -H "Authorization: token ${GH_TOKEN}" \
  -H "Accept: application/vnd.github+json" \
  https://api.github.com/repos/salom600/Rustos)

if [ "${HTTP_CODE}" = "404" ]; then
  echo "==> Repo doesn't exist — creating salom600/Rustos…"
  curl -sS -X POST \
    -H "Authorization: token ${GH_TOKEN}" \
    -H "Accept: application/vnd.github+json" \
    https://api.github.com/user/repos \
    -d '{"name":"Rustos","description":"RustOS — a Rust-forward OS built on the Redox microkernel. Built in GitHub Actions.","private":false,"has_issues":true,"has_projects":false,"has_wiki":false}' \
    > /dev/null
  echo "   Created."
elif [ "${HTTP_CODE}" = "200" ]; then
  echo "   Repo already exists — will push to existing repo."
else
  echo "::error::Unexpected GitHub API response: ${HTTP_CODE}"
  echo "    Check your token has 'repo' scope."
  exit 1
fi

# --- 4. Add remote (or update URL) ----------------------------------------
if ! git remote get-url origin >/dev/null 2>&1; then
  git remote add origin "${REPO_URL}"
fi
# Always rewrite the URL to include the token so push succeeds.
# The token is in the URL only for the duration of this command — we strip
# it again below.
git remote set-url origin "https://${GH_TOKEN}@github.com/salom600/Rustos.git"

# --- 5. Push! ---------------------------------------------------------------
echo "==> Pushing main branch…"
git push -u origin main

# --- 6. Strip token from remote URL (so it doesn't leak into .git/config) -
git remote set-url origin "${REPO_URL}"
echo "   (Token stripped from .git/config.)"

# --- 7. Optional: create the v0.1.0 release tag ----------------------------
echo ""
read -rp "Create v0.1.0 tag + trigger first CI build? [y/N] " CREATE_TAG
if [[ "${CREATE_TAG}" =~ ^[Yy]$ ]]; then
  git tag -a v0.1.0 -m "RustOS v0.1.0 (Aurora) — initial release"
  # Push tag with token (then strip)
  git remote set-url origin "https://${GH_TOKEN}@github.com/salom600/Rustos.git"
  git push origin v0.1.0
  git remote set-url origin "${REPO_URL}"
  echo ""
  echo "✅ Tag v0.1.0 pushed. Watch the build at:"
  echo "   https://github.com/salom600/Rustos/actions"
  echo ""
  echo "   The build takes ~90 minutes. When it finishes, your ISO will be"
  echo "   downloadable from:"
  echo "   https://github.com/salom600/Rustos/releases/tag/v0.1.0"
else
  echo "Skipping tag. You can push it later with: git tag v0.1.0 && git push origin v0.1.0"
fi

echo ""
echo "✅ Done."
