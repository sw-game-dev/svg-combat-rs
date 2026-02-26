# SVG Combat

A browser-based combat game built with Rust, WebAssembly, and SVG rendering. This project demonstrates a simple game architecture using wasm-bindgen and raw web-sys APIs without heavy frameworks.

## Live Demo

**[Try it online](https://sw-game-dev.github.io/svg-combat-rs/)**

![SVG Combat Screenshot](images/svg-combat-screenshot.png)

## Features

- **Pure SVG rendering** - All graphics rendered using SVG elements
- **WebAssembly** - Game logic runs in Rust compiled to WASM
- **Mouse input** - Click enemies to attack them
- **Keyboard input** - WASD or arrow keys to move the player
- **Health bars** - Visual health display for all entities
- **Enemy AI** - Enemies pursue and attack the player
- **Simple architecture** - No Yew, no Trunk, just wasm-pack

## Building

### Prerequisites

- [Rust](https://rustup.rs/) (with wasm32-unknown-unknown target)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)

### Build

```bash
# Build WASM module
./build.sh

# Or manually:
wasm-pack build --target web
```

### Run Locally

```bash
# Serve with any static file server
basic-http-server -a 0.0.0.0:5555

# Or use Python
python3 -m http.server 5555
```

Then open http://localhost:5555

## Project Structure

```
svg-combat-rs/
├── src/                    # Main game application
│   └── lib.rs             # Game logic, entities, rendering
├── crates/
│   ├── core/              # Core types (coords, traits)
│   │   └── src/
│   │       ├── coords.rs  # WorldCoord, TileCoord, HexCoord
│   │       ├── error.rs   # Error types
│   │       ├── traits.rs  # Core traits
│   │       └── types.rs   # Common types
│   └── web-ui/            # SVG rendering system
│       └── src/
│           ├── animation.rs # Animation keyframes
│           ├── input.rs     # Mouse/keyboard handling
│           ├── renderer.rs  # Layer-based rendering
│           └── svg.rs       # SVG element creation
├── index.html             # HTML entry point
├── build.sh               # Build script
└── Cargo.toml             # Workspace configuration
```

## How It Works

### Game Loop

1. **Input** - Mouse and keyboard events handled via web-sys
2. **Update** - Game state updated each frame (enemy AI, damage)
3. **Render** - SVG elements created/updated for each entity

### Entity System

Simple struct-based entities (no ECS) with:
- Position (WorldCoord)
- Health/Max Health
- Attack power
- Movement speed
- Player/Enemy flag

### Rendering

The `Renderer` creates layered SVG groups:
- **Background** - Checkerboard grid
- **Entities** - Player, enemies with health bars
- **UI** - Title, stats, instructions

## Controls

| Input | Action |
|-------|--------|
| W / Arrow Up | Move up |
| S / Arrow Down | Move down |
| A / Arrow Left | Move left |
| D / Arrow Right | Move right |
| Click enemy | Attack enemy |
| Click player | Select player |

## License

MIT
