use crate::model::{Tile, Tool};
use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use std::f32::consts::PI;

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color32::from_rgb(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
    )
}

fn ellipse_points(center: Pos2, rx: f32, ry: f32, rot: f32, n: usize) -> Vec<Pos2> {
    let (s, c) = rot.sin_cos();
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * PI * 2.0;
            let x = a.cos() * rx;
            let y = a.sin() * ry;
            Pos2::new(center.x + x * c - y * s, center.y + x * s + y * c)
        })
        .collect()
}

fn fill_ellipse(
    p: &egui::Painter,
    center: Pos2,
    rx: f32,
    ry: f32,
    rot: f32,
    fill: Color32,
    stroke: Stroke,
) {
    p.add(Shape::convex_polygon(
        ellipse_points(center, rx, ry, rot, 28),
        fill,
        stroke,
    ));
}

fn shaded_sphere(p: &egui::Painter, center: Pos2, radius: f32, light: Color32, mid: Color32, dark: Color32) {
    let steps = 22;
    for i in (0..steps).rev() {
        let t = i as f32 / (steps - 1) as f32;
        let r = radius * (0.08 + 0.92 * t);
        let color = if t < 0.45 {
            lerp_color(light, mid, t / 0.45)
        } else {
            lerp_color(mid, dark, (t - 0.45) / 0.55)
        };
        let offset = radius * 0.30 * t;
        let c = Pos2::new(center.x - offset * 0.75, center.y - offset * 0.75);
        p.circle_filled(c, r, color);
    }
    let hl = Pos2::new(center.x - radius * 0.34, center.y - radius * 0.38);
    p.circle_filled(hl, radius * 0.18, Color32::from_rgba_unmultiplied(255, 255, 255, 150));
}

fn thick_line(p: &egui::Painter, a: Pos2, b: Pos2, width: f32, color: Color32) {
    p.add(Shape::line_segment([a, b], Stroke::new(width, color)));
}

fn rounded_plus(p: &egui::Painter, center: Pos2, arm: f32, thick: f32, color: Color32) {
    let r = Rect::from_center_size(center, Vec2::new(arm * 2.0, thick));
    p.rect_filled(r, 1.5, color);
    let r2 = Rect::from_center_size(center, Vec2::new(thick, arm * 2.0));
    p.rect_filled(r2, 1.5, color);
    let hi = Color32::from_rgba_unmultiplied(255, 255, 255, 55);
    p.rect_filled(
        Rect::from_center_size(Pos2::new(center.x, center.y - thick * 0.28), Vec2::new(arm * 1.8, thick * 0.22)),
        1.0,
        hi,
    );
    p.rect_filled(
        Rect::from_center_size(Pos2::new(center.x - thick * 0.28, center.y), Vec2::new(thick * 0.22, arm * 1.8)),
        1.0,
        hi,
    );
}

fn arrow_head(p: &egui::Painter, tip: Pos2, dir: Vec2, length: f32, width: f32, color: Color32) {
    let d = dir.normalized();
    let n = Vec2::new(-d.y, d.x);
    let base = tip - d * length;
    p.add(Shape::convex_polygon(
        vec![tip, base + n * width * 0.5, base - n * width * 0.5],
        color,
        Stroke::NONE,
    ));
}

