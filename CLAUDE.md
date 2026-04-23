# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project
**Nebulux** — single-file desktop app (`src/main.rs`, ~180 lines) rendering a Perlin noise flow field with 5,000 particles in a native window.

## Commands
- `cargo run` — build and run
- `cargo build` — build
- `cargo clippy` — lint
- `cargo fmt` — format

## Architecture
Split into 6 modules:

- `src/lib.rs` — module declarations and public re-exports
- `src/color.rs` — HSL→RGB conversion (`hsl_to_rgb`, `hue_to_rgb`)
- `src/flow.rs` — `FlowField` struct wrapping seeded Perlin noise; produces (angle, speed) per screen coordinate
- `src/particle.rs` — `Particle` struct (pos, prev_pos, vel, life, color) + `ParticleParams`; physics update and visual attributes
- `src/main.rs` — `NebuluxApp` (holds particles, FlowField, rng, mouse), implements `eframe::App`; `main()` with 1280x900 window
- Entry `cargo run` launches native window

Key rendering approach: `ctx.layer_painter(LayerId::background)` for full-screen rendering, streak-based flow visualization (velocity-aligned line segments), fading trails via low-alpha filled rect, mouse repulsion with quadratic falloff (200px radius).

## Notes
- 12 unit tests across `color`, `flow`, and `particle` modules
- 4 direct dependencies: eframe 0.29, egui 0.29, noise 0.9, rand 0.8
- The `noise` crate's `NoiseFn` trait is used with `f64` arrays (cast from f32)
- Flow field time offset applied symmetrically to both x and y coordinates
- Particles store `prev_pos` for streak direction computation
- `Particle::spawn` and `Particle::update` both use flow field for initial velocity
