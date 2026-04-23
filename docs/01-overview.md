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
| **All sessions** | **Qwen 3.6 35B** | **Local, via Ollama** |

The underlying model for all LLM inference was **Qwen 3.6 35B**, served locally via Ollama. Claude Code and pi.dev acted as the reasoning / prompting layer — they structured my input and parsed the model's output — but the actual generation was done by Qwen 3.6 35B running entirely on-device. No API keys, no cloud calls. Just a 23 GB GGUF sitting in `/Library/Application Support/ollama/models/`.

### Qwen 3.6 35B — Spec Sheet

| Property | Value |
|-----|-----|
| Model class | Qwen 3.6, Mixture of Experts (MoE) |
| Total parameters | 35 billion |
| Active parameters (per forward pass) | ~7 billion (1/5th active) |
| Context window | 131,072 tokens |
| Quantisation | Q4_K_M (4-bit quantised, GGUF format) |
| Model size on disk | 23 GB |
| Serving layer | Ollama (v0.x) |
| Hardware on which it ran | Apple M4 Pro, 48 GB unified memory |
| Framework | llama.cpp backend via `libollama` |

### What matters for vibe-coding

- **Active parameter count (~7B)** is surprisingly capable for code generation — in the ballpark of a mid-range open-weight model like Llama 3.1 8B, with the added benefit of MoE attention to specialized expert sub-networks.
- **131K context** meant I could maintain the full project (all source files, docs, Cargo.toml, CLAUDE.md) in context simultaneously. The model never forgot earlier prompts or file contents.
- **GGUF Q4_K_M quantisation** gave us ~4-bit weight precision. The quality loss vs full precision is negligible for Rust code generation — control flow, type signatures, and algorithms stayed sharp.
- **Ollama's HTTP API** meant Claude Code / pi.dev could stream prompts and receive responses at ~2–4 seconds per chunk. No waiting for API rate limits, no token costs, no egress.
- **48 GB unified memory** meant the 23 GB model shared memory with Rust toolchain, Ollama server, browser, and everything else without swapping. The model never thrashed.

### Tools used by the coding layer

| Tool | Purpose |
|------|-----|
| File reads / writes | Core mechanism — every line of Nebulux passed through here |
| `cargo run` | Verify output, iterate on visual details |
| `cargo test` | Validate color math, physics bounds, determinism |
| `cargo clippy` | Catch API misuse and idiomatic issues |
| `cargo fmt` | Enforce consistent formatting |
| Bash (ls, find, sysctl) | Explore project state, gather hardware specs, check model |

Both Claude Code and pi.dev orchestrated the same toolset — the difference was in reasoning depth, not capabilities.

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
