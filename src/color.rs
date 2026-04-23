/// HSL to RGB color conversion utilities.
///
/// HSL values: H in `[0, 1)`, S and L in `[0, 1]`.
/// RGB output: each channel in `[0, 1]`.
/// Convert HSL (hue, saturation, lightness) to RGB.
pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [f32; 3] {
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let r = hue_to_rgb(p, q, h + 1.0 / 3.0);
    let g = hue_to_rgb(p, q, h);
    let b = hue_to_rgb(p, q, h - 1.0 / 3.0);
    [r, g, b]
}

/// Helper: compute one RGB channel from HSL parameters.
fn hue_to_rgb(p: f32, q: f32, mut t: f32) -> f32 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }
    if t < 1.0 / 6.0 {
        return p + (q - p) * 6.0 * t;
    }
    if t < 1.0 / 2.0 {
        return q;
    }
    if t < 2.0 / 3.0 {
        return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_to_rgb_red() {
        let rgb = hsl_to_rgb(0.0, 1.0, 0.5);
        assert!((rgb[0] - 1.0).abs() < 1e-6);
        assert!(rgb[1] < 1e-6);
        assert!(rgb[2] < 1e-6);
    }

    #[test]
    fn hsl_to_rgb_green() {
        let rgb = hsl_to_rgb(1.0 / 3.0, 1.0, 0.5);
        assert!(rgb[0] < 1e-6);
        assert!((rgb[1] - 1.0).abs() < 1e-6);
        assert!(rgb[2] < 1e-6);
    }

    #[test]
    fn hsl_to_rgb_blue() {
        let rgb = hsl_to_rgb(2.0 / 3.0, 1.0, 0.5);
        assert!(rgb[0] < 1e-6);
        assert!(rgb[1] < 1e-6);
        assert!((rgb[2] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn hsl_to_rgb_white() {
        let rgb = hsl_to_rgb(0.0, 0.0, 1.0);
        assert!((rgb[0] - 1.0).abs() < 1e-6);
        assert!((rgb[1] - 1.0).abs() < 1e-6);
        assert!((rgb[2] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn hsl_to_rgb_black() {
        let rgb = hsl_to_rgb(0.0, 0.0, 0.0);
        assert!((rgb[0] - 0.0).abs() < 1e-6);
        assert!((rgb[1] - 0.0).abs() < 1e-6);
        assert!((rgb[2] - 0.0).abs() < 1e-6);
    }

    #[test]
    fn hsl_to_rgb_grey() {
        let rgb = hsl_to_rgb(0.0, 0.0, 0.5);
        assert!((rgb[0] - 0.5).abs() < 1e-6);
        assert!((rgb[1] - 0.5).abs() < 1e-6);
        assert!((rgb[2] - 0.5).abs() < 1e-6);
    }
}
