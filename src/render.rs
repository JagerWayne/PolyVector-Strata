use crate::model::ModelKind;
use crate::theme::{DEFAULT_ACTIVE_SHADER, DEFAULT_WIREFRAME_WIDTH};
use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke};
use std::f32::consts::{PI, TAU};

type V3 = [f32; 3];

#[derive(Clone)]
pub struct Mesh {
    pub verts: Vec<V3>,
    pub tris: Vec<[usize; 3]>,
    pub normals: Vec<V3>,
    /// Optional per-triangle preview colour (selection, overhang markers, …).
    pub face_tint: Vec<Option<[u8; 3]>>,
}

impl Mesh {
    pub fn recompute_normals(&mut self) {
        self.normals = compute_normals(self);
        if self.face_tint.len() != self.tris.len() {
            self.face_tint.resize(self.tris.len(), None);
        }
    }

    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for v in &self.verts {
            for i in 0..3 {
                lo[i] = lo[i].min(v[i]);
                hi[i] = hi[i].max(v[i]);
            }
        }
        if self.verts.is_empty() {
            return ([0.0; 3], [0.0; 3]);
        }
        (lo, hi)
    }

    /// Fit an imported mesh into the preview scene: centre it and scale its
    /// largest extent to `target_extent`.
    pub fn normalize_in_place(&mut self, target_extent: f32) {
        let (lo, hi) = self.bounds();
        let center = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
        let extent = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(hi[2] - lo[2]);
        let scale = if extent > 1e-6 { target_extent / extent } else { 1.0 };
        for v in &mut self.verts {
            for i in 0..3 {
                v[i] = (v[i] - center[i]) * scale;
            }
        }
        self.recompute_normals();
    }
}

impl Mesh {
    fn push_ellipsoid(&mut self, center: V3, radii: V3, lat: usize, lon: usize, tilt_z: f32, tilt_x: f32) {
        let base = self.verts.len();
        let (sz, cz) = tilt_z.sin_cos();
        let (sx, cx) = tilt_x.sin_cos();
        let place = |x: f32, y: f32, z: f32| -> V3 {
            let y1 = y * cx - z * sx;
            let z1 = y * sx + z * cx;
            let x2 = x * cz - y1 * sz;
            let y2 = x * sz + y1 * cz;
            [center[0] + x2, center[1] + y2, center[2] + z1]
        };
        let lat = lat.max(3);
        let lon = lon.max(3);
        // rings between the two unique poles (watertight sphere, no open pole holes)
        for i in 1..lat {
            let theta = i as f32 / lat as f32 * PI;
            let (st, ct) = theta.sin_cos();
            for j in 0..lon {
                let phi = j as f32 / lon as f32 * TAU;
                self.verts.push(place(
                    radii[0] * st * phi.cos(),
                    radii[1] * ct,
                    radii[2] * st * phi.sin(),
                ));
            }
        }
        let top = self.verts.len();
        self.verts.push(place(0.0, radii[1], 0.0));
        let bottom = self.verts.len();
        self.verts.push(place(0.0, -radii[1], 0.0));
        let rings = lat - 1;
        for j in 0..lon {
            let jn = (j + 1) % lon;
            self.tris.push([top, base + jn, base + j]);
            let last = base + (rings - 1) * lon;
            self.tris.push([bottom, last + jn, last + j]);
        }
        for r in 0..rings.saturating_sub(1) {
            for j in 0..lon {
                let jn = (j + 1) % lon;
                let a = base + r * lon + j;
                let b = base + r * lon + jn;
                let c = base + (r + 1) * lon + j;
                let d = base + (r + 1) * lon + jn;
                self.tris.push([a, b, c]);
                self.tris.push([b, d, c]);
            }
        }
    }
}

