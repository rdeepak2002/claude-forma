#!/bin/bash

# Get the directory where this script is located
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PLUGIN_ROOT="$(dirname "$SCRIPT_DIR")"

# Detect architecture
ARCH=$(uname -m)

case "$ARCH" in
    arm64|aarch64)
        BINARY="$PLUGIN_ROOT/target/release/claude-forma"
        ;;
    x86_64)
        BINARY="$PLUGIN_ROOT/target/release/claude-forma"
        ;;
    *)
        echo "Unsupported architecture: $ARCH" >&2
        exit 1
        ;;
esac

# Check if binary exists
if [ ! -f "$BINARY" ]; then
    # Try debug build as fallback
    BINARY="$PLUGIN_ROOT/target/debug/claude-forma"
    if [ ! -f "$BINARY" ]; then
        echo "Binary not found. Please build with: cargo build --release" >&2
        exit 1
    fi
fi

# Make sure it's executable
if [ ! -x "$BINARY" ]; then
    chmod +x "$BINARY"
fi

# Execute the binary
exec "$BINARY" "$@"
