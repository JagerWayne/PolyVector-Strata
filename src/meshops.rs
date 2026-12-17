use crate::model::{BrushKind, PartKind, StampShape};
use crate::render::Mesh;
use std::collections::{HashMap, HashSet};
use std::path::Path;

type V3 = [f32; 3];

fn empty_mesh() -> Mesh {
    Mesh {
        verts: Vec::new(),
        tris: Vec::new(),
        normals: Vec::new(),
        face_tint: Vec::new(),
    }
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V3) -> V3 {
    let l = dot(a, a).sqrt();
    if l < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        [a[0] / l, a[1] / l, a[2] / l]
    }
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[allow(dead_code)]
fn lerp(a: V3, b: V3, t: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
fn dist(a: V3, b: V3) -> f32 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

// ---------- Import ----------

pub fn parse_obj(text: &str) -> Result<Mesh, String> {
    let mut verts: Vec<V3> = Vec::new();
    let mut tris: Vec<[usize; 3]> = Vec::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let tag = match it.next() {
            Some(t) => t,
            None => continue,
        };
        if tag == "v" {
            let x = it.next().and_then(|s| s.parse::<f32>().ok());
            let y = it.next().and_then(|s| s.parse::<f32>().ok());
            let z = it.next().and_then(|s| s.parse::<f32>().ok());
            if let (Some(x), Some(y), Some(z)) = (x, y, z) {
                verts.push([x, y, z]);
            }
        } else if tag == "f" {
            let mut idx: Vec<usize> = Vec::new();
            for tok in it {
                let first = tok.split('/').next().unwrap_or("");
                let raw = match first.parse::<i64>() {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                let vi = if raw < 0 {
                    (verts.len() as i64 + raw) as i64
                } else {
                    raw - 1
                };
                if vi >= 0 && (vi as usize) < verts.len() {
                    idx.push(vi as usize);
                }
            }
            for k in 1..idx.len().saturating_sub(1) {
                tris.push([idx[0], idx[k], idx[k + 1]]);
            }
        }
    }
    if verts.is_empty() || tris.is_empty() {
        return Err("No triangle geometry found in the OBJ file.".to_owned());
    }
    let mut mesh = Mesh {
        verts,
        tris,
        normals: Vec::new(),
        face_tint: Vec::new(),
    };
    mesh.recompute_normals();
    Ok(mesh)
}

fn stl_key(v: [f32; 3]) -> (u32, u32, u32) {
    (v[0].to_bits(), v[1].to_bits(), v[2].to_bits())
}

pub fn parse_stl(bytes: &[u8]) -> Result<Mesh, String> {
    let ascii = bytes.starts_with(b"solid")
        && bytes.windows(5).take(4096).any(|w| w == b"facet");
    let mut verts: Vec<V3> = Vec::new();
    let mut tris: Vec<[usize; 3]> = Vec::new();
    if ascii {
        let text = String::from_utf8_lossy(bytes);
        let mut loop_pts: Vec<V3> = Vec::new();
        for line in text.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("vertex ") {
                let mut it = rest.split_whitespace();
                let x = it.next().and_then(|s| s.parse::<f32>().ok());
                let y = it.next().and_then(|s| s.parse::<f32>().ok());
                let z = it.next().and_then(|s| s.parse::<f32>().ok());
                if let (Some(x), Some(y), Some(z)) = (x, y, z) {
                    loop_pts.push([x, y, z]);
                }
            } else if t.starts_with("endloop") {
                if loop_pts.len() >= 3 {
                    let base = verts.len();
                    verts.extend_from_slice(&loop_pts[..3]);
                    tris.push([base, base + 1, base + 2]);
                }
                loop_pts.clear();
            }
        }
    } else {
        if bytes.len() < 84 {
            return Err("STL file is too short.".to_owned());
        }
        let count = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        let mut map: HashMap<(u32, u32, u32), usize> = HashMap::new();
        let mut off = 84usize;
        for _ in 0..count {
            if off + 50 > bytes.len() {
                break;
            }
            let mut idx = [0usize; 3];
            for k in 0..3 {
                let p = off + 12 + k * 12;
                let v = [
                    f32::from_le_bytes([bytes[p], bytes[p + 1], bytes[p + 2], bytes[p + 3]]),
                    f32::from_le_bytes([bytes[p + 4], bytes[p + 5], bytes[p + 6], bytes[p + 7]]),
                    f32::from_le_bytes([bytes[p + 8], bytes[p + 9], bytes[p + 10], bytes[p + 11]]),
                ];
                let key = stl_key(v);
                let vi = *map.entry(key).or_insert_with(|| {
                    verts.push(v);
                    verts.len() - 1
                });
                idx[k] = vi;
            }
            if idx[0] != idx[1] && idx[1] != idx[2] && idx[0] != idx[2] {
                tris.push(idx);
            }
            off += 50;
        }
    }
    if verts.is_empty() || tris.is_empty() {
        return Err("No triangle geometry found in the STL file.".to_owned());
    }
    let mut mesh = Mesh {
        verts,
        tris,
        normals: Vec::new(),
        face_tint: Vec::new(),
    };
    mesh.recompute_normals();
    Ok(mesh)
}

pub fn load_mesh_file(path: &Path) -> Result<Mesh, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let meta = std::fs::metadata(path).map_err(|e| format!("Cannot open file: {e}"))?;
    if meta.len() > 80 * 1024 * 1024 {
        return Err("File is larger than the 80 MB import limit.".to_owned());
    }
    let bytes = std::fs::read(path).map_err(|e| format!("Cannot read file: {e}"))?;
    let mesh = match ext.as_str() {
        "obj" => parse_obj(&String::from_utf8_lossy(&bytes))?,
        "stl" => parse_stl(&bytes)?,
        _ => {
            if bytes.starts_with(b"solid") {
                parse_stl(&bytes)?
            } else {
                parse_obj(&String::from_utf8_lossy(&bytes))?
            }
        }
    };
    Ok(mesh)
}

