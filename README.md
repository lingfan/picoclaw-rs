# PicoClaw-RS 🦞

[![Rust](https://img.shields.io/badge/Rust-1.70+-orange?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Build](https://github.com/sipeed/picoclaw-rs/workflows/CI/badge.svg)](https://github.com/sipeed/picoclaw-rs/actions)

**Ultra-lightweight personal AI assistant written in Rust**

> $10 Hardware · <10MB RAM · 1s Boot · 皮皮虾，我们走！

## Features

- 🪶 **Ultra-Lightweight**: <4MB binary size
- 💰 **Minimal Cost**: Runs on $10 hardware
- ⚡️ **Lightning Fast**: Boot in 1 second
- 🌍 **Cross-Platform**: x86_64, ARM64, RISC-V
- 🤖 **Multi-Provider**: OpenAI, Anthropic, Zhipu, OpenRouter, etc.
- 🔧 **Extensible**: Skill-based system
- 💬 **Multi-Channel**: Telegram support

## Installation

### From Source

```bash
# Clone
git clone https://github.com/sipeed/picoclaw-rs.git
cd picoclaw-rs

# Build
make build

# Install
make install
```

### Using Cargo

```bash
cargo install picoclaw
```

### Using Docker

```bash
docker build -t picoclaw .
docker run -it picoclaw
```

## Quick Start

```bash
# Initialize
picoclaw onboard

# Configure (~/.picoclaw/config.json)
{
  "providers": {
    "openrouter": { "api_key": "your-key" }
  }
}

# Chat
picoclaw agent -m "Hello!"
```

## Commands

| Command | Description |
|---------|-------------|
| `onboard` | Initialize configuration |
| `agent -m "..."` | Chat with AI |
| `agent` | Interactive mode |
| `gateway` | Start gateway service |
| `status` | Show status |
| `cron list` | List scheduled jobs |
| `skills list` | List skills |

## Build

```bash
make build        # Release build
make debug        # Debug build
make test         # Run tests
make lint         # Format + clippy
make install      # Install to ~/.local/bin
```

## Cross-Compilation

```bash
# Install cross
cargo install cross

# Build for ARM64
cross build --target aarch64-unknown-linux-gnu

# Build for RISC-V
cross build --target riscv64gc-unknown-linux-gnu
```

## Configuration

Environment variables:

```bash
PICOCLAW_OPENROUTER_API_KEY=sk-...
PICOCLAW_ZHIPU_API_KEY=...
PICOCLAW_TELEGRAM_TOKEN=...
```

## Project Structure

```
picoclaw-rs/
├── Cargo.toml
├── Makefile
├── Dockerfile
├── src/
│   ├── main.rs
│   ├── config/
│   ├── providers/
│   ├── tools/
│   ├── agent/
│   ├── bus/
│   ├── channels/
│   ├── skills/
│   └── cron/
└── templates/
```

## License

MIT License

## Acknowledgments

- Inspired by [nanobot](https://github.com/HKUDS/nanobot)
- Original [PicoClaw](https://github.com/sipeed/picoclaw) in Go