pub fn build_mesh(kind: ModelKind) -> Mesh {
    let mut mesh = Mesh {
        verts: Vec::new(),
        tris: Vec::new(),
        normals: Vec::new(),
        face_tint: Vec::new(),
    };
    match kind {
        ModelKind::Sphere => {
            mesh.push_ellipsoid([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], 20, 28, 0.0, 0.0);
        }
        ModelKind::Plane => {
            let n = 7usize;
            let size = 2.2f32;
            for iz in 0..=n {
                for ix in 0..=n {
                    let x = -size * 0.5 + size * ix as f32 / n as f32;
                    let z = -size * 0.5 + size * iz as f32 / n as f32;
                    mesh.verts.push([x, 0.0, z]);
                }
            }
            let row = n + 1;
            for iz in 0..n {
                for ix in 0..n {
                    let a = iz * row + ix;
                    let b = a + 1;
                    let c = a + row;
                    let d = c + 1;
                    mesh.tris.push([a, c, b]);
                    mesh.tris.push([b, c, d]);
                }
            }
        }
        ModelKind::Bunny => {
            // Original stylised bunny built from clay-like ellipsoids (not copied geometry).
            mesh.push_ellipsoid([0.0, 0.02, -0.05], [0.60, 0.52, 0.72], 11, 16, 0.0, 0.0);
            mesh.push_ellipsoid([0.0, -0.05, -0.22], [0.64, 0.56, 0.56], 10, 16, 0.0, 0.0);
            mesh.push_ellipsoid([0.0, 0.52, 0.52], [0.36, 0.34, 0.40], 10, 16, 0.0, 0.0);
            mesh.push_ellipsoid([0.0, -0.25, 0.50], [0.22, 0.24, 0.30], 8, 12, 0.0, 0.0);
            mesh.push_ellipsoid([-0.20, 1.06, 0.38], [0.105, 0.42, 0.075], 10, 10, 0.18, 0.0);
            mesh.push_ellipsoid([0.16, 1.08, 0.34], [0.10, 0.42, 0.075], 10, 10, -0.10, 0.12);
            mesh.push_ellipsoid([0.0, 0.05, -0.80], [0.18, 0.18, 0.16], 8, 10, 0.0, 0.0);
            mesh.push_ellipsoid([-0.34, -0.43, -0.05], [0.20, 0.12, 0.46], 8, 12, 0.0, 0.0);
            mesh.push_ellipsoid([0.34, -0.43, -0.05], [0.20, 0.12, 0.46], 8, 12, 0.0, 0.0);
        }
    }
    mesh.normals = compute_normals(&mesh);
    mesh
}

fn compute_normals(mesh: &Mesh) -> Vec<V3> {
    let mut normals = vec![[0.0f32; 3]; mesh.verts.len()];
    for tri in &mesh.tris {
        let a = mesh.verts[tri[0]];
        let b = mesh.verts[tri[1]];
        let c = mesh.verts[tri[2]];
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        for idx in tri {
            normals[*idx][0] += n[0];
            normals[*idx][1] += n[1];
            normals[*idx][2] += n[2];
        }
    }
    for n in &mut normals {
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if len > 1e-9 {
            n[0] /= len;
            n[1] /= len;
            n[2] /= len;
        } else {
            *n = [0.0, 1.0, 0.0];
        }
    }
    normals
}

#[allow(dead_code)]
pub fn ground_height(kind: ModelKind) -> f32 {
    match kind {
        ModelKind::Sphere => -1.03,
        ModelKind::Plane => -0.01,
        ModelKind::Bunny => -0.56,
    }
}

pub fn default_view(kind: ModelKind) -> (f32, f32, f32) {
    // (yaw, pitch, target_y)
    match kind {
        ModelKind::Sphere => (-0.35, 0.18, 0.0),
        ModelKind::Plane => (-0.55, 0.42, 0.0),
        ModelKind::Bunny => (-0.48, 0.20, 0.42),
    }
}

#[derive(Clone, Copy)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target_y: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ShaderPreset {
    pub name: &'static str,
    pub rgb: [u8; 3],
}