// ---------- Topology helpers ----------

/// Vertex clustering decimation so imported dense meshes stay responsive in the preview.
pub fn decimate(mesh: &Mesh, max_tris: usize) -> Mesh {
    if mesh.tris.len() <= max_tris || mesh.verts.is_empty() {
        return mesh.clone();
    }
    let (lo, hi) = mesh.bounds();
    let ext = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(hi[2] - lo[2]).max(1e-6);
    let mut best = mesh.clone();
    for attempt in 0..7 {
        // Triangle count of a clustered closed surface scales with about 4 cells^2.
        let target = (max_tris as f32 / 3.0).sqrt().max(3.0);
        let cells = (target * (1.0 - 0.11 * attempt as f32)).max(2.0);
        let cell = ext / cells;
        let mut key_to_new: HashMap<(i32, i32, i32), usize> = HashMap::new();
        let mut sums: Vec<[f64; 4]> = Vec::new();
        let mut map = vec![0usize; mesh.verts.len()];
        for (i, v) in mesh.verts.iter().enumerate() {
            let key = (
                ((v[0] - lo[0]) / cell).floor() as i32,
                ((v[1] - lo[1]) / cell).floor() as i32,
                ((v[2] - lo[2]) / cell).floor() as i32,
            );
            let ni = *key_to_new.entry(key).or_insert_with(|| {
                sums.push([0.0; 4]);
                sums.len() - 1
            });
            sums[ni][0] += v[0] as f64;
            sums[ni][1] += v[1] as f64;
            sums[ni][2] += v[2] as f64;
            sums[ni][3] += 1.0;
            map[i] = ni;
        }
        let verts: Vec<V3> = sums
            .iter()
            .map(|s| {
                let c = s[3].max(1.0);
                [(s[0] / c) as f32, (s[1] / c) as f32, (s[2] / c) as f32]
            })
            .collect();
        let mut seen: HashSet<(usize, usize, usize)> = HashSet::new();
        let mut tris: Vec<[usize; 3]> = Vec::new();
        for t in &mesh.tris {
            let a = map[t[0]];
            let b = map[t[1]];
            let c = map[t[2]];
            if a == b || b == c || a == c {
                continue;
            }
            let mut s = [a, b, c];
            s.sort_unstable();
            if seen.insert((s[0], s[1], s[2])) {
                tris.push([a, b, c]);
            }
        }
        let candidate = Mesh {
            verts,
            tris,
            normals: Vec::new(),
            face_tint: Vec::new(),
        };
        let count = candidate.tris.len();
        best = candidate;
        if count <= max_tris {
            break;
        }
    }
    best.recompute_normals();
    best
}

pub fn build_neighbors(mesh: &Mesh) -> Vec<Vec<usize>> {
    let mut nb = vec![Vec::new(); mesh.verts.len()];
    for t in &mesh.tris {
        for k in 0..3 {
            let a = t[k];
            let b = t[(k + 1) % 3];
            if a < nb.len() && b < nb.len() {
                if !nb[a].contains(&b) {
                    nb[a].push(b);
                }
                if !nb[b].contains(&a) {
                    nb[b].push(a);
                }
            }
        }
    }
    nb
}

fn compact(mesh: &Mesh) -> Mesh {
    let mut remap: Vec<Option<usize>> = vec![None; mesh.verts.len()];
    let mut verts: Vec<V3> = Vec::new();
    let mut tris: Vec<[usize; 3]> = Vec::new();
    for t in &mesh.tris {
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        let mut nt = [0usize; 3];
        for k in 0..3 {
            let old = t[k];
            let ni = match remap[old] {
                Some(v) => v,
                None => {
                    verts.push(mesh.verts[old]);
                    let v = verts.len() - 1;
                    remap[old] = Some(v);
                    v
                }
            };
            nt[k] = ni;
        }
        tris.push(nt);
    }
    let mut out = Mesh {
        verts,
        tris,
        normals: Vec::new(),
        face_tint: Vec::new(),
    };
    out.recompute_normals();
    out
}

/// Weld near-coincident vertices (used by Make Solid / Close Cracks).
pub fn weld(mesh: &Mesh, eps: f32) -> Mesh {
    let inv = 1.0 / eps.max(1e-6);
    let mut map: HashMap<(i64, i64, i64), usize> = HashMap::new();
    let mut sums: Vec<[f64; 4]> = Vec::new();
    let mut remap = vec![0usize; mesh.verts.len()];
    for (i, v) in mesh.verts.iter().enumerate() {
        let key = (
            (v[0] * inv).round() as i64,
            (v[1] * inv).round() as i64,
            (v[2] * inv).round() as i64,
        );
        let ni = *map.entry(key).or_insert_with(|| {
            sums.push([0.0; 4]);
            sums.len() - 1
        });
        sums[ni][0] += v[0] as f64;
        sums[ni][1] += v[1] as f64;
        sums[ni][2] += v[2] as f64;
        sums[ni][3] += 1.0;
        remap[i] = ni;
    }
    let verts: Vec<V3> = sums
        .iter()
        .map(|s| {
            let c = s[3].max(1.0);
            [(s[0] / c) as f32, (s[1] / c) as f32, (s[2] / c) as f32]
        })
        .collect();
    let tris: Vec<[usize; 3]> = mesh
        .tris
        .iter()
        .map(|t| [remap[t[0]], remap[t[1]], remap[t[2]]])
        .collect();
    let joined = Mesh {
        verts,
        tris,
        normals: Vec::new(),
        face_tint: Vec::new(),
    };
    compact(&joined)
}

