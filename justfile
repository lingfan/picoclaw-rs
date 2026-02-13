# Justfile for picoclaw
# Install: cargo install just
# Run: just <command>

# Default recipe - show available commands
default:
    @just --list

# Build release binary
build:
    cargo build --release

# Build debug binary
debug:
    cargo build

# Build for all supported targets
build-all:
    cargo build --release --target x86_64-unknown-linux-gnu
    cargo build --release --target aarch64-unknown-linux-gnu
    cargo build --release --target riscv64gc-unknown-linux-gnu

# Run the application
run *ARGS:
    cargo run --release -- {{ARGS}}

# Install to system
install:
    cargo install --path .

# Uninstall from system
uninstall:
    cargo uninstall picoclaw

# Run tests
test:
    cargo test

# Run tests with coverage
test-coverage:
    cargo tarpaulin --out Html

# Check code
check:
    cargo check --all-features

# Format code
fmt:
    cargo fmt

# Check formatting
fmt-check:
    cargo fmt -- --check

# Run clippy
clippy:
    cargo clippy -- -D warnings

# Run all checks
lint: fmt-check clippy

# Clean build artifacts
clean:
    cargo clean

# Update dependencies
update:
    cargo update

# Run security audit
audit:
    cargo audit

# Check for outdated dependencies
outdated:
    cargo outdated

# Generate documentation
doc:
    cargo doc --no-deps --open

# Show binary size
size: build
    @ls -lh target/release/picoclaw

# Strip binary
strip: build
    strip target/release/picoclaw

# Compress with UPX
upx: build
    upx --best target/release/picoclaw

# Run with Docker
docker-build:
    docker build -t picoclaw .

docker-run:
    docker run -it --rm picoclaw

# Cross-compile for target
cross target:
    cross build --release --target {{target}}

# Release new version
release version:
    cargo release {{version}}

# Show help
help:
    @just --list
