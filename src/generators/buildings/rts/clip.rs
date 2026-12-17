//! Cuts a mesh at a level: keeps what lies below `h`, splits the polygons
//! that cross it (shared cut vertices, interpolated UVs) and optionally caps
//! each open cut loop with an upward face, so a half-built part is solid.

use crate::mesh::{EditablePoly, FaceCorner, Polygon, VertexId, edge_key};
use bevy::math::Vec3;
use std::collections::HashMap;

const EPS: f32 = 1e-4;

/// Keeps the part of `m` at or below `z = h`; `cap` closes the cut.
pub fn below(m: &mut EditablePoly, h: f32, cap: bool) {
    let mut cut: HashMap<(VertexId, VertexId), VertexId> = HashMap::new();
    let pids: Vec<_> = m.polygons.keys().collect();
    for pid in pids {
        let poly = m.polygons[pid].clone();
        let z: Vec<f32> = poly.corners.iter().map(|c| m.pos(c.vertex_id).z).collect();
        if z.iter().all(|&v| v <= h + EPS) {
            continue;
        }
        m.polygons.remove(pid);
        if z.iter().all(|&v| v > h + EPS) {
            continue;
        }
        let n = poly.corners.len();
        let mut out: Vec<FaceCorner> = Vec::with_capacity(n + 2);
        for i in 0..n {
            let j = (i + 1) % n;
            let (a, b) = (&poly.corners[i], &poly.corners[j]);
            let (za, zb) = (z[i], z[j]);
            let (ina, inb) = (za <= h + EPS, zb <= h + EPS);
            if ina {
                out.push(a.clone());
            }
            if ina != inb {
                let t = ((h - za) / (zb - za)).clamp(0.0, 1.0);
                let key = edge_key(a.vertex_id, b.vertex_id);
                let (pa, pb) = (m.pos(a.vertex_id), m.pos(b.vertex_id));
                let v = *cut.entry(key).or_insert_with(|| {
                    let mut p = pa.lerp(pb, t);
                    p.z = h;
                    m.add_vertex(p)
                });
                out.push(FaceCorner::new(v, a.uv.lerp(b.uv, t)));
            }
        }
        out.dedup_by(|x, y| x.vertex_id == y.vertex_id);
        if out.len() >= 3 && out.first().map(|c| c.vertex_id) != out.last().map(|c| c.vertex_id) {
            m.add_polygon_corners(out, &poly);
        }
    }
    if cap {
        caps(m, h);
    }
    m.remove_isolated_vertices();
    m.finalize();
}

/// Closes every open loop of edges lying on the cut level.
fn caps(m: &mut EditablePoly, h: f32) {
    let on = |m: &EditablePoly, v: VertexId| (m.pos(v).z - h).abs() <= EPS * 4.0;
    let mut half: HashMap<(VertexId, VertexId), (u16, u32)> = HashMap::new();
    for p in m.polygons.values() {
        for (a, b) in p.half_edges() {
            half.insert((a, b), (p.material_id, p.smoothing_group));
        }
    }
    // Open half-edges on the plane, reversed: the cap's boundary.
    let mut next: HashMap<VertexId, (VertexId, u16, u32)> = HashMap::new();
    let mut fork = false;
    for (&(a, b), &(mat, sg)) in &half {
        if !half.contains_key(&(b, a)) && on(m, a) && on(m, b) {
            fork |= next.insert(b, (a, mat, sg)).is_some();
        }
    }
    if fork {
        return;
    }
    let mut starts: Vec<VertexId> = next.keys().copied().collect();
    starts.sort();
    let mut used = std::collections::HashSet::new();
    for s in starts {
        if used.contains(&s) {
            continue;
        }
        let (mut loop_, mut v) = (vec![s], s);
        let mat = next[&s].1;
        let closed = loop {
            let Some(&(w, _, _)) = next.get(&v) else { break false };
            if w == s {
                break true;
            }
            if loop_.contains(&w) || loop_.len() > 4096 {
                break false;
            }
            loop_.push(w);
            v = w;
        };
        used.extend(loop_.iter().copied());
        if !closed || loop_.len() < 3 {
            continue;
        }
        let pts: Vec<Vec3> = loop_.iter().map(|&v| m.pos(v)).collect();
        if newell_z(&pts) < 1e-6 {
            continue;
        }
        let corners = loop_.iter().map(|&v| FaceCorner::new(v, m.pos(v).truncate())).collect();
        let tmpl = Polygon { material_id: mat, ..Polygon::new(vec![]) };
        m.add_polygon_corners(corners, &tmpl);
    }
}

/// Upward area (x2) of a loop.
fn newell_z(p: &[Vec3]) -> f32 {
    (0..p.len()).map(|i| {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        (a.x - b.x) * (a.y + b.y)
    }).sum()
}