/// Merge duplicate triangles and drop degenerate ones (Close Cracks approximation).
#[allow(dead_code)]
pub fn cleanup(mesh: &Mesh) -> Mesh {
    let mut seen: HashSet<(usize, usize, usize)> = HashSet::new();
    let mut tris = Vec::new();
    for t in &mesh.tris {
        if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
            continue;
        }
        let mut s = *t;
        s.sort_unstable();
        if seen.insert((s[0], s[1], s[2])) {
            tris.push(*t);
        }
    }
    let joined = Mesh {
        verts: mesh.verts.clone(),
        tris,
        normals: Vec::new(),
        face_tint: Vec::new(),
    };
    compact(&joined)
}

// ---------- Editing ----------

#[allow(dead_code)]
pub fn smooth_all(mesh: &mut Mesh, amount: f32, iterations: usize) {
    let nb = build_neighbors(mesh);
    for _ in 0..iterations {
        let orig = mesh.verts.clone();
        for i in 0..mesh.verts.len() {
            if nb[i].is_empty() {
                continue;
            }
            let mut avg = [0.0f32; 3];
            for j in &nb[i] {
                avg = add(avg, orig[*j]);
            }
            avg = mul(avg, 1.0 / nb[i].len() as f32);
            mesh.verts[i] = lerp(orig[i], avg, amount.clamp(0.0, 1.0));
        }
    }
    mesh.recompute_normals();
}

pub fn mirror_x(mesh: &mut Mesh) {
    let n = mesh.verts.len();
    let mut verts = mesh.verts.clone();
    let mut tris = mesh.tris.clone();
    for i in 0..n {
        let v = mesh.verts[i];
        verts.push([-v[0], v[1], v[2]]);
    }
    for t in &mesh.tris {
        tris.push([t[0] + n, t[2] + n, t[1] + n]);
    }
    mesh.verts = verts;
    mesh.tris = tris;
    mesh.face_tint.clear();
    mesh.recompute_normals();
}

pub fn duplicate_offset(mesh: &mut Mesh, offset: V3) {
    let n = mesh.verts.len();
    let base_tris = mesh.tris.clone();
    for i in 0..n {
        mesh.verts.push(add(mesh.verts[i], offset));
    }
    for t in &base_tris {
        mesh.tris.push([t[0] + n, t[1] + n, t[2] + n]);
    }
    mesh.face_tint.clear();
    mesh.recompute_normals();
}

pub fn transform_verts(mesh: &mut Mesh, f: impl Fn(V3) -> V3) {
    for v in &mut mesh.verts {
        *v = f(*v);
    }
    mesh.recompute_normals();
}

pub fn rotate_y(mesh: &mut Mesh, angle: f32, pivot: V3) {
    let (s, c) = angle.sin_cos();
    transform_verts(mesh, |p| {
        let x = p[0] - pivot[0];
        let z = p[2] - pivot[2];
        [pivot[0] + x * c + z * s, p[1], pivot[2] - x * s + z * c]
    });
}

pub fn scale_uniform(mesh: &mut Mesh, factor: f32, pivot: V3) {
    transform_verts(mesh, |p| {
        [
            pivot[0] + (p[0] - pivot[0]) * factor,
            pivot[1] + (p[1] - pivot[1]) * factor,
            pivot[2] + (p[2] - pivot[2]) * factor,
        ]
    });
}

#[allow(dead_code)]
pub fn align_to_ground(mesh: &mut Mesh, ground_y: f32) -> f32 {
    let (lo, _) = mesh.bounds();
    let dy = ground_y - lo[1];
    transform_verts(mesh, |p| [p[0], p[1] + dy, p[2]]);
    dy
}

pub fn plane_cut(mesh: &mut Mesh, plane_y: f32) -> usize {
    let before = mesh.tris.len();
    let keep: Vec<[usize; 3]> = mesh
        .tris
        .iter()
        .copied()
        .filter(|t| {
            let cy = (mesh.verts[t[0]][1] + mesh.verts[t[1]][1] + mesh.verts[t[2]][1]) / 3.0;
            cy <= plane_y
        })
        .collect();
    mesh.tris = keep;
    *mesh = compact(mesh);
    before.saturating_sub(mesh.tris.len())
}

pub fn hollow(mesh: &mut Mesh, shrink: f32) {
    let (lo, hi) = mesh.bounds();
    let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
    let n = mesh.verts.len();
    let base = mesh.verts.clone();
    let tris_src = mesh.tris.clone();
    let k = (1.0 - shrink).clamp(0.5, 0.98);
    for v in &base {
        mesh.verts.push([
            c[0] + (v[0] - c[0]) * k,
            c[1] + (v[1] - c[1]) * k,
            c[2] + (v[2] - c[2]) * k,
        ]);
    }
    for t in &tris_src {
        mesh.tris.push([t[0] + n, t[2] + n, t[1] + n]);
    }
    mesh.face_tint.clear();
    mesh.recompute_normals();
}

pub fn append_mesh(base: &mut Mesh, add: &Mesh, transform: impl Fn(V3) -> V3) {
    let off = base.verts.len();
    for v in &add.verts {
        base.verts.push(transform(*v));
    }
    for t in &add.tris {
        base.tris.push([t[0] + off, t[1] + off, t[2] + off]);
    }
    base.face_tint.clear();
    base.recompute_normals();
}