// Shader names are the files scanned from <root>/libraries/default_shaders
// (FUN_1404393a0). Colours are the average of the brighter 35% pixels of each
// installed PNG thumbnail, used here as a flat clay preview colour.
// FUN_140455950 defaults ActiveShaderV2 to the built-in "//PHONG" shader
// (defined in FUN_14055bea0 with phong.vert / phong.frag); the clay swatch is
// the closest installed preview stand-in for that Phong material.
pub const DEFAULT_SHADER_ID: &str = DEFAULT_ACTIVE_SHADER;
// All built-in shader ids registered by FUN_14055bea0 (0x14055bea0), in order.
pub const BUILTIN_SHADER_IDS: [&str; 8] = [
    "//PHONG",
    "//TEXTURED",
    "//TEXTURED_UNLIT",
    "//TEXTURED_TILED",
    "//OVERHANG",
    "//XRAY",
    "//UVCHECKER",
    "//IMAGELIGHT",
];
pub const DEFAULT_SHADER_NAME: &str = "clay";
pub const SHADERS: [ShaderPreset; 22] = [
    ShaderPreset { name: "blue_clay", rgb: [120, 149, 177] },
    ShaderPreset { name: "BlueMetal", rgb: [1, 99, 157] },
    ShaderPreset { name: "bronze", rgb: [180, 126, 101] },
    ShaderPreset { name: "clay", rgb: [177, 148, 120] },
    ShaderPreset { name: "colour", rgb: [143, 119, 179] },
    ShaderPreset { name: "GreenResin", rgb: [112, 141, 41] },
    ShaderPreset { name: "green_clay", rgb: [125, 177, 120] },
    ShaderPreset { name: "GreyResin", rgb: [100, 107, 112] },
    ShaderPreset { name: "IntenseBlue", rgb: [6, 109, 147] },
    ShaderPreset { name: "Lavender", rgb: [128, 109, 147] },
    ShaderPreset { name: "LightBlueGloss", rgb: [214, 223, 226] },
    ShaderPreset { name: "OrangeGloss", rgb: [161, 122, 0] },
    ShaderPreset { name: "red_clay", rgb: [179, 119, 126] },
    ShaderPreset { name: "redcandy", rgb: [255, 69, 58] },
    ShaderPreset { name: "RedDarkness", rgb: [248, 172, 154] },
    ShaderPreset { name: "RedResin", rgb: [159, 76, 93] },
    ShaderPreset { name: "reflection", rgb: [207, 214, 220] },
    ShaderPreset { name: "Shader4", rgb: [161, 162, 157] },
    ShaderPreset { name: "silver", rgb: [228, 228, 228] },
    ShaderPreset { name: "TarnishGold", rgb: [175, 153, 106] },
    ShaderPreset { name: "teal_clay", rgb: [120, 177, 173] },
    ShaderPreset { name: "wireframe", rgb: [255, 255, 255] },
];

pub fn default_shader_index() -> usize {
    debug_assert_eq!(DEFAULT_SHADER_ID, BUILTIN_SHADER_IDS[0]);
    SHADERS
        .iter()
        .position(|s| s.name == DEFAULT_SHADER_NAME)
        .unwrap_or(0)
}

fn rotate(p: V3, yaw: f32, pitch: f32, target_y: f32) -> V3 {
    let y = p[1] - target_y;
    let (sy, cy) = yaw.sin_cos();
    let x1 = p[0] * cy + p[2] * sy;
    let z1 = -p[0] * sy + p[2] * cy;
    let (sp, cp) = pitch.sin_cos();
    let y2 = y * cp - z1 * sp;
    let z2 = y * sp + z1 * cp;
    [x1, y2, z2]
}

const REF_DIST: f32 = 6.2;

fn ortho_scale(rect: Rect, dist: f32) -> f32 {
    rect.height() * 0.281 * (REF_DIST / dist)
}

fn project_point(p: V3, camera: &Camera, rect: Rect, ortho: bool, target_y: f32) -> Option<Pos2> {
    let r = rotate(p, camera.yaw, camera.pitch, target_y);
    if ortho {
        let k = ortho_scale(rect, camera.dist);
        return Some(Pos2::new(rect.center().x + r[0] * k, rect.center().y - r[1] * k));
    }
    let depth = camera.dist - r[2];
    if depth < 0.25 {
        return None;
    }
    let factor = (rect.height() * 0.5) / (16.0f32.to_radians().tan());
    let k = factor / depth;
    Some(Pos2::new(rect.center().x + r[0] * k, rect.center().y - r[1] * k))
}

pub struct SceneOptions {
    pub show_grid: bool,
    pub show_printer_bed: bool,
    pub ortho: bool,
    pub base_color: [u8; 3],
}

// Subtle starfield backdrop requested for the model view (PolyVector Strata).
const STARFIELD_SEED: u32 = 0x5354_4152;
const STARFIELD_FIELD_COUNT: usize = 360;
const STARFIELD_BAND_COUNT: usize = 260;
const STARFIELD_MARGIN: f32 = 40.0;
const STARFIELD_BAND_ANGLE: f32 = -0.42;
const STARFIELD_PARALLAX_X: f32 = 18.0;
const STARFIELD_PARALLAX_Y: f32 = 12.0;
const STARFIELD_TINTS: [(u8, u8, u8); 5] = [
    (188, 208, 250),
    (226, 233, 246),
    (246, 224, 202),
    (198, 190, 248),
    (178, 220, 232),
];

fn star_hash(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x & 0x00ff_ffff) as f32 / 0x0100_0000u32 as f32
}

