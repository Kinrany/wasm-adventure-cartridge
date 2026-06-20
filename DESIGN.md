# Design Notes

## Certainties

### Module Scope
- The WASM module is responsible for all state tracking (variables, flags, inventory, etc.)
- We only need to handle input-output between the host and the module
- Module contents are opaque—no requirement to parse or inspect them

### Game Loop
- The host interpreter owns the game loop, not the adventure module
- The module provides an interface that the host calls to drive gameplay

### File Format
- Start with a single raw `.wasm` file with a custom extension (not v1)
- Future: support archives (e.g., wasm + metadata + assets) with `main.wasm` inside
- No v1 support for: save/load functionality, multi-file packaging

### Non-Goals
- Converting from our format to other formats (one-way only: into WASM)

## Open Questions
- What is the ABI/interface between host and module? (init, get_state, choose, render, etc.)
- How is "choice" represented? (numeric IDs, indices, structured data?)
- What data types flow across the host-module boundary?