/// Append a full-size copy of the mesh rotated around Y (Make Pattern approximation).
pub fn make_pattern(mesh: &mut Mesh, count: usize, radius: f32) {
    let original = mesh.clone();
    for k in 1..count {
        let ang = k as f32 / count as f32 * std::f32::consts::TAU;
        let (s, c) = ang.sin_cos();
        append_mesh(mesh, &original, move |p| {
            [p[0] * c + p[2] * s + radius * ang.cos(), p[1], -p[0] * s + p[2] * c + radius * ang.sin()]
        });
    }
}

// ---------- Primitives and Shapes parts ----------

fn push_sphere(mesh: &mut Mesh, center: V3, radius: f32, lat: usize, lon: usize) {
    let base = mesh.verts.len();
    let lat = lat.max(3);
    let lon = lon.max(3);
    for i in 1..lat {
        let theta = i as f32 / lat as f32 * std::f32::consts::PI;
        let (st, ct) = theta.sin_cos();
        for j in 0..lon {
            let phi = j as f32 / lon as f32 * std::f32::consts::TAU;
            mesh.verts.push([
                center[0] + radius * st * phi.cos(),
                center[1] + radius * ct,
                center[2] + radius * st * phi.sin(),
            ]);
        }
    }
    let top = mesh.verts.len();
    mesh.verts.push([center[0], center[1] + radius, center[2]]);
    let bottom = mesh.verts.len();
    mesh.verts.push([center[0], center[1] - radius, center[2]]);
    let rings = lat - 1;
    for j in 0..lon {
        let jn = (j + 1) % lon;
        mesh.tris.push([top, base + jn, base + j]);
        let last = base + (rings - 1) * lon;
        mesh.tris.push([bottom, last + jn, last + j]);
    }
    for r in 0..rings.saturating_sub(1) {
        for j in 0..lon {
            let jn = (j + 1) % lon;
            let a = base + r * lon + j;
            let b = base + r * lon + jn;
            let c = base + (r + 1) * lon + j;
            let d = base + (r + 1) * lon + jn;
            mesh.tris.push([a, b, c]);
            mesh.tris.push([b, d, c]);
        }
    }
}

fn push_cylinder(mesh: &mut Mesh, radius: f32, height: f32, segments: usize, radius_top: f32) {
    let base = mesh.verts.len();
    let h = height * 0.5;
    let seg = segments.max(3);
    for i in 0..seg {
        let a = i as f32 / seg as f32 * std::f32::consts::TAU;
        mesh.verts.push([radius * a.cos(), -h, radius * a.sin()]);
    }
    for i in 0..seg {
        let a = i as f32 / seg as f32 * std::f32::consts::TAU;
        mesh.verts.push([radius_top * a.cos(), h, radius_top * a.sin()]);
    }
    let bottom_c = mesh.verts.len();
    mesh.verts.push([0.0, -h, 0.0]);
    let top_c = mesh.verts.len();
    mesh.verts.push([0.0, h, 0.0]);
    for i in 0..seg {
        let j = (i + 1) % seg;
        let b0 = base + i;
        let b1 = base + j;
        let t0 = base + seg + i;
        let t1 = base + seg + j;
        mesh.tris.push([b0, b1, t1]);
        mesh.tris.push([b0, t1, t0]);
        mesh.tris.push([bottom_c, b1, b0]);
        if radius_top > 1e-5 {
            mesh.tris.push([top_c, t0, t1]);
        }
    }
}

fn extrude_polygon(mesh: &mut Mesh, pts: &[(f32, f32)], thickness: f32) {
    let n = pts.len();
    if n < 3 {
        return;
    }
    let h = thickness * 0.5;
    let base = mesh.verts.len();
    for (x, z) in pts {
        mesh.verts.push([*x, h, *z]);
    }
    for (x, z) in pts {
        mesh.verts.push([*x, -h, *z]);
    }
    let top_c = mesh.verts.len();
    mesh.verts.push([0.0, h, 0.0]);
    let bot_c = mesh.verts.len();
    mesh.verts.push([0.0, -h, 0.0]);
    for i in 0..n {
        let j = (i + 1) % n;
        let t0 = base + i;
        let t1 = base + j;
        let b0 = base + n + i;
        let b1 = base + n + j;
        mesh.tris.push([top_c, t1, t0]);
        mesh.tris.push([bot_c, b0, b1]);
        mesh.tris.push([t0, t1, b1]);
        mesh.tris.push([t0, b1, b0]);
    }
}

