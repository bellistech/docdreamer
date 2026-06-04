# Doctor Dreamer's Mark Down Reader — developer targets.
.PHONY: run build release test fmt fmt-check clippy audit check bundle clean

# Run in debug
run:
	cargo run

# Debug build
build:
	cargo build

# Optimized, size-stripped release build -> target/release/docdreamer
release:
	cargo build --release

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

clean:
	cargo clean
