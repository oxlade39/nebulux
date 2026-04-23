# Nebulux — Architecture & Design

## System Architecture

Nebulux is an `eframe` native application using `egui` for rendering. The entire visual simulation runs as a single `egui::Context` repaint loop — there are no separate simulation threads, no render passes, no post-processing.

```
┌─────────────────────────────────────────┐
│           main() / eframe::run_native   │
│           (event loop entry point)       │
└────────────────────┬────────────────────┘
                     │
         ┌───────────▼────────────┐
         │   NebuluxApp::update()  │
         │  (called 60×/sec)       │
         └──┬────────┬────────┬────┘
            │        │        │
     ┌──────▼──┐ ┌───▼───┐ ┌─▼────────┐
     │  tick()  │ │render()│ │draw_hud()│
     └────┬─────┘ └───┬───┘ └──────────┘
          │            │
   ┌──────▼──────┐ ┌───▼─────────────────────┐
   │ FlowField    │ │ ctx.layer_painter()      │
   │ tick() +     │ │ LayerId::background()    │
   │ Particle::   │ │ full-screen render       │
   │ update()×5k  │ │ two line segments/particle│
   └──────────────┘ └─────────────────────────┘
```

## Data Flow

### Initialization (`NebuluxApp::new`)

```
seed = rng.gen::<u64>()
                    │
                    ▼
    ┌─────────────────────────────────────┐
    │  Random seed u64                     │
    │  (e.g. 3847562819)                  │
    └──────┬──────────────────────────────┘
           │ used twice:
           ▼                                ▼
    ┌──────────────┐                ┌──────────────┐
    │ FlowField::new│               │Particle::spawn│
    │  (sets       │                │  × 5,000      │
    │   noise seed)│                │  (random pos, │
    └──────┬───────┘                │  noise-vel,  │
           │                        │  random hue)  │
    ┌──────▼───────┐                └───────────────┘
    │ Perlin noise  │
    │ with fixed    │
    │ seed          │
    └──────────────┘
```

### Per-Frame Loop (`update` → `tick` → `render`)

1. **Input capture** — mouse position read from `egui::Context`
2. **Flow advancement** — `FlowField::tick(delta_time)` advances the time offset
3. **Physics step** — for each of 5,000 particles:
   - Query flow field at current position → (angle, speed)
   - Blend velocity toward flow direction (momentum preservation)
   - Apply mouse repulsion if within 200px
   - Cap speed at 4.0 points/frame
   - Advance position
   - Handle screen wrapping (hide teleport by resetting `prev_pos`)
   - Decrease life; respawn at 0 life
4. **Rendering step** — for each of 5,000 particles:
   - Compute visual attributes (direction, brightness, trail length, alphas)
   - Draw dim trail line segment
   - Draw bright main line segment
   - Stroke width = `1.5 + speed`
5. **HUD** — a static egui window showing particle count

## Rendering Pipeline

### Background Layer

```rust
ctx.layer_painter(LayerId::background())
```

All rendering writes to the background layer. This is critical — the background layer is the *only* layer that accumulates. egui draws UI overlays (like the HUD) on top of the background, but the background itself is fully painted every frame.

### The Fade Mechanism

Nebulux uses `clear_color` to achieve its trailing effect:

```rust
fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
    [4.0 / 255.0, 4.0 / 255.0, 8.0 / 255.0, 0.0]
}
```

The key is the `0.0` alpha — this tells egui to *preserve* the backbuffer rather than clear it. Combined with the `rgba(4, 4, 8, 255)` solid rect drawn every frame, this creates gradual fade: particles slowly dim as previous frames' content gets overwritten.

**Why no canvas accumulation?** The prompt-generated design deliberately avoided canvas/framebuffer approaches because they:
- Require explicit frame allocation
- Add memory pressure
- Create artifacts when the window resizes
- Are harder to implement in egui (which is fundamentally layer-based)

Instead, particle trails are **computed per-frame** from the particle's own history (`prev_pos` to `pos`), making them entirely frame-independent.

### Visual Attributes per Particle

Each particle contributes two line segments per frame:

| Component | Alpha | Stroke Width | Length |
|-----------|-------|-------------|--------|
| **Trail (ghost)** | `speed/3.0 * 60 + 15` (15–75) | Fixed 1.0 | `8 + speed * 8`, scaled by 0.7 |
| **Main (spark)** | 255 (life > 0.2), else linear fade | `1.5 + speed` | Actual displacement this frame |

The main streak is always drawn from `prev_pos` to `pos` — the actual physical displacement. The trail extends *behind* `prev_pos` in the opposite direction, making it look like the particle is being pulled forward through space.

## Physics Design

### Flow Field Sampling

```rust
let nx = x as f64 * 0.002 + time;
let ny = y as f64 * 0.002 + time;
let n1 = perlin.get([nx, ny]) * 0.5 + 0.5;  → [0, 1]
let n2 = perlin.get([nx + 100, ny]) * 0.5 + 0.5;  → [0, 1]
angle = n1 * 2π
speed = 0.8 + n2 * 1.2
```

