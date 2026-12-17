use crate::model::Tool;
use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::f32::consts::TAU;

const OUTLINE: Color32 = Color32::from_rgb(0x86, 0x93, 0xAA);
const DARK: Color32 = Color32::from_rgb(0x8A, 0x96, 0xAA);
const BLUE_LIGHT: Color32 = Color32::from_rgb(0x3A, 0xA6, 0xE0);
const BLUE_DARK: Color32 = Color32::from_rgb(0x24, 0x78, 0xB0);

fn alpha_col(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), ((c.a() as f32) * a.clamp(0.0, 1.0)) as u8)
}

fn ring_points(center: Pos2, radius: f32, n: usize) -> Vec<Pos2> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * TAU;
            Pos2::new(center.x + a.cos() * radius, center.y + a.sin() * radius)
        })
        .collect()
}

/// Smooth radial gradient disc built from a triangle mesh:
/// highlight colour at `focus`, `mid` at 55% radius, `outer` on the rim.
fn radial_disc(p: &Painter, center: Pos2, radius: f32, focus: Pos2, inner: Color32, mid: Color32, outer: Color32) {
    let n = 44usize;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(focus, inner);
    let f_idx = 0u32;
    let r1 = radius * 0.55;
    let ring1_pts = ring_points(center, r1, n);
    let ring2_pts = ring_points(center, radius, n);
    let r1_start = 1u32;
    for pt in &ring1_pts {
        mesh.colored_vertex(*pt, mid);
    }
    let r2_start = r1_start + n as u32;
    for pt in &ring2_pts {
        mesh.colored_vertex(*pt, outer);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let a1 = r1_start + i as u32;
        let b1 = r1_start + j as u32;
        let a2 = r2_start + i as u32;
        let b2 = r2_start + j as u32;
        mesh.add_triangle(f_idx, a1, b1);
        mesh.add_triangle(a1, a2, b2);
        mesh.add_triangle(a1, b2, b1);
    }
    p.add(Shape::mesh(mesh));
}

fn ellipse_pts(center: Pos2, rx: f32, ry: f32, rot: f32, n: usize) -> Vec<Pos2> {
    let (s, c) = rot.sin_cos();
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * TAU;
            let x = a.cos() * rx;
            let y = a.sin() * ry;
            Pos2::new(center.x + x * c - y * s, center.y + x * s + y * c)
        })
        .collect()
}

fn rounded_plus(p: &Painter, c: Pos2, half: f32, thick: f32, radius: f32, color: Color32) {
    let h = Rect::from_center_size(c, Vec2::new(half * 2.0, thick));
    let v = Rect::from_center_size(c, Vec2::new(thick, half * 2.0));
    p.rect_filled(h, radius, color);
    p.rect_filled(v, radius, color);
}

struct SphereTones {
    halo: Color32,
    edge: Color32,
    mid: Color32,
    inner: Color32,
    dot: Color32,
    focus_shift: Vec2,
}

fn clay_ball(p: &Painter, c: Pos2, k: f32, tones: &SphereTones) {
    // dark backing disc peeking out on the upper-left
    p.circle_filled(c + Vec2::new(-1.5, -1.4) * k, 18.9 * k, tones.halo);
    // orbit ring behind the sphere, visible on the right and bottom
    let orbit_c = c + Vec2::new(2.8, 2.4) * k;
    p.add(Shape::closed_line(
        ring_points(orbit_c, 18.6 * k, 56),
        Stroke::new(1.55 * k, tones.halo),
    ));
    let sc = c + Vec2::new(0.6, 0.5) * k;
    let focus = sc + tones.focus_shift * k;
    radial_disc(p, sc, 17.4 * k, focus, tones.inner, tones.mid, tones.edge);
    // highlight dot upper-left
    p.circle_filled(c + Vec2::new(-4.6, -6.2) * k, 3.0 * k, tones.dot);
    // faint inner rim shadow
    p.circle_stroke(sc, 17.3 * k, Stroke::new(0.9 * k, alpha_col(tones.halo, 0.55)));
}

fn clay_tones() -> SphereTones {
    SphereTones {
        halo: Color32::from_rgb(0x6C, 0x78, 0x8E),
        edge: Color32::from_rgb(0x84, 0x90, 0xA6),
        mid: Color32::from_rgb(0xB4, 0xBE, 0xCE),
        inner: Color32::from_rgb(0xDC, 0xE3, 0xEE),
        dot: Color32::from_rgba_unmultiplied(0xF6, 0xF9, 0xFF, 215),
        focus_shift: Vec2::new(1.4, 1.2),
    }
}

