# Nebulux — Module Reference

## lib.rs — Module Declarations

**Lines**: ~7 | **Purpose**: Namespace orchestration

The file contains only three `pub mod` declarations:

```rust
pub mod color;
pub mod flow;
pub mod particle;
```

No logic, no re-exports. `main.rs` imports via the crate root (`use nebulux::flow::FlowField`), so the library crate name is `nebulux` and mirrors the module names.

## color.rs — HSL → RGB Conversion

**Lines**: ~35 | **Dependencies**: none (pure math)
**Tests**: 6

### Public API

```rust
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [f32; 3]
```

Takes HSL in the convention:
- H ∈ [0, 1) — hue around the color wheel
- S ∈ [0, 1] — saturation (0 = grey, 1 = pure)
- L ∈ [0, 1] — lightness (0 = black, 0.5 = pure, 1 = white)

Returns RGB in [0, 1] range.

### Algorithm

The implementation follows the standard HSL→RGB conversion using the "chroma" formulation:

1. Compute chroma: `C = (1 - |2L - 1|) * S`
2. Compute midpoint: `m = L - C/2`
3. Compute a helper variable `q` and `p`:
   - `q = L * (1 + S)` if `L < 0.5`, else `L + S - L*S`
   - `p = 2L - q`
4. Compute each channel by rotating hue by ±60°:
   - R uses `h + 1/3`, G uses `h`, B uses `h - 1/3`
5. Each channel goes through `hue_to_rgb`, which maps the rotated hue through five linear segments

### Tests

| Test | Input | Expected | Purpose |
|------|-------|----------|---------|
| `hsl_to_rgb_red` | (0.0, 1.0, 0.5) | (1, 0, 0) | Pure red |
| `hsl_to_rgb_green` | (1/3, 1.0, 0.5) | (0, 1, 0) | Pure green |
| `hsl_to_rgb_blue` | (2/3, 1.0, 0.5) | (0, 0, 1) | Pure blue |
| `hsl_to_rgb_white` | (0.0, 0.0, 1.0) | (1, 1, 1) | White (zero saturation) |
| `hsl_to_rgb_black` | (0.0, 0.0, 0.0) | (0, 0, 0) | Black (zero saturation) |
| `hsl_to_rgb_grey` | (0.0, 0.0, 0.5) | (0.5, 0.5, 0.5) | Neutral grey |

All tests use `1e-6` tolerance with `.abs()` comparisons.

## flow.rs — Seeded Perlin Noise Flow Field

**Lines**: ~38 | **Dependencies**: `noise::NoiseFn` trait, `noise::Perlin`
**Tests**: 3

### Public API

```rust
pub struct FlowField { noise: Perlin, scale: f64, time_scale: f64, time: f64 }

impl FlowField {
    pub fn new(seed: u64) -> Self
    pub fn tick(&mut self, delta: f64)
    pub fn sample(&self, x: f32, y: f32) -> (f64, f64)
}
```

### Structure

| Field | Type | Value | Role |
|-------|------|-------|------|
| `noise` | `Perlin` | seeded from `seed as u32` | Noise generation core |
| `scale` | `f64` | `0.002` | Spatial resolution (lower = larger, slower features) |
| `time_scale` | `f64` | `0.1` | Speed multiplier for time offset |
| `time` | `f64` | starts at 0 | Accumulated time offset |

### Noise Sampling Details

`FlowField::sample(x, y)` maps screen coordinates to noise space and returns `(angle, speed)`:

```
noise_x = x * 0.002 + time
noise_y = y * 0.002 + time
n1 = perlin.get([noise_x, noise_y])
n2 = perlin.get([noise_x + 100, noise_y])
```

Two samples are needed because Perlin noise returns values in `[-1, 1]`. Both are normalized to `[0, 1]`:
- `n1 * 0.5 + 0.5` → direction (mapped to angle)
- `n2 * 0.5 + 0.5` → speed multiplier