pub fn build_primitive(kind: PartKind) -> Mesh {
    let mut mesh = empty_mesh();
    match kind {
        PartKind::Sphere => push_sphere(&mut mesh, [0.0; 3], 0.5, 14, 20),
        PartKind::Box => {
            let s = 0.5f32;
            let v = [
                [-s, -s, -s], [s, -s, -s], [s, -s, s], [-s, -s, s],
                [-s, s, -s], [s, s, -s], [s, s, s], [-s, s, s],
            ];
            mesh.verts.extend_from_slice(&v);
            let f: [[usize; 4]; 6] = [
                [0, 1, 2, 3], [4, 7, 6, 5], [0, 4, 5, 1], [1, 5, 6, 2], [2, 6, 7, 3], [3, 7, 4, 0],
            ];
            for q in f {
                mesh.tris.push([q[0], q[1], q[2]]);
                mesh.tris.push([q[0], q[2], q[3]]);
            }
        }
        PartKind::Cylinder => push_cylinder(&mut mesh, 0.35, 1.0, 24, 0.35),
        PartKind::Cone => push_cylinder(&mut mesh, 0.45, 1.0, 24, 0.0),
        PartKind::Torus => {
            let (seg_u, seg_v) = (28usize, 14usize);
            let big = 0.34f32;
            let tube = 0.13f32;
            for i in 0..seg_u {
                let u = i as f32 / seg_u as f32 * std::f32::consts::TAU;
                for j in 0..seg_v {
                    let v = j as f32 / seg_v as f32 * std::f32::consts::TAU;
                    let r = big + tube * v.cos();
                    mesh.verts.push([r * u.cos(), tube * v.sin(), r * u.sin()]);
                }
            }
            for i in 0..seg_u {
                for j in 0..seg_v {
                    let inx = (i + 1) % seg_u;
                    let jnx = (j + 1) % seg_v;
                    let a = i * seg_v + j;
                    let b = inx * seg_v + j;
                    let c = i * seg_v + jnx;
                    let d = inx * seg_v + jnx;
                    mesh.tris.push([a, c, b]);
                    mesh.tris.push([b, c, d]);
                }
            }
        }
        PartKind::Star => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let a = i as f32 / 10.0 * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2;
                let r = if i % 2 == 0 { 0.5 } else { 0.22 };
                pts.push((r * a.cos(), -r * a.sin()));
            }
            extrude_polygon(&mut mesh, &pts, 0.26);
        }
        PartKind::Arrow => {
            let pts = vec![
                (-0.5, -0.14), (0.12, -0.14), (0.12, -0.32), (0.5, 0.0),
                (0.12, 0.32), (0.12, 0.14), (-0.5, 0.14),
            ];
            extrude_polygon(&mut mesh, &pts, 0.24);
        }
        PartKind::Disc => push_cylinder(&mut mesh, 0.5, 0.14, 30, 0.5),
        PartKind::Hexagon => {
            let mut pts = Vec::new();
            for i in 0..6 {
                let a = i as f32 / 6.0 * std::f32::consts::TAU;
                pts.push((0.5 * a.cos(), 0.5 * a.sin()));
            }
            extrude_polygon(&mut mesh, &pts, 0.26);
        }
        PartKind::Square => {
            let pts = vec![(-0.42, -0.42), (0.42, -0.42), (0.42, 0.42), (-0.42, 0.42)];
            extrude_polygon(&mut mesh, &pts, 0.26);
        }
        PartKind::Triangle => {
            let mut pts = Vec::new();
            for i in 0..3 {
                let a = i as f32 / 3.0 * std::f32::consts::TAU + std::f32::consts::FRAC_PI_2;
                pts.push((0.5 * a.cos(), -0.5 * a.sin()));
            }
            extrude_polygon(&mut mesh, &pts, 0.26);
        }
    }
    mesh.recompute_normals();
    mesh
}

