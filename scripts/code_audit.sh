#!/usr/bin/env bash
# Runs the code-audit tool package once and writes a redacted summary.
set -euo pipefail

mkdir -p code-audit
SUMMARY="code-audit/summary.md"
REDACT="${REDACT:-200}"

{
  echo "# Code audit summary"
  echo
  echo "run: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo
  echo "## Lines of code (tokei)"
  echo '```'
  tokei . 2>/dev/null | head -n 30 || echo "tokei unavailable"
  echo '```'
  echo
  echo "## Unused dependencies (cargo-machete)"
  echo '```'
  cargo machete 2>/dev/null | head -n "$REDACT" || echo "cargo-machete unavailable"
  echo '```'
  echo
  echo "## Clippy (all targets, all features)"
  echo '```'
  cargo clippy --workspace --all-targets --all-features --locked -- -D warnings 2>&1 | tail -n "$REDACT" || true
  echo '```'
  echo
  echo "## TODO / FIXME markers"
  echo '```'
  grep -rIn --include='*.rs' --include='*.kt' -E 'TODO|FIXME' crates android/app/src 2>/dev/null | head -n 100 || true
  echo '```'
} > "$SUMMARY"

echo "wrote $SUMMARY"