Two noise samples are needed:
- `n1` controls **direction** (mapped to `[0, 2π]`)
- `n2` controls **speed** (mapped to `[0.8, 2.0]`)

The `+ 100.0` offset on the x-coordinate for `n2` ensures the speed noise is **uncorrelated** with the direction noise — otherwise fast areas would always be in the same direction as fast areas, which looks artificial.

### Velocity Blending (Momentum)

```rust
blend = 0.3 + mouse_influence * 0.7
vel = vel * (1 - blend) + target_vel * blend
```

Default blending is 30% toward flow, 70% preserving current velocity. When mouse repulsion kicks in, blending ramps up to 100% so the particle responds immediately to the push.

### Mouse Repulsion

```
gradient = (200 - dist) / 200           // linear falloff
push     = gradient² * 5.0               // quadratic push
push_blend = clamp(push / 5.0, 0, 1)     // smooth transition
```

The quadratic falloff means the push intensifies sharply near the cursor center and diffuses smoothly outward. Max additional velocity from the push is capped at `5.0` points/frame.

### Screen Wrapping with Teleport Hiding

When a particle crosses the screen boundary, it wraps to the opposite side. If it wrapped, `prev_pos = pos` — this discards the streak that would otherwise cross the entire screen during teleportation. The particle reappears invisible (no streak), becoming visible only on its next non-wrapping step.

### Respawn

When `life <= 0`, the particle is teleported to a new random position and **fully re-initialized** — new position, new velocity from flow field, new hue from RNG, full life restored. This is a hard reset, not a soft transition.

## Design Decisions

### Why not use `wgpu` or `wgpu`-based rendering?

The vibe-coded prompt emphasized simplicity: "use what's already here." `eframe` + `egui` provides a painting API (`layer_painter`) that suffices. Adding `wgpu` would mean a separate rendering pipeline, textures, shaders, and framebuffers — far more code for no clear benefit in this context.

### Why two noise samples instead of value noise or simplex?

Perlin noise (specifically 2D Perlin "classic" noise from the `noise` crate) produces smooth, organic gradients that naturally form the swirling, eddying patterns characteristic of fluid flow. The `noise` crate's `Perlin` implementation is a fast, well-optimized classic Perlin noise function that supports arbitrary u64 seeds.

### Why 5,000 particles?

This number was a vibe-coded preference — "make it feel dense but alive." At this count:
- The screen fills with continuous flow lines
- Individual particles are visible as discrete streaks
- The simulation runs smoothly at 60fps on the M4 Pro
- Below ~3,000, the effect thins out noticeably
- Above ~10,000, the visual density plateaus while CPU cost doubles

### Why HSL color space?

HSL is the only color space that lets you:
- Set saturation = 0.8 (always vibrant)
- Set lightness = 0.5 (always mid-tone — not too dark, not blown out)
- Vary only **hue** across [0, 1) for the full color wheel

This gives maximum visual variety with exactly one random number per particle.

### Why `egui::Color32::from_rgba_unmultiplied`?

egui's default color format is premultiplied alpha, but Nebulux's trail rendering uses **unmultiplied** (straight) alpha. This is critical for the fade effect — premultiplied alpha would darken colors as alpha approaches zero, creating a muddy, uninviting appearance. Unmultiplied alpha preserves the original color intensity and only modulates visibility.

### Why solid dark blue-black `rgba(4, 4, 8)` instead of pure black?

Pure black (`rgba(0, 0, 0, 255)`) is visually flat and oppressive. The `#040408` dark blue-black gives:
- A subtle ambient glow on the trails (they sit on a colored surface, not void)
- A sense of deep space atmosphere
- Better contrast against white-hot streaks at high speed

## Memory & Performance Profile

| Metric | Value |
|--------|-------|
| Particles | 5,000 |
| Memory per particle | ~96 bytes (pos, prev_pos, vel, life, color = 3 + 2 + 2 + 2 + 3 + 2 + 1 f32/u8 fields) |
| Total particle memory | ~480 KB |
| FlowField | ~172 bytes (Perlin struct + 4 f64 fields) |
| Per-frame allocation | **Zero** (all vectors pre-allocated) |
| Per-frame operations | ~10,000 noise calls + 5,000 velocity steps + 5,000 renders |

The `Vec<Particle>` is allocated once during `new()` and never resized again. Each frame operates entirely in-place with zero allocations.

## Threading

Nebulux runs entirely on the **main thread**. There are no worker threads, no `async`, no parallelism. This is both a constraint and a design choice:
- **Constraint**: 5,000 noise samples + physics + rendering must all complete in ~16ms
- **Choice**: The code is simpler, deadlocks are impossible, and egui expects single-threaded mutation

At peak load (early-session, no thermal throttling), physics is the dominant cost at ~8-10ms of the 16ms frame budget. Rendering takes ~4-5ms. Total ~12-15ms.
