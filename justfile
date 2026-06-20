# WASM Text Adventure Engine - Build Tasks

# Build console-wit bindings (host)
build-console-wit:
    cargo build -p wasm-adventure-console-wit

# Build console runtime
build-console: build-console-wit
    cargo build -p wasm-adventure-console

# Build cartridge to core WASM module
build-cartridge:
    cargo build -p wasm-adventure-cartridge --target wasm32-unknown-unknown \
        && wasm-tools component embed cartridge.wit \
            target/wasm32-unknown-unknown/debug/cartridge.wasm \
            -o target/wasm32-unknown-unknown/debug/cartridge-embedded.wasm \
        && wasm-tools component new \
            target/wasm32-unknown-unknown/debug/cartridge-embedded.wasm \
            -o target/wasm32-unknown-unknown/debug/cartridge-component.wasm

# Full build: cartridge component + console
build: build-console build-cartridge

# Run the game (requires build to have run first)
run: build
    #!/usr/bin/env sh
    cargo run -p wasm-adventure-console \
        target/wasm32-unknown-unknown/debug/cartridge-component.wasm \
        < /dev/stdin

# Show all available tasks
help:
    @just --list
