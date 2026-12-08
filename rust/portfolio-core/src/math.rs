/// Converts `#RRGGBB` hex string into normalized `[r, g, b]` floats in `0.0..=1.0`.
pub fn hex_to_rgb(hex: &str) -> [f32; 3] {
    let cleaned = hex.strip_prefix('#').unwrap_or(hex);
    if cleaned.len() != 6 {
        return [1.0, 1.0, 1.0];
    }
    let Ok(r) = u8::from_str_radix(&cleaned[0..2], 16) else {
        return [1.0, 1.0, 1.0];
    };
    let Ok(g) = u8::from_str_radix(&cleaned[2..4], 16) else {
        return [1.0, 1.0, 1.0];
    };
    let Ok(b) = u8::from_str_radix(&cleaned[4..6], 16) else {
        return [1.0, 1.0, 1.0];
    };
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

/// Computes ray origin anchor and unit direction vector matching `LightRays.jsx`.
pub fn light_rays_anchor_and_dir(origin: &str, w: f32, h: f32) -> ([f32; 2], [f32; 2]) {
    let outside = 0.2_f32;
    match origin {
        "top-left" => ([0.0, -outside * h], [0.0, 1.0]),
        "top-right" => ([w, -outside * h], [0.0, 1.0]),
        "left" => ([-outside * w, 0.5 * h], [1.0, 0.0]),
        "right" => ([(1.0 + outside) * w, 0.5 * h], [-1.0, 0.0]),
        "bottom-left" => ([0.0, (1.0 + outside) * h], [0.0, -1.0]),
        "bottom-center" => ([0.5 * w, (1.0 + outside) * h], [0.0, -1.0]),
        "bottom-right" => ([w, (1.0 + outside) * h], [0.0, -1.0]),
        _ => ([0.5 * w, -outside * h], [0.0, 1.0]),
    }
}

pub fn text_pressure_dist(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = bx - ax;
    let dy = by - ay;
    (dx * dx + dy * dy).sqrt()
}

/// Computes interpolated font axis value matching `TextPressure.jsx`.
pub fn text_pressure_attr(distance: f64, max_dist: f64, min_val: f64, max_val: f64) -> f64 {
    if max_dist <= 0.0 {
        return min_val;
    }
    let val = max_val - ((max_val * distance) / max_dist).abs();
    min_val.max(val + min_val)
}

/// Exponential smoothing with a time constant in seconds.
pub fn smooth_step(value: f64, target: f64, dt: f64, time_constant: f64) -> f64 {
    value + (target - value) * (1.0 - (-dt.max(0.0) / time_constant).exp())
}

/// Advances a critically damped spring by `dt` seconds.
pub fn spring_step(value: f64, velocity: f64, target: f64, frequency: f64, dt: f64) -> (f64, f64) {
    let displacement = value - target;
    let elapsed = dt.max(0.0);
    let decay = (-frequency * elapsed).exp();
    let impulse = (velocity + frequency * displacement) * elapsed;
    (
        target + (displacement + impulse) * decay,
        (velocity - frequency * impulse) * decay,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_is_frame_rate_independent_and_settles_without_overshoot() {
        let mut slow = (0.0, 0.0);
        let mut fast = slow;
        for _ in 0..30 {
            slow = spring_step(slow.0, slow.1, 1.0, 16.0, 1.0 / 30.0);
        }
        for _ in 0..120 {
            fast = spring_step(fast.0, fast.1, 1.0, 16.0, 1.0 / 120.0);
        }
        assert!((slow.0 - fast.0).abs() < 1e-10);
        assert!(slow.0 <= 1.0 && slow.0 > 0.999);
        assert!((smooth_step(0.0, 1.0, 0.08, 0.08) - (1.0 - (-1.0_f64).exp())).abs() < 1e-10);
    }

    #[test]
    fn parses_hex_colors_and_fallback() {
        assert_eq!(hex_to_rgb("#ffffff"), [1.0, 1.0, 1.0]);
        assert_eq!(hex_to_rgb("#000000"), [0.0, 0.0, 0.0]);
        assert_eq!(hex_to_rgb("invalid"), [1.0, 1.0, 1.0]);
    }

    #[test]
    fn computes_top_center_anchor() {
        let (anchor, dir) = light_rays_anchor_and_dir("top-center", 1000.0, 500.0);
        assert_eq!(anchor, [500.0, -100.0]);
        assert_eq!(dir, [0.0, 1.0]);
    }

    #[test]
    fn computes_text_pressure_falloff() {
        assert_eq!(text_pressure_attr(0.0, 500.0, 100.0, 900.0), 1000.0);
        assert_eq!(text_pressure_attr(500.0, 500.0, 100.0, 900.0), 100.0);
        assert_eq!(text_pressure_attr(50.0, 0.0, 100.0, 900.0), 100.0);
    }
}
