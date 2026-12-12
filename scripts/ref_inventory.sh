#!/usr/bin/env bash
# Inventories a reference repository without copying its code into this repo.
# Usage: ref_inventory.sh owner/repo <output-file>
set -euo pipefail

repo="$1"
out="$2"
dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT

git clone --quiet --depth 1 --filter=blob:none --sparse "https://github.com/${repo}.git" "$dir/src"
git -C "$dir/src" sparse-checkout set --no-cone '/*' '!/.github' >/dev/null 2>&1 || true

sha="$(git -C "$dir/src" rev-parse HEAD)"
license_file="$(find "$dir/src" -maxdepth 2 \( -iname 'LICENSE*' -o -iname 'COPYING*' \) | head -n1 || true)"
license_kind="unknown"
if [ -n "$license_file" ]; then
  license_kind="$(head -n 5 "$license_file" | tr '\n' ' ' | cut -c1-160)"
fi

files="$(find "$dir/src" -type f -not -path '*/.git/*' | wc -l | tr -d ' ')"
loc="$(tokei "$dir/src" --output json 2>/dev/null | jq '[.[] | select(type == "object") | (.code // 0)] | add' 2>/dev/null || echo '?')"
todos="$(grep -rIn --include='*.rs' --include='*.kt' --include='*.go' --include='*.ts' --include='*.js' --include='*.py' -E 'TODO|FIXME' "$dir/src" 2>/dev/null | wc -l | tr -d ' ')"

{
  echo "# Inventory: ${repo}"
  echo
  echo "- commit: \`${sha}\`"
  echo "- files: ${files}"
  echo "- code lines (tokei): ${loc}"
  echo "- TODO/FIXME: ${todos}"
  echo "- license file: \`${license_file##*/src/}\`"
  echo "- license head: ${license_kind}"
  echo
  echo "## Top-level tree"
  echo '```'
  (cd "$dir/src" && find . -maxdepth 2 -not -path '*/.git*' | sort | head -n 80)
  echo '```'
  echo
  echo "## Languages (tokei)"
  echo '```'
  tokei "$dir/src" 2>/dev/null | head -n 25 || true
  echo '```'
} > "$out"

echo "wrote $out"