fn soft_blob(p: &Painter, center: Pos2, radius: f32, rgb: (u8, u8, u8), alpha: u8) {
    if radius <= 0.5 || alpha == 0 {
        return;
    }
    let n = 36usize;
    let mut mesh = egui::Mesh::default();
    let inner = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, alpha);
    let mid = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, (alpha as f32 * 0.45) as u8);
    let outer = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, 0);
    mesh.colored_vertex(center, inner);
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        mesh.colored_vertex(center + egui::vec2(a.cos() * radius * 0.55, a.sin() * radius * 0.55), mid);
    }
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        mesh.colored_vertex(center + egui::vec2(a.cos() * radius, a.sin() * radius), outer);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let a1 = 1 + i as u32;
        let b1 = 1 + j as u32;
        let a2 = 1 + n as u32 + i as u32;
        let b2 = 1 + n as u32 + j as u32;
        mesh.add_triangle(0, a1, b1);
        mesh.add_triangle(a1, a2, b2);
        mesh.add_triangle(a1, b2, b1);
    }
    p.add(Shape::mesh(mesh));
}

fn draw_star(p: &Painter, pos: Pos2, radius: f32, rgb: (u8, u8, u8), alpha: u8, glint: bool) {
    if glint {
        let glow = Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, (alpha as f32 * 0.14) as u8);
        p.circle_filled(pos, radius * 3.4, glow);
    }
    p.circle_filled(
        pos,
        radius,
        Color32::from_rgba_unmultiplied(rgb.0, rgb.1, rgb.2, alpha),
    );
    if glint {
        let arm = radius * 2.6 + 1.6;
        let arm_col = Color32::from_rgba_unmultiplied(216, 228, 252, (alpha as f32 * 0.22) as u8);
        let stroke = Stroke::new(0.75, arm_col);
        p.line_segment([Pos2::new(pos.x - arm, pos.y), Pos2::new(pos.x + arm, pos.y)], stroke);
        p.line_segment([Pos2::new(pos.x, pos.y - arm), Pos2::new(pos.x, pos.y + arm)], stroke);
    }
}

