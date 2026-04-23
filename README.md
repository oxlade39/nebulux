# Nebulux

**A Perlin noise flow field rendered with 5,000 particles in a native desktop window.**

Nebulux visualizes an organic, ever-evolving nebula-like effect: thousands of luminous particles trail through a continuously shifting noise-driven flow field. Move your mouse to push particles away — a gentle gravitational repulsion with quadratic falloff.

> Built entirely by **vibe coding** over the course of 4 days, during one-hour train commutes in each direction, using local LLMs (Claude Code, later pi.dev) to write every line. No human wrote or even reviewed a single line of code.

![Nebulux in action](screenshot.png)

## Quick Start

```bash
cargo run          # Build and launch
cargo build        # Build only
cargo clippy       # Lint
cargo fmt          # Format
cargo test         # Run all 12 unit tests
```

## What You'll See

The window opens at 1280×900 (minimum 600×400) with a solid dark blue-black background. Through it stream 5,000 particles — each a bright streak with a translucent ghost-trail behind it. Hue shifts continuously from frame to frame, speed modulates brightness, and the noise field breathes and warps. It's hypnotic.

## Contents

| Document | Description |
|----------|-------------|
| [Overview](docs/01-overview.md) | Background, vibe-coding story, LLM details, design goals |
| [Architecture](docs/02-architecture.md) | System architecture, rendering pipeline, design patterns |
| [Modules](docs/03-modules.md) | Module-by-module deep dive: `color`, `flow`, `particle`, `main` |
| [Hardware & Performance](docs/04-hardware-performance.md) | Hardware specs, thermal throttling, battery drain, runtime stats |

## Screenshots

_TBD — generate a render and add to `screenshots/`._

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `eframe` | 0.29 | Native window + event loop via egui |
| `egui` | 0.29 | Immediate-mode GUI for rendering |
| `noise` | 0.9 | Seeded Perlin noise (the flow field core) |
| `rand` | 0.8 | `StdRng` with `seed_from_u64` for determinism |

## Tests

There are **12 unit tests** across the three library modules:

- `color` — 6 tests verifying HSL→RGB edge cases (red, green, blue, white, black, grey)
- `flow` — 3 tests checking deterministic output and temporal evolution
- `particle` — 3 tests validating spawn bounds, initial velocity, and visual attribute ranges

Run with `cargo test`. All pass.

## License

MIT

---

_Nebulux was built by AI during my daily commute. The full story is in [docs/01-overview.md](docs/01-overview.md)._