The `+ 100.0` x-offset for `n2` is critical — Perlin noise has strong correlations at small offsets (up to ~0.01 at the 0.002 scale). A shift of 100.0 in noise space fully decorrelates the two samples.

### Time Evolution

```rust
let delta = 1.0 / 60.0  // 60fps frame delta
self.time += delta * 0.1  // advances by ~0.00167 per frame
```

The `time_scale` of 0.1 means it takes 60 frames = 1 second of wall-clock time to advance the field by `1.0` in noise space. With a `scale` of `0.002`, noise-space position `1.0` corresponds to `500.0` screen pixels. So the flow field completes one full spatial cycle across the 1280px width in roughly `(500 / 1280) * 60` ≈ **23 seconds**.

### Tests

| Test | What it checks |
|------|---------------|
| `flow_field_returns_valid_angle_and_speed` | Angle in [0, 2π], speed positive and < 3 |
| `flow_field_evolves_with_time` | Different time → different samples (t=0 vs t=60) |
| `flow_field_is_deterministic_for_same_seed` | Same seed → identical samples |

## particle.rs — Particle Physics & Rendering

**Lines**: ~200 | **Dependencies**: `rand`, `crate::color`, `crate::flow`
**Tests**: 3

The largest module. Contains `Particle` (stateful physics), `ParticleParams` (configuration), and `visual_attributes` (rendering data).

### Particle Structure

```rust
pub struct Particle {
    pub pos:      [f32; 2],   // current screen position
    pub prev_pos: [f32; 2],   // previous position (for streak direction)
    pub vel:      [f32; 2],   // velocity in points/frame
    pub life:     f32,        // [0, 1] — 1 = fully alive, 0 = dead
    pub color:    [f32; 3],   // base RGB in [0, 1]
}
```

Note: `color` is RGB in [0, 1] (not HSL) — it's the *output* of `hsl_to_rgb` at spawn time and is never reconverted.

### ParticleParams

```rust
pub struct ParticleParams {
    pub fade_rate:    f32,   // 0.002 — loses 0.2% life per frame
    pub repel_radius: f32,   // 200.0 — mouse repulsion range in px
}
```

At 60fps, a particle lives `1.0 / 0.002 = 500` frames ≈ **8.3 seconds** before respawning. This creates dense, overlapping flow streams — old particles fade out gradually, new ones immediately fill gaps.

### Particle::spawn

1. Random position within screen bounds: `rng.gen_range(0.0..screen_size)`
2. `prev_pos = pos` (no streak on spawn)
3. Query flow field at position → (angle, speed)
4. `vel = [cos(angle) * speed, sin(angle) * speed] * 0.5` (50% of flow speed as initial velocity)
5. Random hue → `hsl_to_rgb(hue, 0.8, 0.5)`
6. `life = 1.0`

### Particle::update — Full Algorithm

```
1. prev_pos = pos                                       // save for streak

2. (angle, speed) = flow.sample(pos)                    // query flow
3. target_vel = [cos(angle)*speed, sin(angle)*speed]*0.5

4. mouse_influence = min_dist_to_mouse / repel_radius   // [0, 1]
5. blend = 0.3 + mouse_influence * 0.7                  // velocity blending
6. vel = vel*(1-blend) + target_vel*blend               // momentum preserve

7. if dist_to_mouse < repel_radius:                     // mouse repulsion
     gradient = (200 - dist) / 200
     push     = gradient² * 5.0
     push_blend = min(push/5, 1)
     vel += normalize(mouse_to_particle) * push * push_blend

8. speed = |vel|
   if speed > 4.0: vel *= 4.0/speed                     // velocity cap

9. pos += vel                                            // advance

10. wrap = false
    if pos.x < 0: pos.x += width; wrap = true
    if pos.x > width: pos.x -= width; wrap = true
    if pos.y < 0: pos.y += height; wrap = true
    if pos.y > height: pos.y -= height; wrap = true

11. if wrap: prev_pos = pos                              // hide teleport

12. life -= fade_rate
    if life <= 0:                                        // respawn
        respawn at random position
        full re-initialize (vel, prev_pos, life, color)
```