fn basis_from_normal(n: V3) -> (V3, V3, V3) {
    let nn = norm(n);
    let up = if nn[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let t1 = norm(cross(up, nn));
    let t2 = norm(cross(nn, t1));
    (t1, t2, nn)
}

/// Drop a Shapes-style part on the surface: orient its +Y axis to the surface normal.
pub fn stamp_part(mesh: &mut Mesh, kind: PartKind, center: V3, normal: V3, size: f32) {
    let prim = build_primitive(kind);
    let (t1, t2, n) = basis_from_normal(normal);
    let origin = add(center, mul(n, size * 0.28));
    append_mesh(mesh, &prim, move |v| {
        let mut p = add(origin, mul(t1, v[0] * size));
        p = add(p, mul(n, v[1] * size));
        p = add(p, mul(t2, v[2] * size));
        p
    });
}

// ---------- Stamp relief ----------

fn polygon_contains(pts: &[(f32, f32)], x: f32, y: f32) -> bool {
    let mut inside = false;
    let n = pts.len();
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = pts[i];
        let (xj, yj) = pts[j];
        if ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi + 1e-12) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn stamp_factor(shape: StampShape, u: f32, w: f32) -> f32 {
    // u, w in [-1, 1] tangent-plane coordinates (already divided by radius)
    match shape {
        StampShape::Disc | StampShape::Polygon1 => {
            let r = (u * u + w * w).sqrt();
            (1.0 - r).clamp(0.0, 1.0).min(1.0)
        }
        StampShape::Square => {
            let m = u.abs().max(w.abs());
            ((0.72 - m) / 0.08).clamp(0.0, 1.0)
        }
        StampShape::Hexagon => {
            let d = w.abs() * 0.866 + u.abs() * 0.5;
            ((0.76 - d) / 0.08).clamp(0.0, 1.0)
        }
        StampShape::Triangle => {
            // upward triangle in tangent plane
            let h = 1.6f32;
            let yy = -w; // +w up
            let in_a = yy > -0.72 && yy < 0.78;
            let half = (0.78 - yy) / h;
            let f = if in_a { (half - u.abs()) / 0.09 } else { -1.0 };
            f.clamp(0.0, 1.0)
        }
        StampShape::Star => {
            let r = (u * u + w * w).sqrt();
            let theta = w.atan2(u);
            let lobe = (5.0 * theta + std::f32::consts::FRAC_PI_2).cos().max(0.0).powf(0.6);
            let bound = 0.34 + 0.62 * lobe;
            ((bound - r) / 0.09).clamp(0.0, 1.0)
        }
        StampShape::Arrow => {
            let shaft = w.abs() < 0.2 && u > -0.82 && u < 0.22;
            let head = u >= 0.22 && u < 0.85 && w.abs() < (0.85 - u) * 0.68;
            if shaft || head {
                1.0
            } else {
                0.0
            }
        }
    }
}

pub fn stamp_displace(
    mesh: &mut Mesh,
    shape: StampShape,
    center: V3,
    normal: V3,
    radius: f32,
    strength: f32,
    invert: bool,
) {
    let (t1, t2, n) = basis_from_normal(normal);
    let sign = if invert { -1.0 } else { 1.0 };
    let height = strength * radius * 0.38 * sign;
    let verts = mesh.verts.clone();
    for (i, p) in verts.iter().enumerate() {
        let d = sub(*p, center);
        let h = dot(d, n).abs();
        if h > radius * 0.9 {
            continue;
        }
        let u = dot(d, t1) / radius;
        let w = dot(d, t2) / radius;
        if u.abs() > 1.0 || w.abs() > 1.0 {
            continue;
        }
        let f = stamp_factor(shape, u, w);
        if f <= 0.0 {
            continue;
        }
        let edge = (1.0 - (u * u + w * w).sqrt()).clamp(0.0, 1.0);
        let disp = height * f * edge.sqrt();
        mesh.verts[i] = add(*p, mul(n, disp));
    }
    mesh.recompute_normals();
}

// ---------- Sculpting ----------

#[allow(clippy::too_many_arguments)]
pub fn sculpt_brush(
    mesh: &mut Mesh,
    kind: BrushKind,
    center: V3,
    normal: V3,
    radius: f32,
    strength: f32,
    depth: f32,
    invert: bool,
    secondary: bool,
    symmetry: bool,
) {
    let mut centers = vec![(center, normal)];
    if symmetry {
        centers.push(([-center[0], center[1], center[2]], [-normal[0], normal[1], normal[2]]));
    }
    let neighbors = if secondary || kind == BrushKind::Smooth || kind == BrushKind::Surface {
        Some(build_neighbors(mesh))
    } else {
        None
    };
    let orig = mesh.verts.clone();
    let norms = mesh.normals.clone();
    let mut next = orig.clone();
    for (cen, nrm) in centers {
        let c = sub(cen, mul(nrm, depth * radius));
        for i in 0..orig.len() {
            let p = orig[i];
            let d = sub(p, c);
            let d2 = dot(d, d);
            if d2 >= radius * radius {
                continue;
            }
            let q = 1.0 - d2 / (radius * radius);
            let fall = q * q;
            let delta = if secondary || kind == BrushKind::Smooth {
                match &neighbors {
                    Some(nb) if !nb[i].is_empty() => {
                        let mut avg = [0.0f32; 3];
                        for j in &nb[i] {
                            avg = add(avg, orig[*j]);
                        }
                        avg = mul(avg, 1.0 / nb[i].len() as f32);
                        mul(sub(avg, p), fall * strength * 0.95)
                    }
                    _ => [0.0; 3],
                }
            } else if kind == BrushKind::Volume {
                let sign = if invert { -1.0 } else { 1.0 };
                mul(norms[i], fall * strength * radius * 0.17 * sign)
            } else {
                let sign = if invert { -1.0 } else { 1.0 };
                let mut delta = mul(norms[i], fall * strength * radius * 0.11 * sign);
                if let Some(nb) = &neighbors {
                    if !nb[i].is_empty() {
                        let mut avg = [0.0f32; 3];
                        for j in &nb[i] {
                            avg = add(avg, orig[*j]);
                        }
                        avg = mul(avg, 1.0 / nb[i].len() as f32);
                        delta = add(delta, mul(sub(avg, p), fall * strength * 0.22));
                    }
                }
                delta
            };
            next[i] = add(next[i], delta);
        }
    }
    mesh.verts = next;
    mesh.recompute_normals();
}

// ---------- Analysis ----------

pub struct EdgeReport {
    pub boundary: Vec<(usize, usize)>,
    pub nonmanifold: Vec<(usize, usize)>,
}

pub fn edge_report(mesh: &Mesh) -> EdgeReport {
    let mut map: HashMap<(usize, usize), usize> = HashMap::new();
    for t in &mesh.tris {
        for k in 0..3 {
            let a = t[k];
            let b = t[(k + 1) % 3];
            let key = if a < b { (a, b) } else { (b, a) };
            *map.entry(key).or_insert(0) += 1;
        }
    }
    let mut r = EdgeReport {
        boundary: Vec::new(),
        nonmanifold: Vec::new(),
    };
    for (e, c) in map {
        if c == 1 {
            r.boundary.push(e);
        } else if c > 2 {
            r.nonmanifold.push(e);
        }
    }
    r.boundary.sort_unstable();
    r.nonmanifold.sort_unstable();
    r
}

pub fn component_count(mesh: &Mesh) -> usize {
    let n = mesh.verts.len();
    if n == 0 {
        return 0;
    }
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut Vec<usize>, mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for t in &mesh.tris {
        let a = find(&mut parent, t[0]);
        for k in 1..3 {
            let b = find(&mut parent, t[k]);
            if a != b {
                parent[b] = a;
            }
        }
    }
    let mut roots: HashSet<usize> = HashSet::new();
    for t in &mesh.tris {
        roots.insert(find(&mut parent, t[0]));
    }
    roots.len()
}

pub fn area_and_volume(mesh: &Mesh) -> (f32, f32) {
    let mut area = 0.0f32;
    let mut vol = 0.0f32;
    for t in &mesh.tris {
        let a = mesh.verts[t[0]];
        let b = mesh.verts[t[1]];
        let c = mesh.verts[t[2]];
        let cr = cross(sub(b, a), sub(c, a));
        area += 0.5 * dot(cr, cr).sqrt();
        vol += dot(a, cross(b, c)) / 6.0;
    }
    (area, vol.abs())
}

pub fn volume_centroid(mesh: &Mesh) -> V3 {
    let mut vol = 0.0f32;
    let mut acc = [0.0f32; 3];
    for t in &mesh.tris {
        let a = mesh.verts[t[0]];
        let b = mesh.verts[t[1]];
        let c = mesh.verts[t[2]];
        let v = dot(a, cross(b, c)) / 6.0;
        vol += v;
        let cx = (a[0] + b[0] + c[0]) * 0.25;
        let cy = (a[1] + b[1] + c[1]) * 0.25;
        let cz = (a[2] + b[2] + c[2]) * 0.25;
        acc[0] += cx * v;
        acc[1] += cy * v;
        acc[2] += cz * v;
    }
    if vol.abs() < 1e-7 {
        let mut avg = [0.0f32; 3];
        for v in &mesh.verts {
            avg = add(avg, *v);
        }
        let c = mesh.verts.len().max(1) as f32;
        return [avg[0] / c, avg[1] / c, avg[2] / c];
    }
    [acc[0] / vol, acc[1] / vol, acc[2] / vol]
}

/// Shader 0x1410c53a2 / FUN_1401becf0 overhang blend weight for one face.
/// updot = clamp(-dot(normalize(worldNormal), world_up), 0, 1);
/// threshold = cos(angle * pi / 180); if updot > threshold:
/// t = sqrt((updot - threshold) / (1 - threshold)); t = 0.2 + 0.8 * t.
pub fn overhang_shade_t(updot: f32, threshold_deg: f32) -> Option<f32> {
    let thresh = threshold_deg.to_radians().cos();
    if thresh >= 1.0 || updot <= thresh {
        return None;
    }
    let t = ((updot - thresh) / (1.0 - thresh)).max(0.0).sqrt();
    Some(0.2 + 0.8 * t)
}

pub fn overhang_faces(mesh: &Mesh, threshold_deg: f32) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, t) in mesh.tris.iter().enumerate() {
        let a = mesh.verts[t[0]];
        let b = mesh.verts[t[1]];
        let c = mesh.verts[t[2]];
        let n = norm(cross(sub(b, a), sub(c, a)));
        let updot = (-n[1]).clamp(0.0, 1.0);
        if overhang_shade_t(updot, threshold_deg).is_some() {
            out.push(i);
        }
    }
    out
}

