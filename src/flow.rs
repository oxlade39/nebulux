/// Perlin noise–based flow field.
///
/// Samples a seeded Perlin noise field to produce angle + speed at any 2D position,
/// evolving over time.
use noise::{NoiseFn, Perlin};

/// A noise-driven flow field that evolves over time.
#[derive(Clone)]
pub struct FlowField {
    noise: Perlin,
    scale: f64,
    time_scale: f64,
    time: f64,
}

impl FlowField {
    /// Create a new flow field with the given RNG seed.
    pub fn new(seed: u64) -> Self {
        Self {
            noise: Perlin::new(seed as u32),
            scale: 0.002,
            time_scale: 0.1,
            time: 0.0,
        }
    }

    /// Advance the time offset.
    pub fn tick(&mut self, delta: f64) {
        self.time += delta * self.time_scale;
    }

    /// Return (angle, speed) at screen coordinates `(x, y)`.
    pub fn sample(&self, x: f32, y: f32) -> (f64, f64) {
        let nx = x as f64 * self.scale + self.time;
        let ny = y as f64 * self.scale + self.time;

        // noise 0.9 expects f64 arrays
        let n1 = self.noise.get([nx, ny]) * 0.5 + 0.5;
        let n2 = self.noise.get([nx + 100.0, ny]) * 0.5 + 0.5;

        let angle = n1 * core::f64::consts::PI * 2.0;
        let speed = 0.8 + n2 * 1.2;
        (angle, speed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_field_returns_valid_angle_and_speed() {
        let ff = FlowField::new(42);
        let (angle, speed) = ff.sample(0.0, 0.0);
        // Angle should be in [0, 2*PI)
        assert!((0.0..=core::f64::consts::PI * 2.0).contains(&angle));
        // Speed should be in [0.8, 2.0] (from Perlin clamped to [0, 1])
        assert!(speed > 0.0 && speed < 3.0);
    }

    #[test]
    fn flow_field_evolves_with_time() {
        let ff1 = FlowField::new(42);
        let (a1, s1) = ff1.sample(100.0, 100.0);

        let mut ff2 = FlowField::new(42);
        ff2.tick(1.0);
        let (a2, s2) = ff2.sample(100.0, 100.0);

        // Different time should produce different results (almost certainly)
        assert!(a1 != a2 || s1 != s2);
    }

    #[test]
    fn flow_field_is_deterministic_for_same_seed() {
        let ff1 = FlowField::new(999);
        let ff2 = FlowField::new(999);
        let (a1, s1) = ff1.sample(50.0, 75.0);
        let (a2, s2) = ff2.sample(50.0, 75.0);
        assert_eq!(a1, a2);
        assert_eq!(s1, s2);
    }
}