#[allow(dead_code)]
pub fn draw_tool_icon_legacy(p: &egui::Painter, tool: Tool, rect: Rect, enabled: bool) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let alpha = if enabled { 255 } else { 165 };
    let a = |col: Color32| Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), (col.a() as u16 * alpha as u16 / 255) as u8);

    let light = Color32::from_rgb(0xE9, 0xEE, 0xF7);
    let mid = Color32::from_rgb(0xB4, 0xBE, 0xCE);
    let dark = Color32::from_rgb(0x80, 0x8B, 0x9E);
    let outline = a(Color32::from_rgb(0x78, 0x85, 0x9B));
    let blue = a(Color32::from_rgb(0x3A, 0xA6, 0xE0));
    let blue_dark = a(Color32::from_rgb(0x24, 0x78, 0xB0));

    match tool {
        Tool::Import => {
            rounded_plus(p, c, s * 17.0 / 38.0, s * 9.0 / 38.0, a(Color32::from_rgb(0x8A, 0x96, 0xAA)));
            rounded_plus(p, c + Vec2::new(0.0, -0.8), s * 15.5 / 38.0, s * 4.0 / 38.0, a(Color32::from_rgb(0xB6, 0xC1, 0xD3)));
        }
        Tool::Shapes => {
            shaded_sphere(p, c + Vec2::new(0.0, 0.0), s * 17.0 / 38.0, a(light), a(mid), a(dark));
            // sculpted lump to suggest a mixer head
            fill_ellipse(
                p,
                c + Vec2::new(-s * 4.0 / 38.0, s * 5.0 / 38.0),
                s * 8.0 / 38.0,
                s * 6.0 / 38.0,
                -0.4,
                a(Color32::from_rgb(0x9B, 0x97, 0x92)),
                Stroke::new(1.0, a(Color32::from_rgb(0x7C, 0x78, 0x74))),
            );
            p.circle_stroke(c, s * 17.0 / 38.0, Stroke::new(1.0, outline));
        }
        Tool::Select => {
            // paper-plane / arrow cursor
            let pts = vec![
                c + Vec2::new(s * 16.0 / 38.0, -s * 15.0 / 38.0),
                c + Vec2::new(-s * 14.0 / 38.0, s * 1.0 / 38.0),
                c + Vec2::new(-s * 1.0 / 38.0, s * 5.0 / 38.0),
                c + Vec2::new(s * 1.0 / 38.0, s * 17.0 / 38.0),
                c + Vec2::new(s * 6.0 / 38.0, s * 5.0 / 38.0),
            ];
            p.add(Shape::convex_polygon(
                pts,
                a(Color32::from_rgb(0xCF, 0xCB, 0xC7)),
                Stroke::new(1.4, outline),
            ));
            thick_line(
                p,
                c + Vec2::new(-s * 9.0 / 38.0, s * 1.0 / 38.0),
                c + Vec2::new(s * 8.0 / 38.0, -s * 8.0 / 38.0),
                s * 1.4 / 38.0,
                a(Color32::from_rgb(0x9E, 0x9A, 0x96)),
            );
        }
        Tool::Sculpt => {
            shaded_sphere(p, c + Vec2::new(-s * 2.0 / 38.0, s * 3.0 / 38.0), s * 15.0 / 38.0, a(light), a(mid), a(dark));
            p.circle_stroke(c + Vec2::new(-s * 2.0 / 38.0, s * 3.0 / 38.0), s * 15.0 / 38.0, Stroke::new(1.0, outline));
            // carving tool
            let handle_a = c + Vec2::new(s * 18.0 / 38.0, -s * 17.0 / 38.0);
            let handle_b = c + Vec2::new(s * 4.0 / 38.0, -s * 3.0 / 38.0);
            thick_line(p, handle_a, handle_b, s * 5.0 / 38.0, a(Color32::from_rgb(0x8B, 0x6C, 0x4C)));
            let tip_b = c + Vec2::new(-s * 5.0 / 38.0, s * 4.0 / 38.0);
            thick_line(p, handle_b, tip_b, s * 3.2 / 38.0, a(Color32::from_rgb(0xD8, 0xD4, 0xD0)));
            p.circle_filled(handle_a, s * 2.6 / 38.0, a(Color32::from_rgb(0x6F, 0x55, 0x3B)));
        }
        Tool::Stamp => {
            // rounded clay disc with blue accent strokes
            shaded_sphere(p, c + Vec2::new(s * 3.0 / 38.0, s * 1.0 / 38.0), s * 13.0 / 38.0, a(light), a(mid), a(dark));
            p.circle_stroke(c + Vec2::new(s * 3.0 / 38.0, s * 1.0 / 38.0), s * 13.0 / 38.0, Stroke::new(1.0, outline));
            let base = c + Vec2::new(-s * 8.0 / 38.0, s * 8.0 / 38.0);
            thick_line(p, base + Vec2::new(-s * 5.0 / 38.0, -s * 4.0 / 38.0), base + Vec2::new(s * 3.0 / 38.0, -s * 10.0 / 38.0), s * 5.0 / 38.0, blue);
            thick_line(p, base + Vec2::new(-s * 6.0 / 38.0, s * 3.0 / 38.0), base + Vec2::new(s * 3.0 / 38.0, s * 4.0 / 38.0), s * 4.5 / 38.0, blue_dark);
            p.circle_filled(base + Vec2::new(-s * 6.0 / 38.0, -s * 5.0 / 38.0), s * 3.4 / 38.0, a(Color32::from_rgb(0x9E, 0x9A, 0x96)));
            p.circle_filled(base + Vec2::new(s * 5.0 / 38.0, -s * 4.0 / 38.0), s * 3.0 / 38.0, a(Color32::from_rgb(0xC9, 0xC5, 0xC1)));
        }
        Tool::Edit => {
            // sphere with a mesh patch lifted off the top right
            let sc = c + Vec2::new(-s * 2.5 / 38.0, s * 2.5 / 38.0);
            shaded_sphere(p, sc, s * 14.5 / 38.0, a(light), a(mid), a(dark));
            p.circle_stroke(sc, s * 14.5 / 38.0, Stroke::new(1.0, outline));
            let patch = vec![
                c + Vec2::new(s * 0.0, -s * 17.0 / 38.0),
                c + Vec2::new(s * 17.0 / 38.0, -s * 10.0 / 38.0),
                c + Vec2::new(s * 15.0 / 38.0, s * 4.0 / 38.0),
                c + Vec2::new(s * 0.0, s * 2.0 / 38.0),
            ];
            p.add(Shape::convex_polygon(
                patch.clone(),
                a(Color32::from_rgb(0xB8, 0xB4, 0xB0)),
                Stroke::new(1.3, a(Color32::from_rgb(0x44, 0x42, 0x40))),
            ));
            thick_line(p, patch[0], patch[2], s * 1.1 / 38.0, a(Color32::from_rgb(0x44, 0x42, 0x40)));
            thick_line(p, patch[1], patch[3], s * 1.1 / 38.0, a(Color32::from_rgb(0x44, 0x42, 0x40)));
        }
        Tool::Analysis => {
            let sc = c;
            p.circle_filled(sc, s * 15.5 / 38.0, a(Color32::from_rgb(0xD7, 0xD4, 0xD1)));
            p.circle_stroke(sc, s * 15.5 / 38.0, Stroke::new(1.2, blue_dark));
            for k in 0..2 {
                let rx = s * (5.5 + k as f32 * 4.5) / 38.0;
                let pts = ellipse_points(sc, rx, s * 15.5 / 38.0, 0.0, 30);
                p.add(Shape::closed_line(pts, Stroke::new(1.2, blue)));
            }
            for k in 0..3 {
                let y = sc.y + (k as f32 - 1.0) * s * 8.0 / 38.0;
                let half = (s * 15.5 / 38.0).powi(2) - (y - sc.y).powi(2);
                if half > 0.0 {
                    let dx = half.sqrt();
                    thick_line(p, Pos2::new(sc.x - dx, y), Pos2::new(sc.x + dx, y), s * 1.3 / 38.0, blue);
                }
            }
            thick_line(p, Pos2::new(sc.x, sc.y - s * 15.0 / 38.0), Pos2::new(sc.x, sc.y + s * 15.0 / 38.0), s * 1.2 / 38.0, blue_dark);
            for i in 0..6 {
                let a0 = i as f32 / 6.0 * PI * 2.0 + 0.35;
                let a1 = (i as f32 + 1.5) / 6.0 * PI * 2.0;
                let r = s * 15.0 / 38.0;
                thick_line(p, sc + Vec2::new(a0.cos() * r, a0.sin() * r), sc + Vec2::new(a1.cos() * r, a1.sin() * r), s * 1.0 / 38.0, blue_dark);
            }
        }
        Tool::Shaders => {
            let sc = c;
            shaded_sphere(
                p,
                sc,
                s * 17.0 / 38.0,
                a(Color32::from_rgb(0xF2, 0xF0, 0xEE)),
                a(Color32::from_rgb(0x8E, 0x8A, 0x86)),
                a(Color32::from_rgb(0x2E, 0x2C, 0x2A)),
            );
            p.circle_stroke(sc, s * 17.0 / 38.0, Stroke::new(1.0, outline));
            p.circle_filled(sc + Vec2::new(-s * 5.5 / 38.0, -s * 6.0 / 38.0), s * 3.6 / 38.0, a(Color32::from_rgb(0xFA, 0xFA, 0xFA)));
        }
        Tool::Export => {
            // open box with arrow leaving to the right
            let box_pts = vec![
                c + Vec2::new(-s * 17.0 / 38.0, -s * 6.0 / 38.0),
                c + Vec2::new(-s * 2.0 / 38.0, -s * 6.0 / 38.0),
                c + Vec2::new(-s * 2.0 / 38.0, s * 12.0 / 38.0),
                c + Vec2::new(-s * 17.0 / 38.0, s * 12.0 / 38.0),
            ];
            p.add(Shape::convex_polygon(
                box_pts,
                a(Color32::from_rgb(0xB5, 0xB1, 0xAD)),
                Stroke::new(1.4, outline),
            ));
            let arrow_color = a(Color32::from_rgb(0xD9, 0xD5, 0xD1));
            thick_line(
                p,
                c + Vec2::new(-s * 8.0 / 38.0, s * 3.0 / 38.0),
                c + Vec2::new(s * 14.0 / 38.0, -s * 8.0 / 38.0),
                s * 4.2 / 38.0,
                arrow_color,
            );
            arrow_head(p, c + Vec2::new(s * 18.0 / 38.0, -s * 10.0 / 38.0), Vec2::new(1.0, -0.45), s * 11.0 / 38.0, s * 10.0 / 38.0, arrow_color);
            p.add(Shape::closed_line(
                vec![
                    c + Vec2::new(-s * 8.0 / 38.0, s * 3.0 / 38.0),
                    c + Vec2::new(s * 14.0 / 38.0, -s * 8.0 / 38.0),
                ],
                Stroke::new(0.8, a(Color32::from_rgb(0x8B, 0x87, 0x83))),
            ));
        }
        Tool::Print => {
            // small printer cube with a blue glowing front slot
            let top = vec![
                c + Vec2::new(-s * 14.0 / 38.0, -s * 6.0 / 38.0),
                c + Vec2::new(-s * 3.0 / 38.0, -s * 15.0 / 38.0),
                c + Vec2::new(s * 15.0 / 38.0, -s * 11.0 / 38.0),
                c + Vec2::new(s * 13.0 / 38.0, -s * 5.0 / 38.0),
            ];
            p.add(Shape::convex_polygon(top, a(Color32::from_rgb(0xD4, 0xD0, 0xCC)), Stroke::new(1.2, outline)));
            let front = vec![
                c + Vec2::new(-s * 14.0 / 38.0, -s * 6.0 / 38.0),
                c + Vec2::new(s * 13.0 / 38.0, -s * 5.0 / 38.0),
                c + Vec2::new(s * 13.0 / 38.0, s * 14.0 / 38.0),
                c + Vec2::new(-s * 14.0 / 38.0, s * 14.0 / 38.0),
            ];
            p.add(Shape::convex_polygon(front, a(Color32::from_rgb(0x8D, 0x89, 0x85)), Stroke::new(1.3, outline)));
            let side = vec![
                c + Vec2::new(s * 13.0 / 38.0, -s * 5.0 / 38.0),
                c + Vec2::new(s * 15.0 / 38.0, -s * 11.0 / 38.0),
                c + Vec2::new(s * 15.0 / 38.0, s * 8.0 / 38.0),
                c + Vec2::new(s * 13.0 / 38.0, s * 14.0 / 38.0),
            ];
            p.add(Shape::convex_polygon(side, a(Color32::from_rgb(0x6F, 0x6B, 0x67)), Stroke::new(1.1, outline)));
            let slot = Rect::from_center_size(c + Vec2::new(-s * 1.0 / 38.0, s * 3.0 / 38.0), Vec2::new(s * 17.0 / 38.0, s * 7.0 / 38.0));
            p.rect_filled(slot, 1.0, a(Color32::from_rgb(0x22, 0x33, 0x44)));
            p.rect_filled(
                Rect::from_center_size(slot.center() + Vec2::new(0.0, s * 0.6 / 38.0), Vec2::new(s * 13.0 / 38.0, s * 2.2 / 38.0)),
                1.0,
                blue,
            );
        }
    }
}

