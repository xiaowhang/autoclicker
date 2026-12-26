use cpui::Bitmap;

/// 生成 64×64 抗锯齿应用图标（蓝色圆角底 + 点击波纹 + 白色光标箭头）。
pub fn build_app_icon() -> Option<Bitmap> {
    const SIZE: usize = 64;
    let mut rgba = vec![0u8; SIZE * SIZE * 4];

    let s = SIZE as f32;
    let radius = 14.0_f32;

    // 指针多边形顶点（基于 64×64 坐标系）
    let cursor_poly: [(f32, f32); 7] = [
        (22.0, 17.0),
        (22.0, 48.0),
        (29.5, 40.5),
        (35.0, 51.0),
        (40.5, 48.0),
        (35.0, 37.5),
        (45.5, 37.5),
    ];

    for y in 0..SIZE {
        for x in 0..SIZE {
            // 2×2 超采样抗锯齿
            let mut acc_r = 0.0_f32;
            let mut acc_g = 0.0_f32;
            let mut acc_b = 0.0_f32;
            let mut acc_a = 0.0_f32;

            for sy in 0..2 {
                for sx in 0..2 {
                    let px = x as f32 + (sx as f32 + 0.5) * 0.5;
                    let py = y as f32 + (sy as f32 + 0.5) * 0.5;

                    let sd_bg =
                        sd_rounded_box(px - s * 0.5, py - s * 0.5, s * 0.46, s * 0.46, radius);
                    if sd_bg > 0.0 {
                        continue;
                    }

                    // 蓝紫渐变背景（#3B82F6 -> #1D4ED8）
                    let t = ((px + py) / (2.0 * s)).clamp(0.0, 1.0);
                    let mut r = 59.0 + (29.0 - 59.0) * t;
                    let mut g = 130.0 + (78.0 - 130.0) * t;
                    let mut b = 246.0 + (216.0 - 246.0) * t;

                    // 左上点击波纹（以指针尖端 (22, 17) 为圆心）
                    let dist_tip = ((px - 22.0).powi(2) + (py - 17.0).powi(2)).sqrt();
                    let ring1 = (dist_tip - 8.5).abs() < 1.35;
                    let ring2 = (dist_tip - 14.0).abs() < 1.15 && px < 32.0 && py < 28.0;
                    if ring1 {
                        r = r * 0.4 + 255.0 * 0.6;
                        g = g * 0.4 + 255.0 * 0.6;
                        b = b * 0.4 + 255.0 * 0.6;
                    } else if ring2 {
                        r = r * 0.68 + 255.0 * 0.32;
                        g = g * 0.68 + 255.0 * 0.32;
                        b = b * 0.68 + 255.0 * 0.32;
                    }

                    // 白色鼠标光标主体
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
