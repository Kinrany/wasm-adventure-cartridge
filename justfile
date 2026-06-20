# WASM Text Adventure Engine - Build Tasks

# Build console-wit bindings (host)
build-console-wit:
    cargo build -p console-wit

# Build cartridge to core WASM module
build-cartridge-core:
    cargo build -p cartridge --target wasm32-unknown-unknown

# Embed WIT metadata into core module
embed-wit: build-cartridge-core
    wasm-tools component embed cartridge.wit \
        target/wasm32-unknown-unknown/debug/cartridge.wasm \
        -o cartridge-embedded.wasm

# Convert embedded module to component
build-cartridge-component: embed-wit
    wasm-tools component new cartridge-embedded.wasm -o cartridge.wasm

# Build console runtime
build-console: build-console-wit
    cargo build -p console

# Full build: cartridge component + console
build: build-cartridge-component build-console

# Run the game (requires build to have run first)
run: build
    cargo run -p console

# Clean all artifacts
clean:
    cargo clean
    rm -f cartridge.wasm cartridge-embedded.wasm

# Watch for changes and rebuild (requires cargo-watch)
watch:
    cargo watch -x 'just build'

# Show all available tasks
help:
    @just --list