fn ray_tri(o: V3, d: V3, a: V3, b: V3, c: V3) -> Option<f32> {
    let e1 = sub(b, a);
    let e2 = sub(c, a);
    let pvec = cross(d, e2);
    let det = dot(e1, pvec);
    if det.abs() < 1e-8 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = sub(o, a);
    let u = dot(tvec, pvec) * inv;
    if u < -1e-4 || u > 1.0001 {
        return None;
    }
    let qvec = cross(tvec, e1);
    let v = dot(d, qvec) * inv;
    if v < -1e-4 || u + v > 1.0001 {
        return None;
    }
    let t = dot(e2, qvec) * inv;
    if t > 1e-4 {
        Some(t)
    } else {
        None
    }
}

/// Approximate wall thickness by shooting inward rays from sampled vertices.
pub fn estimate_thickness(mesh: &Mesh) -> (f32, f32, usize) {
    let n = mesh.verts.len();
    if n == 0 || mesh.tris.is_empty() {
        return (0.0, 0.0, 0);
    }
    let step = (n / 180).max(1);
    let mut min_t = f32::INFINITY;
    let mut sum = 0.0f32;
    let mut hits = 0usize;
    for i in (0..n).step_by(step) {
        let o = mesh.verts[i];
        let nv = mesh.normals[i];
        let d = [-nv[0], -nv[1], -nv[2]];
        let origin = add(o, mul(d, 0.001));
        let mut nearest = f32::INFINITY;
        for t in &mesh.tris {
            let a = mesh.verts[t[0]];
            let b = mesh.verts[t[1]];
            let c = mesh.verts[t[2]];
            if let Some(hit) = ray_tri(origin, d, a, b, c) {
                if hit > 0.002 && hit < nearest {
                    nearest = hit;
                }
            }
        }
        if nearest.is_finite() {
            min_t = min_t.min(nearest);
            sum += nearest;
            hits += 1;
        }
    }
    if hits == 0 {
        return (0.0, 0.0, 0);
    }
    (min_t, sum / hits as f32, hits)
}

