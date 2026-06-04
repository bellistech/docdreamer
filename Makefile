# Doctor Dreamer's Mark Down Reader — developer targets.
.PHONY: run build release install test fmt fmt-check clippy audit check bundle third-party clean

PREFIX ?= /usr/local

# Run in debug
run:
	cargo run

# Debug build (fast, unoptimised — for development)
build:
	cargo build

# Optimised, size-stripped release binary -> target/release/docdreamer
release:
	cargo build --release

# Install the release binary to $(PREFIX)/bin  (default: /usr/local/bin).
# Usage: make install
#        make install PREFIX=~/.local
install: release
	install -d "$(PREFIX)/bin"
	install -m 755 target/release/docdreamer "$(PREFIX)/bin/docdreamer"

# Run all tests (unit + integration)
test:
	cargo test

# Format sources
fmt:
	cargo fmt

# Verify formatting (CI gate)
fmt-check:
	cargo fmt -- --check

# Lint; warnings are errors
clippy:
	cargo clippy --all-targets -- -D warnings

# Dependency vulnerability scan (needs: cargo install cargo-audit)
audit:
	cargo audit

# Full pre-commit gate
check: fmt-check clippy test

# Build a macOS .app bundle (needs: cargo install cargo-bundle)
bundle:
	cargo bundle --release

# Regenerate THIRD_PARTY.json (Apache-2.0 §4 + MIT notice compliance).
# Run after any Cargo.lock change. Needs: cargo install cargo-bundle-licenses
third-party:
	cargo bundle-licenses --format json --output THIRD_PARTY.json

clean:
	cargo clean
