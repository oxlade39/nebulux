/// Particle physics simulation.
///
/// Each particle has position, velocity, life, and color. It is advected by a flow field,
/// responds to mouse repulsion, and respawns when its life expires.
use rand::rngs::StdRng;
use rand::Rng;

use crate::color::hsl_to_rgb;
use crate::flow::FlowField;

/// A single particle in the flow field.
#[derive(Clone, Debug)]
pub struct Particle {
    /// Screen position in points.
    pub pos: [f32; 2],
    /// Previous position (used for streak direction).
    pub prev_pos: [f32; 2],
    /// Velocity in points per frame.
    pub vel: [f32; 2],
    /// Life remaining in [0, 1].
    pub life: f32,
    /// Base RGB color (0–1 range).
    pub color: [f32; 3],
}

/// Parameters controlling particle lifetime and respawn behavior.
#[derive(Clone, Debug)]
pub struct ParticleParams {
    /// Fraction of life lost per frame.
    pub fade_rate: f32,
    /// Radius of the mouse repulsion zone.
    pub repel_radius: f32,
}

impl Default for ParticleParams {
    fn default() -> Self {
        Self {
            fade_rate: 0.002,
            repel_radius: 200.0,
        }
    }
}

impl Particle {
    /// Spawn a new particle at a random screen position with an initial velocity from the flow field.
    pub fn spawn(rng: &mut StdRng, flow: &FlowField, screen_size: [f32; 2]) -> Self {
        let pos = [
            rng.gen_range(0.0..screen_size[0]),
            rng.gen_range(0.0..screen_size[1]),
        ];
        let (angle, speed) = flow.sample(pos[0], pos[1]);
        let vel = [
            (angle.cos() as f32 * speed as f32) * 0.5,
            (angle.sin() as f32 * speed as f32) * 0.5,
        ];
        let hue = rng.gen_range(0.0..1.0);
        Self {
            pos,
            prev_pos: pos,
            vel,
            life: 1.0,
            color: hsl_to_rgb(hue, 0.8, 0.5),
        }
    }

    /// Advance this particle by the flow field and apply mouse repulsion.
    pub fn update(
        &mut self,
        flow: &FlowField,
        rng: &mut StdRng,
        params: &ParticleParams,
        mouse_pos: Option<[f32; 2]>,
        screen_size: [f32; 2],
    ) {
        // Save previous position for streak direction
        self.prev_pos = self.pos;

        let (angle, speed) = flow.sample(self.pos[0], self.pos[1]);

        // Compute target velocity from the flow field
        let target_vel = [
            (angle.cos() as f32 * speed as f32) * 0.5,
            (angle.sin() as f32 * speed as f32) * 0.5,
        ];

        // Blend current velocity toward the flow direction to preserve momentum.
        // Near the cursor (in mouse repulsion zone), increase blend so velocity
        // responds to push rather than drifting in the wrong flow direction.
        let mouse_blend = self.mouse_blend_factor(mouse_pos, params.repel_radius);
        let blend = 0.3 + mouse_blend * 0.7;
        self.vel[0] = self.vel[0] * (1.0 - blend) + target_vel[0] * blend;
        self.vel[1] = self.vel[1] * (1.0 - blend) + target_vel[1] * blend;

        // Mouse repulsion (quadratic falloff, smooth blend)
        if let Some(mouse) = mouse_pos {
            let dx = self.pos[0] - mouse[0];
            let dy = self.pos[1] - mouse[1];
            let dist_sq = dx * dx + dy * dy;
            let repel_radius = params.repel_radius;
            if dist_sq < repel_radius.powi(2) && dist_sq > 1.0 {
                let dist = dist_sq.sqrt();
                let gradient = (repel_radius - dist) / repel_radius;
                // Gentle push: max 5.0 points of additional velocity (was 10).
                let push = gradient * gradient * 5.0;
                let push_x = dx / dist * push;
                let push_y = dy / dist * push;
                let push_blend = (push / 5.0).min(1.0);
                self.vel[0] = self.vel[0] * (1.0 - push_blend) + push_x * push_blend;
                self.vel[1] = self.vel[1] * (1.0 - push_blend) + push_y * push_blend;
            }
        }

        // Cap total velocity to prevent violent streak flashes.
        let cur_speed = (self.vel[0] * self.vel[0] + self.vel[1] * self.vel[1]).sqrt();
        let max_speed = 4.0;
        if cur_speed > max_speed {
            let scale = max_speed / cur_speed;
            self.vel[0] *= scale;
            self.vel[1] *= scale;
        }

        self.pos[0] += self.vel[0];
        self.pos[1] += self.vel[1];

        // Wrap around screen edges without drawing a cross-screen line.
        let mut wrapped = false;
        if self.pos[0] < 0.0 {
            self.pos[0] += screen_size[0];
            wrapped = true;
        }
        if self.pos[0] > screen_size[0] {
            self.pos[0] -= screen_size[0];
            wrapped = true;
        }
        if self.pos[1] < 0.0 {
            self.pos[1] += screen_size[1];
            wrapped = true;
        }
        if self.pos[1] > screen_size[1] {
            self.pos[1] -= screen_size[1];
            wrapped = true;
        }
        // If we wrapped, hide the teleport by discarding prev_pos so no streak is drawn.
        if wrapped {
            self.prev_pos = self.pos;
        }

        // Fade out and respawn
        self.life -= params.fade_rate;
        if self.life <= 0.0 {
            let new_pos = [
                rng.gen_range(0.0..screen_size[0]),
                rng.gen_range(0.0..screen_size[1]),
            ];
            let (angle, speed) = flow.sample(new_pos[0], new_pos[1]);
            self.vel = [(angle.cos() * speed) as f32, (angle.sin() * speed) as f32];
            self.prev_pos = new_pos;
            self.pos = new_pos;
            self.life = 1.0;
            self.color = hsl_to_rgb(rng.gen_range(0.0..1.0), 0.8, 0.5);
        }
    }

