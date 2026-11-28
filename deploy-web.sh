#!/usr/bin/env bash
set -e

REMOTE_URL=$(git remote get-url origin)
DEPLOY_URL="https://ksjeshin.github.io/solar-system/"

echo "==> Building WASM (this takes ~20 min on first run)..."
trunk build --release --public-url /solar-system/

echo "==> Deploying to gh-pages..."
GIT_NAME=$(git config user.name)
GIT_EMAIL=$(git config user.email)
git -C dist init -b gh-pages
git -C dist config user.name "$GIT_NAME"
git -C dist config user.email "$GIT_EMAIL"
git -C dist add -A
git -C dist commit -m "Deploy $(date '+%Y-%m-%d %H:%M')"
git -C dist push -f "$REMOTE_URL" HEAD:gh-pages
rm -rf dist/.git

echo ""
echo "Done. Live at $DEPLOY_URL"
echo "(Allow ~30 seconds for GitHub Pages to update)"
