use cpui::Bitmap;

/// 生成 64×64 抗锯齿窗口/任务栏图标，与 `assets/autoclicker.ico` 视觉保持完全一致。
pub fn build_app_icon() -> Option<Bitmap> {
    const SIZE: usize = 64;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];

    let tip_x = 24.5_f32;
    let tip_y = 20.5_f32;
    let cursor_poly: [(f32, f32); 7] = [
        (24.5, 20.5),
        (24.5, 49.5),
        (31.6, 42.4),
        (36.8, 52.2),
        (42.2, 49.3),
        (37.0, 39.5),
        (47.0, 39.5),
    ];
    let shadow_poly: [(f32, f32); 7] = cursor_poly.map(|(x, y)| (x + 1.3, y + 2.0));

    for y in 0..SIZE {
        for x in 0..SIZE {
            let mut acc_r = 0.0_f32;
            let mut acc_g = 0.0_f32;
            let mut acc_b = 0.0_f32;
            let mut acc_a = 0.0_f32;

            for sy in 0..2 {
                for sx in 0..2 {
                    let px = x as f32 + (sx as f32 + 0.5) * 0.5;
                    let py = y as f32 + (sy as f32 + 0.5) * 0.5;

                    let sd = sd_rounded_box(px - 32.0, py - 32.0, 29.0, 29.0, 14.0);
                    if sd > 0.0 {
                        continue;
                    }

                    let t = ((px * 0.42 + py * 0.58) / 64.0).clamp(0.0, 1.0);
                    let mut r = 59.0 + (29.0 - 59.0) * t;
                    let mut g = 130.0 + (78.0 - 130.0) * t;
                    let mut b = 246.0 + (216.0 - 246.0) * t;

                    if sd > -1.4 && py < 32.0 {
                        let hi = 0.22 * (1.0 - py / 32.0);
                        r = r * (1.0 - hi) + 255.0 * hi;
                        g = g * (1.0 - hi) + 255.0 * hi;
                        b = b * (1.0 - hi) + 255.0 * hi;
                    }

                    let dist = (px - tip_x).hypot(py - tip_y);
                    if (dist - 7.8).abs() < 1.3 {
                        let alpha = 0.62;
                        r = r * (1.0 - alpha) + 255.0 * alpha;
                        g = g * (1.0 - alpha) + 255.0 * alpha;
                        b = b * (1.0 - alpha) + 255.0 * alpha;
                    } else if (dist - 13.0).abs() < 1.15 {
                        let alpha = 0.34;
                        r = r * (1.0 - alpha) + 255.0 * alpha;
                        g = g * (1.0 - alpha) + 255.0 * alpha;
                        b = b * (1.0 - alpha) + 255.0 * alpha;
                    }

                    if point_in_polygon(px, py, &shadow_poly) {
                        r *= 0.66;
                        g *= 0.66;
                        b *= 0.66;
                    }

                    if point_in_polygon(px, py, &cursor_poly) {
                        r = 255.0;
                        g = 255.0;
                        b = 255.0;
                    }

                    acc_r += r;
                    acc_g += g;
                    acc_b += b;
                    acc_a += 255.0;
                }
            }

            let idx = (y * SIZE + x) * 4;
            if acc_a > 0.0 {
                let samples = acc_a / 255.0;
                rgba[idx] = (acc_r / samples).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 1] = (acc_g / samples).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 2] = (acc_b / samples).round().clamp(0.0, 255.0) as u8;
                rgba[idx + 3] = (acc_a / 4.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    Bitmap::from_rgba(SIZE as u32, SIZE as u32, rgba)
}

fn sd_rounded_box(px: f32, py: f32, bx: f32, by: f32, r: f32) -> f32 {
    let qx = px.abs() - bx + r;
    let qy = py.abs() - by + r;
    let out = qx.max(0.0).hypot(qy.max(0.0));
    let inside = qx.max(qy).min(0.0);
    out + inside - r
}

fn point_in_polygon(px: f32, py: f32, poly: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        let intersects = ((yi > py) != (yj > py))
            && (px < (xj - xi) * (py - yi) / (yj - yi + f32::EPSILON) + xi);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}