### Particle::visual_attributes — Full Algorithm

Returns a tuple of 9 values used by `main.rs` for rendering:

```rust
(
    trail_start:   [f32; 2],   // start of the ghost trail
    trail_end:     [f32; 2],   // always at prev_pos
    trail_alpha:   u8,          // 15 to 75
    main_start:    [f32; 2],   // always at prev_pos
    main_end:      [f32; 2],   // always at pos (actual displacement)
    col:           [u8; 3],     // RGB in [0, 255]
    main_alpha:    u8,          // 0-255 (fade in last 20% of life)
    stroke_width:  f32,         // 1.5 + speed
)
```

#### Trail Length

```
trail_length = (8.0 + speed * 8.0) * 0.7
```

Base trail is 8px, extending by 8px per 1.0 speed units, scaled by 0.7. At max speed (4.0), that's `(8 + 32) * 0.7 = 28px`. At zero speed, it's `5.6px`.

#### Color Brightness Blending

```
brightness = min(speed / 3.0, 1.0)
r = base_r * (1 - brightness) + 255 * brightness
g = base_g * (1 - brightness) + 255 * brightness
b = base_b * (1 - brightness) + 255 * brightness
```

This interpolates from the particle's base HSL-derived color toward pure white (255, 255, 255) as speed increases. At `speed = 0`: fully base color. At `speed ≥ 3.0`: pure white hot. This creates the "glow" effect without any bloom or post-processing.

#### Trail Alpha

```
trail_alpha = min(speed / 3.0, 1.0) * 60 + 15
```

At speed 0: alpha = 15 (barely visible). At speed ≥ 3: alpha = 75 (noticeably visible). The range [15, 75] is deliberately dim so the trail never overpowers the main streak.

### Tests

| Test | What it checks |
|------|---------------|
| `particle_spawned_at_edge_is_valid` | `spawn` places particle within screen bounds with `life = 1.0` |
| `particle_spawn_has_non_zero_speed` | `spawn` gives non-zero initial velocity |
| `particle_visual_attributes_produce_valid_range` | All returned RGB values and alpha are in [0, 255] |

## main.rs — Application Entry Point

**Lines**: ~100 | **Dependencies**: `eframe`, `egui`, `nebulux::*`, `rand`
**Tests**: none

`main.rs` is the application glue. It contains:

- `NebuluxApp` struct — holds all mutable state (particles, flow field, rng, mouse position)
- `NebuluxApp::new` — initializes everything with two-seed determinism (rng seed → flow seed)
- `NebuluxApp::tick` — physics: advances flow field, updates all particles
- `NebuluxApp::render` — visual: paints background, draws all particle streaks
- `NebuluxApp::draw_hud` — static egui info window
- `eframe::App` trait impl — ties everything into the egui event loop
- `main()` — window creation and `eframe::run_native` call

### Window Configuration

```rust
eframe::NativeOptions {
    viewport: egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 900.0])
        .with_min_inner_size([600.0, 400.0])
        .with_decorations(true),
    ..Default::default()
}
```

- Standard title bar (decorations = true)
- 16:9-ish default window
- Resizable down to 3:2 minimum
- Run at whatever the screen's refresh rate is (typically 60Hz)

### The `ctx.request_repaint()` Pattern

At the end of every `update` call, `ctx.request_repaint()` is invoked. This tells egui to call `update` again immediately, creating a tight game loop. At 60fps, this results in `update` being called roughly every 16.67ms.

### Rendering Loop Summary

```
for p in particles {
    draw dim trail line (prev_pos - trail_start → prev_pos)
    draw bright   streak line (prev_pos → current pos)
}
ctx.request_repaint();  // infinite loop
```

The `ctx.request_repaint()` at the end of `update` is what makes this an infinite rendering loop. Without it, the window would render once and stop.
