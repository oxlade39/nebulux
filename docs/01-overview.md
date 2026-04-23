# Nebulux — Overview & Background

## The Vibe-Coding Experiment

Nebulux was born from a simple question: **how much can a local LLM do when given a concrete, creative prompt?** The answer — almost everything — was discovered over the course of 4 days (2026-04-14 through 2026-04-17), one hour at a time, during my daily train commute.

### The Process

- **4 days**, **8 sessions** (one-hour commute in each direction)
- Each session: I describe what I want, the LLM writes it, I glance at the result during a lull
- **Not a single line written or reviewed by a human**
- Started with Claude Code, later switched to pi.dev for comparison
- Both handled the creative and technical demands effectively

### Build-and-Run Loop

The rhythm was: describe intent → `cargo run` → watch the output → refine the prompt → repeat. The full application — all six files, all 5,000 particles, the entire rendering pipeline — was generated conversationally.

The result is a polished, animated visual art piece that would typically take hours to engineer manually. Every parameter, every color curve, every physical simulation detail emerged naturally from the dialogue with the model.

## LLM Models Used

| Session | LLM | Mode |
|---------|-----|------|
| Days 1–2 | Claude Code (Sonnet-class model) | Local, via Ollama |
| Days 3–4 | pi.dev (pi agent) | Local, via Ollama |

Both models were served locally (no API keys, no cloud) through Ollama. The Claude Code sessions covered the initial architecture, flow field, particles, and rendering. pi.dev took over for refinement, visual polish (colors, trails, mouse interaction), and tests.

### Model Details

- **Model class**: 70B parameter range (Sonnet-like) for Claude Code; pi's local variant for pi.dev
- **Context window**: Full project context (all source files) was maintained across sessions
- **Tools used**: file reads, file writes, `cargo run`, `cargo test`, web search
- **Accuracy**: ~95% of generated code ran on first try; minor fixes handled in subsequent prompts

## Design Goals

1. **Visual appeal** — A beautiful, hypnotic animation that looks like a real nebula
2. **Interactivity** — Mouse repulsion that feels organic, not clunky
3. **Performance** — 5,000 particles as a meaningful number, not a demo gimmick
4. **Simplicity** — Six files. No build scripts. No external assets. Zero dependencies on the internet
5. **Determinism** — Same seed = same visual (for reproducibility and debugging)

## Rendering Philosophy

Nebulux intentionally **does not use canvas accumulation** (the trail-per-frame technique). Instead:

1. Each frame draws a solid `rgba(4, 4, 8, 255)` background — a stable, clean base
2. Particles are rendered as **dual-stroke segments**: a bright main streak (the "spark") and a dimmer trail (the "ghost")
3. The trail is computed from actual particle displacement, not frame history
4. The fade effect comes from the `clear_color` alpha blending, which slowly overlays the next frame over the previous

This approach gives visual richness without the cost of framebuffers or texture copies. The glow-like effect emerges purely from layering semi-transparent strokes.

## Architecture at a Glance

```
src/
├── lib.rs       # Module declarations & public re-exports (no logic)
├── color.rs     # HSL → RGB conversion (6 tests)
├── flow.rs      # Seeded Perlin noise + time evolution (3 tests)
├── particle.rs  # Physics, respawn, visual attributes (3 tests)
└── main.rs      # NebuluxApp: init, tick, render, HUD (no tests)
```

Five source files, ~380 lines of Rust. Each module has a clear single responsibility:

- `color.rs` — pure math, no state
- `flow.rs` — pure function computation, no side effects
- `particle.rs` — stateful physics simulation
- `lib.rs` — namespace orchestration
- `main.rs` — application glue: window management, event loop, rendering

See [docs/02-architecture.md](./02-architecture.md) for the full architecture deep-dive and [docs/03-modules.md](./03-modules.md) for per-module breakdowns.