/// Draws a dark, low-brightness starfield over the viewport: a deep blue-black
/// gradient, faint nebula glows, uniform field stars and a soft diagonal band.
pub fn draw_starfield(painter: &Painter, rect: Rect, yaw: f32, pitch: f32) {
    let p = painter.with_clip_rect(rect);
    let w = rect.width();
    let h = rect.height();
    if w < 2.0 || h < 2.0 {
        return;
    }

    // Deep-space vertical gradient.
    let mut bg = egui::Mesh::default();
    bg.colored_vertex(rect.left_top(), Color32::from_rgb(0x05, 0x08, 0x11));
    bg.colored_vertex(rect.right_top(), Color32::from_rgb(0x06, 0x09, 0x14));
    bg.colored_vertex(rect.right_bottom(), Color32::from_rgb(0x0B, 0x11, 0x20));
    bg.colored_vertex(rect.left_bottom(), Color32::from_rgb(0x0A, 0x10, 0x1E));
    bg.add_triangle(0, 1, 2);
    bg.add_triangle(0, 2, 3);
    p.add(Shape::mesh(bg));

    // Very faint nebula clouds for depth; kept low-alpha so the stars stay subtle.
    let c = rect.center();
    let d = egui::vec2(STARFIELD_BAND_ANGLE.cos(), STARFIELD_BAND_ANGLE.sin());
    let diag = w.max(h);
    soft_blob(&p, c + d * (diag * 0.34), h * 0.58, (74, 92, 190), 26);
    soft_blob(&p, c - d * (diag * 0.30), h * 0.52, (42, 112, 132), 18);
    soft_blob(&p, c + egui::vec2(w * 0.24, -h * 0.26), h * 0.42, (108, 82, 168), 16);
    soft_blob(&p, c + egui::vec2(-w * 0.26, h * 0.25), h * 0.46, (48, 78, 156), 18);
    for k in -1..=1 {
        soft_blob(
            &p,
            c + d * (k as f32 * diag * 0.24),
            h * 0.30,
            (92, 110, 172),
            9,
        );
    }

    let span_x = w + STARFIELD_MARGIN * 2.0;
    let span_y = h + STARFIELD_MARGIN * 2.0;
    let dx = yaw * STARFIELD_PARALLAX_X;
    let dy = pitch * STARFIELD_PARALLAX_Y;

    // Uniform field stars.
    for i in 0..STARFIELD_FIELD_COUNT {
        let seed = STARFIELD_SEED ^ (i as u32).wrapping_mul(0x9e37_79b9);
        let r0 = star_hash(seed);
        let r1 = star_hash(seed.wrapping_add(0x85eb_ca6b));
        let r2 = star_hash(seed.wrapping_add(0xc2b2_ae35));
        let r3 = star_hash(seed.wrapping_add(0x27d4_eb2f));
        let x = rect.left() - STARFIELD_MARGIN + (r0 * span_x + dx).rem_euclid(span_x);
        let y = rect.top() - STARFIELD_MARGIN + (r1 * span_y + dy).rem_euclid(span_y);
        let tint = STARFIELD_TINTS[(r2 * STARFIELD_TINTS.len() as f32) as usize % STARFIELD_TINTS.len()];
        let (radius, alpha, glint) = if r2 < 0.72 {
            (0.55 + 0.45 * r3, 26.0 + 34.0 * r1, false)
        } else if r2 < 0.955 {
            (0.85 + 0.50 * r3, 44.0 + 36.0 * r1, false)
        } else {
            (1.15 + 0.50 * r3, 68.0 + 36.0 * r1, r0 > 0.45)
        };
        draw_star(&p, Pos2::new(x, y), radius, tint, alpha as u8, glint);
    }

    // Soft diagonal Milky band: dimmer, smaller stars with a gaussian-ish core.
    let perp = egui::vec2(-d.y, d.x);
    let band_span = diag * 1.35;
    let band_width = h * 0.22;
    for i in 0..STARFIELD_BAND_COUNT {
        let seed = STARFIELD_SEED ^ 0xa5a5_5a5a ^ (i as u32).wrapping_mul(0x9e37_79b9);
        let r0 = star_hash(seed);
        let r1 = star_hash(seed.wrapping_add(0x85eb_ca6b));
        let r2 = star_hash(seed.wrapping_add(0xc2b2_ae35));
        let r3 = star_hash(seed.wrapping_add(0x27d4_eb2f));
        let g = (r1 + r2 + r3) / 3.0 - 0.5;
        let along = (r0 - 0.5) * band_span + dx;
        let across = g * 2.0 * band_width + dy;
        let pos = c + d * along + perp * across;
        let x = rect.left() - STARFIELD_MARGIN + (pos.x - rect.left() + STARFIELD_MARGIN).rem_euclid(span_x);
        let y = rect.top() - STARFIELD_MARGIN + (pos.y - rect.top() + STARFIELD_MARGIN).rem_euclid(span_y);
        let tint = STARFIELD_TINTS[(r3 * 3.0) as usize % 3];
        let radius = if r2 < 0.86 { 0.45 + 0.40 * r3 } else { 0.80 + 0.45 * r3 };
        let alpha = (20.0 + 44.0 * r1 * (1.0 - (g.abs() * 1.4).min(1.0) * 0.45)) as u8;
        draw_star(&p, Pos2::new(x, y), radius, tint, alpha, false);
    }
}

pub fn draw_ground(painter: &Painter, rect: Rect, ground_y: f32, camera: &Camera, opts: &SceneOptions) {
    let gy = ground_y;
    let target_y = camera.target_y;

    if opts.show_printer_bed {
        let half = 1.35f32;
        let corners = [
            [-half, gy + 0.004, -half],
            [half, gy + 0.004, -half],
            [half, gy + 0.004, half],
            [-half, gy + 0.004, half],
        ];
        let pts: Vec<Pos2> = corners
            .iter()
            .filter_map(|c| project_point(*c, camera, rect, opts.ortho, target_y))
            .collect();
        if pts.len() == 4 {
            painter.add(Shape::convex_polygon(
                pts.clone(),
                Color32::from_rgba_unmultiplied(200, 210, 220, 16),
                Stroke::new(1.2, Color32::from_rgba_unmultiplied(190, 200, 210, 95)),
            ));
            // corner brackets
            for i in 0..4 {
                let a = pts[i];
                let b = pts[(i + 1) % 4];
                let c = pts[(i + 3) % 4];
                let ab = (b - a).normalized() * 0.22;
                let ac = (c - a).normalized() * 0.22;
                painter.line_segment([a, a + ab], Stroke::new(2.2, Color32::from_rgba_unmultiplied(230, 235, 240, 140)));
                painter.line_segment([a, a + ac], Stroke::new(2.2, Color32::from_rgba_unmultiplied(230, 235, 240, 140)));
            }
        }
    }

    if opts.show_grid {
        let extent = 3.2f32;
        let step = 0.4f32;
        let n = (extent / step).round() as i32;
        for i in -n..=n {
            let t = i as f32 * step;
            let major = i % 5 == 0;
            let alpha = if major { 46 } else { 26 };
            let col = Color32::from_rgba_unmultiplied(235, 232, 228, alpha);
            let p1 = [-extent, gy, t];
            let p2 = [extent, gy, t];
            if let (Some(a), Some(b)) = (
                project_point(p1, camera, rect, opts.ortho, target_y),
                project_point(p2, camera, rect, opts.ortho, target_y),
            ) {
                painter.line_segment([a, b], Stroke::new(1.0, col));
            }
            let q1 = [t, gy, -extent];
            let q2 = [t, gy, extent];
            if let (Some(a), Some(b)) = (
                project_point(q1, camera, rect, opts.ortho, target_y),
                project_point(q2, camera, rect, opts.ortho, target_y),
            ) {
                painter.line_segment([a, b], Stroke::new(1.0, col));
            }
        }
    }
}

