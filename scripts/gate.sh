#!/bin/sh
# The full gate of this repository. CI and a contributor run the same script.
# Usage: scripts/gate.sh [base]     With no base, the slop gate only prints its numbers.
set -eu
cd "$(dirname "$0")/.."

# Runs one check of this repository.
check() {
	cargo run --locked --quiet -- "$@"
}

cargo fmt --check
cargo clippy --locked --quiet --all-targets -- --deny warnings
cargo test --locked --quiet
check factory
check rules AGENTS.md SDLC.md
if [ -n "${1:-}" ]; then
	check slop --base "$1"
else
	check slop --report
fi
