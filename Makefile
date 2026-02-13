.PHONY: all build build-all install uninstall clean help run test fmt check clippy

# Build variables
BINARY_NAME=picoclaw
BUILD_DIR=target/release

# Version
VERSION?=$(shell git describe --tags --always --dirty 2>/dev/null || echo "dev")
BUILD_TIME=$(shell date +%FT%T%z)
RUST_VERSION=$(shell rustc --version 2>/dev/null | awk '{print $$2}')

# Installation
INSTALL_PREFIX?=$(HOME)/.local
INSTALL_BIN_DIR=$(INSTALL_PREFIX)/bin

# Workspace
PICOCLAW_HOME?=$(HOME)/.picoclaw
WORKSPACE_DIR?=$(PICOCLAW_HOME)/workspace

# OS detection
UNAME_S:=$(shell uname -s)
UNAME_M:=$(shell uname -m)

# Platform-specific settings
ifeq ($(UNAME_S),Linux)
    PLATFORM=linux
    ifeq ($(UNAME_M),x86_64)
        ARCH=amd64
    else ifeq ($(UNAME_M),aarch64)
        ARCH=arm64
    else ifeq ($(UNAME_M),riscv64)
        ARCH=riscv64
    else
        ARCH=$(UNAME_M)
    endif
else ifeq ($(UNAME_S),Darwin)
    PLATFORM=darwin
    ifeq ($(UNAME_M),x86_64)
        ARCH=amd64
    else ifeq ($(UNAME_M),arm64)
        ARCH=arm64
    else
        ARCH=$(UNAME_M)
    endif
else
    PLATFORM=$(UNAME_S)
    ARCH=$(UNAME_M)
endif

# Default target
all: build

## build: Build the picoclaw binary for current platform
build:
	@echo "Building $(BINARY_NAME) for $(PLATFORM)/$(ARCH)..."
	cargo build --release
	@echo "Build complete: $(BUILD_DIR)/$(BINARY_NAME)"

## debug: Build debug version
debug:
	@echo "Building $(BINARY_NAME) in debug mode..."
	cargo build
	@echo "Build complete: target/debug/$(BINARY_NAME)"

## build-all: Build picoclaw for all platforms
build-all:
	@echo "Building for multiple platforms..."
	@mkdir -p $(BUILD_DIR)
	cargo build --release --target x86_64-unknown-linux-gnu
	cargo build --release --target aarch64-unknown-linux-gnu
	cargo build --release --target riscv64gc-unknown-linux-gnu
	cargo build --release --target x86_64-apple-darwin
	cargo build --release --target aarch64-apple-darwin
	@echo "All builds complete"

## install: Install picoclaw to system
install: build
	@echo "Installing $(BINARY_NAME)..."
	@mkdir -p $(INSTALL_BIN_DIR)
	@cp $(BUILD_DIR)/$(BINARY_NAME) $(INSTALL_BIN_DIR)/$(BINARY_NAME)
	@chmod +x $(INSTALL_BIN_DIR)/$(BINARY_NAME)
	@echo "Installed binary to $(INSTALL_BIN_DIR)/$(BINARY_NAME)"
	@echo "Installation complete!"

## uninstall: Remove picoclaw from system
uninstall:
	@echo "Uninstalling $(BINARY_NAME)..."
	@rm -f $(INSTALL_BIN_DIR)/$(BINARY_NAME)
	@echo "Removed binary from $(INSTALL_BIN_DIR)/$(BINARY_NAME)"
	@echo "Note: Only the executable file has been deleted."
	@echo "If you need to delete all configurations, run 'make uninstall-all'"

## uninstall-all: Remove picoclaw and all data
uninstall-all:
	@echo "Removing workspace..."
	@rm -rf $(PICOCLAW_HOME)
	@echo "Removed workspace: $(PICOCLAW_HOME)"
	@echo "Complete uninstallation done!"

## clean: Remove build artifacts
clean:
	@echo "Cleaning build artifacts..."
	cargo clean
	@echo "Clean complete"

## fmt: Format Rust code
fmt:
	cargo fmt

## check: Check code without building
check:
	cargo check

## clippy: Run clippy linter
clippy:
	cargo clippy -- -D warnings

## test: Run tests
test:
	cargo test

## run: Build and run picoclaw
run: build
	@$(BUILD_DIR)/$(BINARY_NAME) $(ARGS)

## bench: Run benchmarks
bench:
	cargo bench

## doc: Generate documentation
doc:
	cargo doc --no-deps --open

## deps: Update dependencies
deps:
	cargo update
	cargo outdated 2>/dev/null || echo "Install cargo-outdated: cargo install cargo-outdated"

## audit: Check for security vulnerabilities
audit:
	cargo audit 2>/dev/null || echo "Install cargo-audit: cargo install cargo-audit"

## size: Show binary size
size: build
	@echo "Binary size:"
	@ls -lh $(BUILD_DIR)/$(BINARY_NAME)
	@echo ""
	@echo "Detailed size breakdown:"
	@size $(BUILD_DIR)/$(BINARY_NAME) 2>/dev/null || echo "Install 'size' tool for detailed breakdown"

## strip: Strip debug symbols from binary
strip: build
	@echo "Stripping debug symbols..."
	strip $(BUILD_DIR)/$(BINARY_NAME)
	@echo "Stripped binary size:"
	@ls -lh $(BUILD_DIR)/$(BINARY_NAME)

## upx: Compress binary with UPX (requires upx installed)
upx: build
	@echo "Compressing with UPX..."
	upx --best $(BUILD_DIR)/$(BINARY_NAME)
	@echo "Compressed binary size:"
	@ls -lh $(BUILD_DIR)/$(BINARY_NAME)

## help: Show this help message
help:
	@echo "picoclaw Makefile"
	@echo ""
	@echo "Usage:"
	@echo "  make [target]"
	@echo ""
	@echo "Targets:"
	@grep -E '^## ' $(MAKEFILE_LIST) | sed 's/## /  /'
	@echo ""
	@echo "Examples:"
	@echo "  make build              # Build release binary"
	@echo "  make install            # Install to ~/.local/bin"
	@echo "  make uninstall          # Remove from ~/.local/bin"
	@echo "  make test               # Run tests"
	@echo "  make fmt                # Format code"
	@echo ""
	@echo "Environment Variables:"
	@echo "  INSTALL_PREFIX          # Installation prefix (default: ~/.local)"
	@echo "  WORKSPACE_DIR           # Workspace directory (default: ~/.picoclaw/workspace)"
	@echo "  VERSION                 # Version string (default: git describe)"
	@echo ""
	@echo "Current Configuration:"
	@echo "  Platform: $(PLATFORM)/$(ARCH)"
	@echo "  Install Prefix: $(INSTALL_PREFIX)"
	@echo "  Workspace: $(WORKSPACE_DIR)"