/// Software z-buffer rasteriser: renders the smooth-shaded mesh into a transparent
/// viewport-sized image so overlapping shapes occlude each other correctly.
pub fn rasterize_model(
    mesh: &Mesh,
    camera: &Camera,
    opts: &SceneOptions,
    vp: Rect,
    ppp: f32,
) -> egui::ColorImage {
    let w_px = (vp.width() * ppp).round().max(1.0) as usize;
    let h_px = (vp.height() * ppp).round().max(1.0) as usize;
    let mut pixels = vec![Color32::TRANSPARENT; w_px * h_px];
    let mut zbuf = vec![f32::NEG_INFINITY; w_px * h_px];

    let light = {
        let l = [-0.36f32, 0.62, 0.70];
        let len = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
        [l[0] / len, l[1] / len, l[2] / len]
    };
    let factor = (vp.height() * 0.5) / (16.0f32.to_radians().tan());
    let ortho_k = ortho_scale(vp, camera.dist);
    let cx = vp.width() * 0.5;
    let cy = vp.height() * 0.5;

    let view_verts: Vec<V3> = mesh
        .verts
        .iter()
        .map(|p| rotate(*p, camera.yaw, camera.pitch, camera.target_y))
        .collect();
    let view_normals: Vec<V3> = mesh
        .normals
        .iter()
        .map(|n| rotate(*n, camera.yaw, camera.pitch, 0.0))
        .collect();

    let mut sx = vec![0.0f32; mesh.verts.len()];
    let mut sy = vec![0.0f32; mesh.verts.len()];
    let mut invw = vec![0.0f32; mesh.verts.len()];
    let mut valid = vec![true; mesh.verts.len()];
    for (i, v) in view_verts.iter().enumerate() {
        if opts.ortho {
            sx[i] = (cx + v[0] * ortho_k) * ppp;
            sy[i] = (cy - v[1] * ortho_k) * ppp;
            invw[i] = -v[2];
        } else {
            let depth = camera.dist - v[2];
            if depth < 0.25 {
                valid[i] = false;
                continue;
            }
            let k = factor / depth;
            sx[i] = (cx + v[0] * k) * ppp;
            sy[i] = (cy - v[1] * k) * ppp;
            invw[i] = 1.0 / depth;
        }
    }

    let shade_color = |normal: V3, flip: f32, base: [u8; 3]| -> [f32; 3] {
        let n = [normal[0] * flip, normal[1] * flip, normal[2] * flip];
        let dot = (n[0] * light[0] + n[1] * light[1] + n[2] * light[2]).max(0.0);
        let shade = 0.24 + 0.76 * dot;
        [base[0] as f32 * shade, base[1] as f32 * shade, base[2] as f32 * shade]
    };

    for (tri_idx, tri) in mesh.tris.iter().enumerate() {
        let (ia, ib, ic) = (tri[0], tri[1], tri[2]);
        if !valid[ia] || !valid[ib] || !valid[ic] {
            continue;
        }
        let tri_base = mesh
            .face_tint
            .get(tri_idx)
            .and_then(|t| *t)
            .unwrap_or(opts.base_color);
        let (ax, ay) = (sx[ia], sy[ia]);
        let (bx, by) = (sx[ib], sy[ib]);
        let (cx2, cy2) = (sx[ic], sy[ic]);
        let area = (bx - ax) * (cy2 - ay) - (by - ay) * (cx2 - ax);
        if area.abs() < 1e-6 {
            continue;
        }
        let (va, vb, vc) = (view_verts[ia], view_verts[ib], view_verts[ic]);
        let e1 = [vb[0] - va[0], vb[1] - va[1], vb[2] - va[2]];
        let e2 = [vc[0] - va[0], vc[1] - va[1], vc[2] - va[2]];
        let mut n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if len < 1e-9 {
            continue;
        }
        n = [n[0] / len, n[1] / len, n[2] / len];
        let flip = if n[2] < 0.0 { -1.0 } else { 1.0 };
        let ca = shade_color(view_normals[ia], flip, tri_base);
        let cb = shade_color(view_normals[ib], flip, tri_base);
        let cc = shade_color(view_normals[ic], flip, tri_base);

        let min_x = ax.min(bx).min(cx2).floor().max(0.0) as usize;
        let max_x = (ax.max(bx).max(cx2).ceil() as isize).min(w_px as isize - 1);
        let min_y = ay.min(by).min(cy2).floor().max(0.0) as usize;
        let max_y = (ay.max(by).max(cy2).ceil() as isize).min(h_px as isize - 1);
        if max_x < min_x as isize || max_y < min_y as isize {
            continue;
        }
        let inv_area = 1.0 / area;
        let (wa, wb, wc) = (invw[ia], invw[ib], invw[ic]);
        for py in min_y..=max_y as usize {
            let fy = py as f32 + 0.5;
            for px in min_x..=max_x as usize {
                let fx = px as f32 + 0.5;
                let w0 = ((bx - fx) * (cy2 - fy) - (by - fy) * (cx2 - fx)) * inv_area;
                let w1 = ((cx2 - fx) * (ay - fy) - (cy2 - fy) * (ax - fx)) * inv_area;
                let w2 = 1.0 - w0 - w1;
                if w0 < -0.0005 || w1 < -0.0005 || w2 < -0.0005 {
                    continue;
                }
                let iw = w0 * wa + w1 * wb + w2 * wc;
                let idx = py * w_px + px;
                if iw > zbuf[idx] {
                    zbuf[idx] = iw;
                    let r = (w0 * ca[0] + w1 * cb[0] + w2 * cc[0]).clamp(0.0, 255.0) as u8;
                    let g = (w0 * ca[1] + w1 * cb[1] + w2 * cc[1]).clamp(0.0, 255.0) as u8;
                    let b = (w0 * ca[2] + w1 * cb[2] + w2 * cc[2]).clamp(0.0, 255.0) as u8;
                    pixels[idx] = Color32::from_rgb(r, g, b);
                }
            }
        }
    }
    egui::ColorImage::new([w_px, h_px], pixels)
}

