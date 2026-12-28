#!/bin/bash
# PostToolUse hook: after Claude edits Rust code, check formatting, lints and tests.
# Exit code 2 sends stderr back to Claude so it sees what failed.

file=$(jq -r '.tool_input.file_path // empty')
case "$file" in
  "$CLAUDE_PROJECT_DIR"/*.rs | "$CLAUDE_PROJECT_DIR"/Cargo.toml) ;;
  *) exit 0 ;;
esac

cd "$CLAUDE_PROJECT_DIR" || exit 2

run() {
  local output
  if ! output=$("$@" 2>&1); then
    printf 'FAILED: %s\n%s\n' "$*" "$output" >&2
    exit 2
  fi
}

run cargo fmt --check
run cargo clippy --quiet --all-targets -- -D warnings
run cargo test --quiet