pub fn draw_tool_icon(p: &Painter, tool: Tool, rect: Rect, enabled: bool) {
    if matches!(tool, Tool::Export | Tool::Print) {
        crate::icons::draw_tool_icon_legacy(p, tool, rect, enabled);
        return;
    }
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let k = s / 43.0;
    let a = |col: Color32| if enabled { col } else { alpha_col(col, 0.65) };
    let clay = clay_tones();

    match tool {
        Tool::Import => {
            // FUN_140395d30 icon key "import": chunky rounded plus, two grey tones with a
            // cross-shaped highlight in the middle.
            rounded_plus(p, c + Vec2::new(0.0, 0.25) * k, 19.0 * k, 15.6 * k, 3.4 * k, a(Color32::from_rgb(0x5E, 0x6A, 0x80)));
            rounded_plus(p, c, 18.6 * k, 15.0 * k, 3.1 * k, a(DARK));
            rounded_plus(p, c, 15.4 * k, 9.2 * k, 2.1 * k, a(Color32::from_rgb(0xAE, 0xB9, 0xCA)));
            rounded_plus(p, c, 14.8 * k, 8.4 * k, 1.8 * k, a(Color32::from_rgb(0xA3, 0xAE, 0xC0)));
            // bright bevel lines along the vertical and horizontal axes
            let hi = a(Color32::from_rgb(0xCF, 0xD8, 0xE6));
            p.line_segment(
                [c + Vec2::new(-0.9, -13.1) * k, c + Vec2::new(-0.9, 13.1) * k],
                Stroke::new(1.1 * k, hi),
            );
            p.line_segment(
                [c + Vec2::new(-13.1, -0.9) * k, c + Vec2::new(13.1, -0.9) * k],
                Stroke::new(1.1 * k, hi),
            );
            let lo = a(Color32::from_rgb(0x7C, 0x88, 0x9E));
            p.line_segment(
                [c + Vec2::new(1.2, -13.1) * k, c + Vec2::new(1.2, 13.1) * k],
                Stroke::new(0.9 * k, lo),
            );
            p.line_segment(
                [c + Vec2::new(-13.1, 1.2) * k, c + Vec2::new(13.1, 1.2) * k],
                Stroke::new(0.9 * k, lo),
            );
        }
        Tool::Shapes => {
            let mut tones = clay;
            tones.halo = a(tones.halo);
            tones.edge = a(tones.edge);
            tones.mid = a(tones.mid);
            tones.inner = a(tones.inner);
            tones.dot = a(tones.dot);
            clay_ball(p, c, k, &tones);
            // sculpted oval lump near the bottom-left of the sphere
            let lump_c = c + Vec2::new(-2.6, 4.6) * k;
            let lump = ellipse_pts(lump_c, 7.6 * k, 5.0 * k, -0.34, 34);
            p.add(Shape::convex_polygon(
                lump,
                a(Color32::from_rgb(0xAA, 0xB5, 0xC7)),
                Stroke::new(1.5 * k, a(Color32::from_rgb(0x7A, 0x86, 0x9C))),
            ));
        }
        Tool::Select => {
            // paper-plane cursor pointing up-right
            let pts = vec![
                c + Vec2::new(19.0, -19.5) * k,
                c + Vec2::new(-19.0, 1.8) * k,
                c + Vec2::new(-2.4, 5.6) * k,
                c + Vec2::new(0.6, 20.0) * k,
                c + Vec2::new(6.6, 5.0) * k,
            ];
            p.add(Shape::convex_polygon(
                pts.clone(),
                a(Color32::from_rgb(0xDC, 0xE3, 0xEE)),
                Stroke::new(2.4 * k, a(OUTLINE)),
            ));
            // centre fold line
            p.line_segment(
                [c + Vec2::new(-9.6, 1.4) * k, c + Vec2::new(12.2, -9.5) * k],
                Stroke::new(2.0 * k, a(Color32::from_rgb(0x93, 0x9F, 0xB5))),
            );
            // dark crease from the notch down to the tail
            p.line_segment(
                [c + Vec2::new(-2.2, 5.0) * k, c + Vec2::new(0.6, 18.5) * k],
                Stroke::new(1.6 * k, a(OUTLINE)),
            );
        }
        Tool::Sculpt => {
            let mut tones = clay;
            tones.halo = a(tones.halo);
            tones.edge = a(tones.edge);
            tones.mid = a(tones.mid);
            tones.inner = a(tones.inner);
            tones.dot = a(tones.dot);
            clay_ball(p, c, k, &tones);
            // paintbrush handle and ferrule entering from the upper right
            let end = c + Vec2::new(17.4, -17.0) * k;
            let mid = c + Vec2::new(6.0, -5.6) * k;
            let tip = c + Vec2::new(-5.2, 5.4) * k;
            p.line_segment([mid, tip], Stroke::new(3.6 * k, a(Color32::from_rgb(0xE2, 0xE8, 0xF2))));
            p.line_segment(
                [end, mid],
                Stroke::new(5.6 * k, a(Color32::from_rgb(0x8B, 0x6C, 0x4C))),
            );
            p.circle_filled(end, 2.9 * k, a(Color32::from_rgb(0x6F, 0x55, 0x3B)));
            p.line_segment(
                [mid + Vec2::new(0.2, 0.9) * k, tip + Vec2::new(0.2, 0.9) * k],
                Stroke::new(1.1 * k, a(Color32::from_rgb(0xF5, 0xF8, 0xFF))),
            );
        }
        Tool::Stamp => {
            let mut tones = clay;
            tones.halo = a(tones.halo);
            tones.edge = a(tones.edge);
            tones.mid = a(tones.mid);
            tones.inner = a(tones.inner);
            tones.dot = a(tones.dot);
            clay_ball(p, c, k, &tones);
            // soft secondary highlight blob on the lower-left
            p.circle_filled(
                c + Vec2::new(-6.4, 4.6) * k,
                3.1 * k,
                a(Color32::from_rgba_unmultiplied(0xEC, 0xF1, 0xF8, 140)),
            );
            // blue angled stamp body, grey knob and dark blue base bar
            let handle_a = c + Vec2::new(-5.6, 1.8) * k;
            let handle_b = c + Vec2::new(4.8, -4.4) * k;
            p.line_segment([handle_a, handle_b], Stroke::new(7.2 * k, a(BLUE_LIGHT)));
            let knob = c + Vec2::new(-10.4, 3.4) * k;
            p.circle_filled(knob, 4.4 * k, a(Color32::from_rgb(0xB4, 0xBE, 0xCE)));
            p.circle_stroke(knob, 4.4 * k, Stroke::new(0.8 * k, alpha_col(OUTLINE, 0.7)));
            let base_a = c + Vec2::new(-9.6, 9.0) * k;
            let base_b = c + Vec2::new(3.0, 8.0) * k;
            p.line_segment([base_a, base_b], Stroke::new(4.6 * k, a(BLUE_DARK)));
        }
        Tool::Edit => {
            let mut tones = clay;
            tones.halo = a(tones.halo);
            tones.edge = a(tones.edge);
            tones.mid = a(tones.mid);
            tones.inner = a(tones.inner);
            tones.dot = a(tones.dot);
            clay_ball(p, c, k, &tones);
            // lifted wireframe quad patch on the upper right
            let q = [
                c + Vec2::new(1.4, -18.8) * k,
                c + Vec2::new(20.2, -9.0) * k,
                c + Vec2::new(16.6, 11.4) * k,
                c + Vec2::new(-2.4, 2.0) * k,
            ];
            p.add(Shape::convex_polygon(
                q.to_vec(),
                a(Color32::from_rgb(0xC2, 0xCC, 0xDC)),
                Stroke::new(2.2 * k, a(Color32::from_rgb(0x2B, 0x34, 0x46))),
            ));
            let line_col = a(Color32::from_rgb(0x2B, 0x34, 0x46));
            p.line_segment([q[0], q[2]], Stroke::new(1.6 * k, line_col));
            p.line_segment([q[1], q[3]], Stroke::new(1.6 * k, line_col));
        }
        Tool::Analysis => {
            let r = 18.4 * k;
            p.circle_filled(c, r, a(Color32::from_rgb(0xDC, 0xE3, 0xEE)));
            let stroke_outer = Stroke::new(1.8 * k, a(BLUE_DARK));
            p.circle_stroke(c, r, stroke_outer);
            // meridian ellipses and centre meridian
            for rx in [5.6f32, 11.0] {
                let pts = ellipse_pts(c, rx * k, r, 0.0, 40);
                p.add(Shape::closed_line(pts, Stroke::new(1.5 * k, a(BLUE_LIGHT))));
            }
            p.line_segment(
                [c + Vec2::new(0.0, -r), c + Vec2::new(0.0, r)],
                Stroke::new(1.5 * k, a(BLUE_DARK)),
            );
            // latitude lines
            for fy in [-0.52f32, 0.0, 0.52] {
                let y = fy * r;
                let half = (r * r - y * y).max(0.0).sqrt();
                p.line_segment(
                    [c + Vec2::new(-half, y), c + Vec2::new(half, y)],
                    Stroke::new(if fy == 0.0 { 1.8 } else { 1.5 } * k, a(BLUE_LIGHT)),
                );
            }
            // outer curved ribs near top and bottom
            for sign in [-1.0f32, 1.0] {
                let rib = ellipse_pts(c + Vec2::new(0.0, sign * 3.0) * k, r * 0.98, r * 0.74, 0.0, 40);
                let take: Vec<Pos2> = rib
                    .into_iter()
                    .filter(|pt| (pt.y - c.y) * sign > 5.8 * k)
                    .collect();
                if take.len() > 2 {
                    p.add(Shape::line(take, Stroke::new(1.3 * k, a(BLUE_LIGHT))));
                }
            }
        }
        Tool::Shaders => {
            let tones = SphereTones {
                halo: a(Color32::from_rgb(0x6C, 0x78, 0x8E)),
                edge: a(Color32::from_rgb(0x64, 0x70, 0x86)),
                mid: a(Color32::from_rgb(0xA4, 0xAF, 0xC2)),
                inner: a(Color32::from_rgb(0xF2, 0xF6, 0xFC)),
                dot: a(Color32::from_rgb(0xFF, 0xFF, 0xFF)),
                focus_shift: Vec2::new(1.0, 1.6),
            };
            clay_ball(p, c, k, &tones);
        }
        Tool::Export | Tool::Print => {}
    }
}