pub fn draw_wireframe(painter: &Painter, rect: Rect, mesh: &Mesh, camera: &Camera, ortho: bool) {
    let factor = (rect.height() * 0.5) / (16.0f32.to_radians().tan());
    let ortho_k = ortho_scale(rect, camera.dist);
    let cx = rect.center().x;
    let cy = rect.center().y;
    let pts: Vec<Option<Pos2>> = mesh
        .verts
        .iter()
        .map(|p| {
            let v = rotate(*p, camera.yaw, camera.pitch, camera.target_y);
            if ortho {
                Some(Pos2::new(cx + v[0] * ortho_k, cy - v[1] * ortho_k))
            } else {
                let depth = camera.dist - v[2];
                if depth < 0.25 {
                    None
                } else {
                    let k = factor / depth;
                    Some(Pos2::new(cx + v[0] * k, cy - v[1] * k))
                }
            }
        })
        .collect();
    let edge_color = Color32::from_rgba_unmultiplied(0xC2, 0xD2, 0xEA, 150);
    let stroke = Stroke::new(DEFAULT_WIREFRAME_WIDTH, edge_color);
    for tri in &mesh.tris {
        let a = pts[tri[0]];
        let b = pts[tri[1]];
        let c = pts[tri[2]];
        if let (Some(a), Some(b)) = (a, b) {
            painter.line_segment([a, b], stroke);
        }
        if let (Some(b), Some(c)) = (b, c) {
            painter.line_segment([b, c], stroke);
        }
        if let (Some(c), Some(a)) = (c, a) {
            painter.line_segment([c, a], stroke);
        }
    }
}

// ---- Picking and projection helpers used by the interactive tools ----

#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct Pick {
    pub tri: usize,
    pub point: [f32; 3],
    pub normal: [f32; 3],
    pub bary: [f32; 3],
}