pub fn draw_tile_icon(p: &egui::Painter, tile: Tile, rect: Rect) {
    let c = rect.center();
    let s = rect.width().max(rect.height());

    match tile {
        Tile::Import => {
            rounded_plus(p, c, s * 0.46, s * 0.23, Color32::from_rgb(0x93, 0x9F, 0xB3));
            rounded_plus(p, c + Vec2::new(0.0, -1.0), s * 0.42, s * 0.105, Color32::from_rgb(0xC6, 0xD0, 0xE0));
        }
        Tile::Open => {
            let dark = Color32::from_rgb(0x74, 0x80, 0x96);
            let mid = Color32::from_rgb(0x9E, 0xAA, 0xBD);
            let light = Color32::from_rgb(0xD2, 0xDA, 0xE7);
            let back = vec![
                Pos2::new(c.x - s * 0.36, c.y - s * 0.24),
                Pos2::new(c.x - s * 0.14, c.y - s * 0.24),
                Pos2::new(c.x - s * 0.08, c.y - s * 0.16),
                Pos2::new(c.x + s * 0.36, c.y - s * 0.16),
                Pos2::new(c.x + s * 0.36, c.y + s * 0.26),
                Pos2::new(c.x - s * 0.36, c.y + s * 0.26),
            ];
            let front = vec![
                Pos2::new(c.x - s * 0.31, c.y - s * 0.06),
                Pos2::new(c.x + s * 0.40, c.y - s * 0.06),
                Pos2::new(c.x + s * 0.31, c.y + s * 0.30),
                Pos2::new(c.x - s * 0.40, c.y + s * 0.30),
            ];
            p.add(Shape::convex_polygon(back, mid, Stroke::new(1.4, dark)));
            p.add(Shape::convex_polygon(front, light, Stroke::new(1.4, dark)));
            thick_line(
                p,
                Pos2::new(c.x - s * 0.31, c.y - s * 0.06),
                Pos2::new(c.x + s * 0.40, c.y - s * 0.06),
                2.0,
                Color32::from_rgb(0x8E, 0x9A, 0xB0),
            );
        }
        Tile::Shortcuts => {
            let body = Rect::from_center_size(c + Vec2::new(0.0, -1.0), Vec2::new(s * 0.86, s * 0.52));
            p.rect_filled(body, 3.0, Color32::from_rgb(0xA8, 0xB2, 0xC4));
            p.rect_stroke(body, 3.0, Stroke::new(1.6, Color32::from_rgb(0x7C, 0x88, 0x9E)), StrokeKind::Inside);
            let key_fill = Color32::from_rgb(0xDD, 0xE3, 0xEE);
            let key_edge = Stroke::new(1.0, Color32::from_rgb(0x86, 0x92, 0xA8));
            let rows = 3usize;
            let cols = 7usize;
            let gap = s * 0.035;
            let pad_x = s * 0.08;
            let pad_y = s * 0.07;
            let kw = (body.width() - pad_x * 2.0 - gap * (cols as f32 - 1.0)) / cols as f32;
            let kh = (body.height() - pad_y * 2.0 - gap * (rows as f32 - 1.0)) / rows as f32;
            for r in 0..rows {
                for col in 0..cols {
                    if r == rows - 1 && col >= 2 && col <= 4 {
                        continue;
                    }
                    let x = body.left() + pad_x + col as f32 * (kw + gap);
                    let y = body.top() + pad_y + r as f32 * (kh + gap);
                    p.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, kh)), 1.0, key_fill);
                    p.rect_stroke(
                        Rect::from_min_size(Pos2::new(x, y), Vec2::new(kw, kh)),
                        1.0,
                        key_edge,
                        StrokeKind::Inside,
                    );
                }
            }
            let space_x = body.left() + pad_x + 2.0 * (kw + gap);
            let space_y = body.top() + pad_y + (rows as f32 - 1.0) * (kh + gap);
            let space_w = kw * 3.0 + gap * 2.0;
            p.rect_filled(Rect::from_min_size(Pos2::new(space_x, space_y), Vec2::new(space_w, kh)), 1.0, key_fill);
            p.rect_stroke(
                Rect::from_min_size(Pos2::new(space_x, space_y), Vec2::new(space_w, kh)),
                1.0,
                key_edge,
                StrokeKind::Inside,
            );
        }
        Tile::Bunny => {
            let body_fill = Color32::from_rgb(0xD8, 0xDE, 0xE9);
            let shade_fill = Color32::from_rgb(0xB9, 0xC2, 0xD2);
            let outline = Stroke::new(1.5, Color32::from_rgb(0x88, 0x94, 0xAA));
            // body, haunch, tail (facing left)
            fill_ellipse(p, c + Vec2::new(s * 0.10, s * 0.16), s * 0.26, s * 0.22, -0.15, body_fill, outline);
            fill_ellipse(p, c + Vec2::new(s * 0.18, s * 0.22), s * 0.17, s * 0.16, 0.0, shade_fill, Stroke::NONE);
            p.circle_filled(c + Vec2::new(s * 0.37, s * 0.12), s * 0.07, Color32::from_rgb(0xE8, 0xED, 0xF5));
            p.circle_stroke(c + Vec2::new(s * 0.37, s * 0.12), s * 0.07, outline);
            // head
            fill_ellipse(p, c + Vec2::new(-s * 0.16, s * 0.00), s * 0.16, s * 0.14, -0.2, body_fill, outline);
            // ears
            fill_ellipse(p, c + Vec2::new(-s * 0.24, -s * 0.22), s * 0.055, s * 0.19, -0.32, body_fill, outline);
            fill_ellipse(p, c + Vec2::new(-s * 0.12, -s * 0.21), s * 0.055, s * 0.19, -0.08, body_fill, outline);
            fill_ellipse(p, c + Vec2::new(-s * 0.24, -s * 0.22), s * 0.026, s * 0.13, -0.32, Color32::from_rgb(0xB4, 0xBE, 0xCE), Stroke::NONE);
            fill_ellipse(p, c + Vec2::new(-s * 0.12, -s * 0.21), s * 0.026, s * 0.13, -0.08, Color32::from_rgb(0xB4, 0xBE, 0xCE), Stroke::NONE);
            // eye, nose, feet
            p.circle_filled(c + Vec2::new(-s * 0.24, -s * 0.01), s * 0.022, Color32::from_rgb(0x3E, 0x48, 0x5A));
            p.circle_filled(c + Vec2::new(-s * 0.30, s * 0.04), s * 0.016, Color32::from_rgb(0x5E, 0x6B, 0x80));
            fill_ellipse(p, c + Vec2::new(-s * 0.03, s * 0.34), s * 0.18, s * 0.055, 0.0, body_fill, outline);
            fill_ellipse(p, c + Vec2::new(-s * 0.20, s * 0.05), s * 0.09, s * 0.12, 0.15, body_fill, outline);
        }
        Tile::Sphere => {
            shaded_sphere(
                p,
                c + Vec2::new(0.0, 0.0),
                s * 0.40,
                Color32::from_rgb(0xEF, 0xF3, 0xFA),
                Color32::from_rgb(0xB4, 0xBE, 0xCE),
                Color32::from_rgb(0x6A, 0x76, 0x8C),
            );
            p.circle_stroke(
                c,
                s * 0.40,
                Stroke::new(1.2, Color32::from_rgb(0x7A, 0x86, 0x9C)),
            );
        }
        Tile::Plane => {
            let top_left = c + Vec2::new(-s * 0.26, -s * 0.22);
            let top_right = c + Vec2::new(s * 0.24, -s * 0.24);
            let bottom_right = c + Vec2::new(s * 0.34, s * 0.26);
            let bottom_left = c + Vec2::new(-s * 0.34, s * 0.24);
            let outline = Stroke::new(1.5, Color32::from_rgb(0x7E, 0x8A, 0xA0));
            // stepped bands create a soft vertical gradient
            let bands = 8;
            for i in 0..bands {
                let t0 = i as f32 / bands as f32;
                let t1 = (i + 1) as f32 / bands as f32;
                let mix = |a: Pos2, b: Pos2, t: f32| Pos2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                let quad = vec![
                    mix(top_left, bottom_left, t0),
                    mix(top_right, bottom_right, t0),
                    mix(top_right, bottom_right, t1),
                    mix(top_left, bottom_left, t1),
                ];
                let fill = lerp_color(
                    Color32::from_rgb(0xD4, 0xDC, 0xE9),
                    Color32::from_rgb(0x8E, 0x9A, 0xB0),
                    t0,
                );
                p.add(Shape::convex_polygon(quad, fill, Stroke::NONE));
            }
            p.add(Shape::closed_line(
                vec![top_left, top_right, bottom_right, bottom_left],
                outline,
            ));
            thick_line(p, top_left, top_right, 2.0, Color32::from_rgb(0xE8, 0xED, 0xF5));
        }
    }
}