    /// Return a mouse-influence factor in [0, 1]: 0 away from cursor, 1 at cursor centre.
    fn mouse_blend_factor(&self, mouse_pos: Option<[f32; 2]>, repel_radius: f32) -> f32 {
        match mouse_pos {
            Some(mouse) => {
                let dx = self.pos[0] - mouse[0];
                let dy = self.pos[1] - mouse[1];
                let dist_sq = dx * dx + dy * dy;
                if dist_sq < repel_radius.powi(2) {
                    let dist = dist_sq.sqrt();
                    (repel_radius - dist) / repel_radius
                } else {
                    0.0
                }
            }
            None => 0.0,
        }
    }

    /// Compute visual attributes for rendering.
    #[allow(clippy::type_complexity)]
    pub fn visual_attributes(&self) -> (
        [f32; 2],
        [f32; 2],
        u8,
        [f32; 2],
        [f32; 2],
        [u8; 3],
        u8,
        f32,
    ) {
        let speed = (self.vel[0] * self.vel[0] + self.vel[1] * self.vel[1]).sqrt();

        // Direction from previous position to current (actual displacement)
        let dx = self.pos[0] - self.prev_pos[0];
        let dy = self.pos[1] - self.prev_pos[1];
        let disp = (dx * dx + dy * dy).sqrt();
        let dir_x = if disp > 1e-6 { dx / disp } else { 0.0 };
        let dir_y = if disp > 1e-6 { dy / disp } else { 0.0 };

        // Main streak: from prev_pos to current (the actual displacement this frame).
        let main_start = self.prev_pos;
        let main_end = self.pos;

        // Trail (ghost) segment: behind prev_pos, extending further along the flow direction.
        let trail_len = (8.0 + speed * 8.0) * 0.7;
        let trail_start = [
            self.prev_pos[0] - dir_x * trail_len,
            self.prev_pos[1] - dir_y * trail_len,
        ];
        let trail_end = self.prev_pos;

        // Brightness driven by speed: fast = white-hot, slow = dim color
        let brightness = (speed / 3.0).min(1.0);
        let tint = [
            (self.color[0] * 255.0) as u8,
            (self.color[1] * 255.0) as u8,
            (self.color[2] * 255.0) as u8,
        ];
        let r = ((tint[0] as f32 * (1.0 - brightness) + 255.0 * brightness) as u8).clamp(0, 255);
        let g = ((tint[1] as f32 * (1.0 - brightness) + 255.0 * brightness) as u8).clamp(0, 255);
        let b = ((tint[2] as f32 * (1.0 - brightness) + 255.0 * brightness) as u8).clamp(0, 255);
        let col = [r, g, b];

        // Trail alpha: dim ghost (never changes — no pulsing!)
        let trail_alpha = (speed / 3.0).min(1.0) * 60.0 + 15.0;

        // Main segment alpha: fade out in last 20% of life (smooth disappear).
        // Below ~0.8 life the particle is barely visible, above it's fully opaque.
        let main_alpha = if self.life > 0.2 {
            255
        } else {
            (self.life / 0.2 * 255.0) as u8
        };

        // Main stroke width
        let stroke_width = 1.5 + speed;

        (trail_start, trail_end, trail_alpha as u8, main_start, main_end, col, main_alpha, stroke_width)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn particle_spawned_at_edge_is_valid() {
        let mut rng = StdRng::seed_from_u64(42);
        let size = [800.0, 600.0];
        let flow = FlowField::new(42);
        let p = Particle::spawn(&mut rng, &flow, size);
        assert!((0.0..size[0]).contains(&p.pos[0]));
        assert!((0.0..size[1]).contains(&p.pos[1]));
        assert_eq!(p.life, 1.0);
    }

    #[test]
    fn particle_spawn_has_non_zero_speed() {
        let mut rng = StdRng::seed_from_u64(42);
        let size = [800.0, 600.0];
        let flow = FlowField::new(42);
        let p = Particle::spawn(&mut rng, &flow, size);
        let speed = (p.vel[0] * p.vel[0] + p.vel[1] * p.vel[1]).sqrt();
        assert!(speed > 0.0);
    }

    #[test]
    fn particle_visual_attributes_produce_valid_range() {
        let mut rng = StdRng::seed_from_u64(42);
        let size = [800.0, 600.0];
        let flow = FlowField::new(42);
        let mut p = Particle::spawn(&mut rng, &flow, size);
        p.vel = [1.0, 1.0];
        p.life = 0.5;

        let (_, _, trail_alpha, _, _, col, _, _) = p.visual_attributes();
        for &c in &col {
            assert!((0u8..=255u8).contains(&c));
        }
        assert!((0u8..=255u8).contains(&trail_alpha));
    }
}