pub fn project(p: [f32; 3], camera: &Camera, rect: Rect, ortho: bool) -> Option<Pos2> {
    project_point(p, camera, rect, ortho, camera.target_y)
}

/// Inverse of `rotate` for direction vectors (no translation).
pub fn unrotate(v: [f32; 3], yaw: f32, pitch: f32) -> [f32; 3] {
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let y = v[1] * cp + v[2] * sp;
    let z1 = -v[1] * sp + v[2] * cp;
    let x = v[0] * cy - z1 * sy;
    let z = v[0] * sy + z1 * cy;
    [x, y, z]
}

pub fn camera_right(camera: &Camera) -> [f32; 3] {
    let v = unrotate([1.0, 0.0, 0.0], camera.yaw, camera.pitch);
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}

pub fn screen_ray(pos: Pos2, rect: Rect, camera: &Camera, ortho: bool) -> ([f32; 3], [f32; 3]) {
    let factor = (rect.height() * 0.5) / (16.0f32.to_radians().tan());
    let (origin_view, mut dir_view) = if ortho {
        let k = ortho_scale(rect, camera.dist);
        (
            [(pos.x - rect.center().x) / k, -(pos.y - rect.center().y) / k, 10.0f32],
            [0.0f32, 0.0, -1.0],
        )
    } else {
        (
            [0.0f32, 0.0, camera.dist],
            [
                (pos.x - rect.center().x) / factor,
                -(pos.y - rect.center().y) / factor,
                -1.0,
            ],
        )
    };
    let dl = (dir_view[0] * dir_view[0] + dir_view[1] * dir_view[1] + dir_view[2] * dir_view[2]).sqrt().max(1e-9);
    dir_view = [dir_view[0] / dl, dir_view[1] / dl, dir_view[2] / dl];
    let origin = unrotate(origin_view, camera.yaw, camera.pitch);
    let origin = [origin[0], origin[1] + camera.target_y, origin[2]];
    let dir = unrotate(dir_view, camera.yaw, camera.pitch);
    (origin, dir)
}

pub fn pick_mesh(mesh: &Mesh, pos: Pos2, rect: Rect, camera: &Camera, ortho: bool) -> Option<Pick> {
    let (o, d) = screen_ray(pos, rect, camera, ortho);
    let mut best: Option<Pick> = None;
    let mut best_t = f32::INFINITY;
    for (ti, tri) in mesh.tris.iter().enumerate() {
        let a = mesh.verts[tri[0]];
        let b = mesh.verts[tri[1]];
        let c = mesh.verts[tri[2]];
        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let pvec = [
            d[1] * e2[2] - d[2] * e2[1],
            d[2] * e2[0] - d[0] * e2[2],
            d[0] * e2[1] - d[1] * e2[0],
        ];
        let det = e1[0] * pvec[0] + e1[1] * pvec[1] + e1[2] * pvec[2];
        if det.abs() < 1e-8 {
            continue;
        }
        let inv = 1.0 / det;
        let tvec = [o[0] - a[0], o[1] - a[1], o[2] - a[2]];
        let u = (tvec[0] * pvec[0] + tvec[1] * pvec[1] + tvec[2] * pvec[2]) * inv;
        if u < -1e-4 || u > 1.0001 {
            continue;
        }
        let qvec = [
            tvec[1] * e1[2] - tvec[2] * e1[1],
            tvec[2] * e1[0] - tvec[0] * e1[2],
            tvec[0] * e1[1] - tvec[1] * e1[0],
        ];
        let v = (d[0] * qvec[0] + d[1] * qvec[1] + d[2] * qvec[2]) * inv;
        if v < -1e-4 || u + v > 1.0001 {
            continue;
        }
        let t = (e2[0] * qvec[0] + e2[1] * qvec[1] + e2[2] * qvec[2]) * inv;
        if t <= 1e-4 || t >= best_t {
            continue;
        }
        best_t = t;
        let mut n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9);
        n = [n[0] / nl, n[1] / nl, n[2] / nl];
        if n[0] * d[0] + n[1] * d[1] + n[2] * d[2] > 0.0 {
            n = [-n[0], -n[1], -n[2]];
        }
        let point = [o[0] + d[0] * t, o[1] + d[1] * t, o[2] + d[2] * t];
        best = Some(Pick {
            tri: ti,
            point,
            normal: n,
            bary: [1.0 - u - v, u, v],
        });
    }
    best
}