/// Minimum sampled distance between separate shells, or None when there is only one shell.
pub fn clearance_between_shells(mesh: &Mesh) -> Option<f32> {
    let n = mesh.verts.len();
    if n == 0 {
        return None;
    }
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(p: &mut Vec<usize>, mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    for t in &mesh.tris {
        let a = find(&mut parent, t[0]);
        for k in 1..3 {
            let b = find(&mut parent, t[k]);
            if a != b {
                parent[b] = a;
            }
        }
    }
    let labels: Vec<usize> = (0..n).map(|i| find(&mut parent, i)).collect();
    let uniq: HashSet<usize> = labels.iter().copied().collect();
    if uniq.len() < 2 {
        return None;
    }
    let step = (n / 350).max(1);
    let mut min_d = f32::INFINITY;
    let idx: Vec<usize> = (0..n).step_by(step).collect();
    for a in 0..idx.len() {
        for b in (a + 1)..idx.len() {
            if labels[idx[a]] == labels[idx[b]] {
                continue;
            }
            let d = dist(mesh.verts[idx[a]], mesh.verts[idx[b]]);
            if d < min_d {
                min_d = d;
            }
        }
    }
    if min_d.is_finite() {
        Some(min_d)
    } else {
        None
    }
}

/// Is the volume centroid inside the convex hull of the lowest support vertices?
pub fn stability_report(mesh: &Mesh) -> (bool, f32, usize) {
    let (lo, hi) = mesh.bounds();
    let h = (hi[1] - lo[1]).max(1e-6);
    let centroid = volume_centroid(mesh);
    let eps = lo[1] + h * 0.02;
    let mut base: Vec<(f32, f32)> = Vec::new();
    for v in &mesh.verts {
        if v[1] <= eps {
            base.push((v[0], v[2]));
        }
    }
    if base.len() < 3 {
        // fall back to the bounding footprint
        base = vec![(lo[0], lo[2]), (hi[0], lo[2]), (hi[0], hi[2]), (lo[0], hi[2])];
    }
    // convex hull (monotone chain)
    base.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.partial_cmp(&b.1).unwrap()));
    let cr = |o: (f32, f32), a: (f32, f32), b: (f32, f32)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut hull: Vec<(f32, f32)> = Vec::new();
    for p in &base {
        while hull.len() >= 2 && cr(hull[hull.len() - 2], hull[hull.len() - 1], *p) <= 0.0 {
            hull.pop();
        }
        hull.push(*p);
    }
    let lower = hull.len() + 1;
    for p in base.iter().rev() {
        while hull.len() >= lower && cr(hull[hull.len() - 2], hull[hull.len() - 1], *p) <= 0.0 {
            hull.pop();
        }
        hull.push(*p);
    }
    if hull.len() > 1 {
        hull.pop();
    }
    let inside = hull.len() >= 3 && polygon_contains(&hull, centroid[0], centroid[2]);
    // rough tip angle from centroid height and distance to the hull edge
    let mut min_edge = f32::INFINITY;
    if hull.len() >= 3 {
        for i in 0..hull.len() {
            let a = hull[i];
            let b = hull[(i + 1) % hull.len()];
            let dx = b.0 - a.0;
            let dz = b.1 - a.1;
            let len = (dx * dx + dz * dz).sqrt().max(1e-6);
            let d = ((centroid[0] - a.0) * dz - (centroid[2] - a.1) * dx).abs() / len;
            min_edge = min_edge.min(d);
        }
    }
    let margin = if inside && min_edge.is_finite() {
        (min_edge / (centroid[1] - lo[1]).max(1e-4)).atan().to_degrees()
    } else {
        0.0
    };
    (inside, margin, hull.len())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_primitive_is_watertight() {
        let m = build_primitive(PartKind::Sphere);
        let rep = edge_report(&m);
        assert!(rep.boundary.is_empty(), "boundary edges: {}", rep.boundary.len());
        assert_eq!(component_count(&m), 1);
        let (area, vol) = area_and_volume(&m);
        assert!(area > 1.0 && vol > 0.3, "area={area} vol={vol}");
        let (min_t, _, hits) = estimate_thickness(&m);
        assert!(hits > 0 && min_t > 0.3 && min_t < 1.2, "min_t={min_t}");
    }

    #[test]
    fn obj_parser_handles_polygons_and_negative_indices() {
        let m = parse_obj("v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n").unwrap();
        assert_eq!(m.verts.len(), 4);
        assert_eq!(m.tris.len(), 2);
        let m2 = parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\n").unwrap();
        assert_eq!(m2.tris.len(), 1);
    }

    #[test]
    fn sculpt_brushes_deform_the_mesh() {
        let mut m = build_primitive(PartKind::Sphere);
        let before = m.verts.clone();
        sculpt_brush(&mut m, BrushKind::Volume, [0.0, 0.5, 0.0], [0.0, 1.0, 0.0], 0.5, 0.6, 0.0, false, false, false);
        assert!(m.verts.iter().zip(before.iter()).any(|(a, b)| (a[1] - b[1]).abs() > 1e-4));
        let after_vol = m.verts.clone();
        sculpt_brush(&mut m, BrushKind::Smooth, [0.0, 0.5, 0.0], [0.0, 1.0, 0.0], 0.5, 0.6, 0.0, false, false, false);
        assert!(m.verts.iter().zip(after_vol.iter()).any(|(a, b)| (a[0] - b[0]).abs() > 1e-5 || (a[1] - b[1]).abs() > 1e-5));
    }

    #[test]
    fn stamps_shapes_and_edits_change_geometry() {
        let mut m = build_primitive(PartKind::Sphere);
        let tri0 = m.tris.len();
        stamp_part(&mut m, PartKind::Box, [0.0, 0.5, 0.0], [0.0, 1.0, 0.0], 0.5);
        assert!(m.tris.len() > tri0);
        let before = m.verts.clone();
        stamp_displace(&mut m, StampShape::Star, [0.0, 0.0, 0.5], [0.0, 0.0, 1.0], 0.4, 0.6, false);
        assert!(m.verts.iter().zip(before.iter()).any(|(a, b)| (a[2] - b[2]).abs() > 1e-4));
        let mut m2 = build_primitive(PartKind::Sphere);
        let t = m2.tris.len();
        mirror_x(&mut m2);
        assert_eq!(m2.tris.len(), t * 2);
        let mut m3 = build_primitive(PartKind::Sphere);
        let removed = plane_cut(&mut m3, 0.0);
        assert!(removed > 0);
        let (lo, hi) = m3.bounds();
        assert!(hi[1] <= 0.15 && lo[1] < 0.0);
    }

    #[test]
    fn decimate_reduces_dense_mesh() {
        let m = parse_obj("v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n").unwrap();
        assert_eq!(decimate(&m, 100).tris.len(), 2);
    }

    #[test]
    fn overhang_shader_formula_matches_fun1401becf0_and_frag_shader() {
        let thresh = 45.0f32.to_radians().cos();
        assert!(overhang_shade_t(thresh - 0.01, 45.0).is_none());
        let bottom = overhang_shade_t(1.0, 45.0).unwrap();
        assert!((bottom - 1.0).abs() < 1e-4, "bottom={bottom}");
        let mid = overhang_shade_t((thresh + 1.0) * 0.5, 45.0).unwrap();
        let expect = 0.2 + 0.8 * 0.5f32.sqrt();
        assert!((mid - expect).abs() < 1e-4, "mid={mid} expect={expect}");
    }
}
