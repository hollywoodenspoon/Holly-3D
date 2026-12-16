//! Damage for field works, used in place of the building Ruin pass. Each
//! connected piece (a sandbag, a barrier, a tooth, a slab) is kept, knocked
//! askew or blown away. A blown-away piece leaves spilled sand, concrete
//! chunks or a fallen plank. Big pieces lean, or slump in Rubble, and shell
//! craters (an earth rim round a scorched dip) pock the ground.

use super::fparts::berm_ring;
use super::ground::Hole;
use super::{ids, RtsDamage};
use crate::generators::kit::{self, ids as sid, Kit};
use crate::mesh::{adjacency::Adjacency, EditablePoly, PolyId};
use bevy::math::{Mat4, Quat, Vec2, Vec3};
use rand::Rng;
use rand_chacha::ChaCha8Rng;

/// Pieces larger than this (m, largest side) lean or slump instead of being
/// blown away.
const BIG: f32 = 2.5;
/// At most this many spill heaps, so a wrecked wall stays light.
const MAX_SPILLS: usize = 60;

/// How hard each damage state hits: shares of small pieces lost and moved,
/// craters, lean of big pieces (degrees) and their slump (height kept).
struct Hit {
    lost: f32,
    moved: f32,
    craters: usize,
    lean: f32,
    slump: f32,
}

fn hit(d: RtsDamage) -> Hit {
    let h = |lost, moved, craters, lean, slump| Hit { lost, moved, craters, lean, slump };
    match d {
        RtsDamage::Intact => h(0.0, 0.0, 0, 0.0, 1.0),
        RtsDamage::Damaged => h(0.12, 0.15, 1, 0.0, 1.0),
        RtsDamage::Heavy => h(0.35, 0.3, 2, 6.0, 1.0),
        RtsDamage::Destroyed => h(0.55, 0.4, 3, 14.0, 1.0),
        RtsDamage::Rubble => h(0.85, 0.15, 4, 4.0, 0.3),
    }
}

/// One connected piece of the body.
struct Piece {
    polys: Vec<PolyId>,
    min: Vec3,
    max: Vec3,
    mat: u16,
}

fn pieces(m: &EditablePoly) -> Vec<Piece> {
    let adj = Adjacency::build(m);
    adj.elements(m)
        .into_iter()
        .map(|polys| {
            let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for v in polys.iter().flat_map(|&q| m.polygons[q].vertex_ids()) {
                let p = m.pos(v);
                (min, max) = (min.min(p), max.max(p));
            }
            let mat = m.polygons[polys[0]].material_id;
            Piece { polys, min, max, mat }
        })
        .collect()
}

/// Damages the field-work body `m` (footprint half-size `foot`) in place,
/// keeping clear of the dug `holes` with its craters.
pub fn apply(m: &mut EditablePoly, damage: RtsDamage, seed: u32, foot: Vec2, holes: &[Hole]) {
    let h = hit(damage);
    if damage == RtsDamage::Intact {
        return;
    }
    let mut r = kit::rng(seed, 0xDA4A);
    let mut spills = Kit::new();
    let mut gone: Vec<PolyId> = Vec::new();
    let mut n_spill = 0;
    for pc in pieces(m) {
        let size = pc.max - pc.min;
        let base = Vec3::new((pc.min.x + pc.max.x) * 0.5, (pc.min.y + pc.max.y) * 0.5, pc.min.z);
        // In a destroyed work nothing stays up high: pieces resting above
        // 1.5 m come down, and tall ones snap off as stumps.
        let down = damage == RtsDamage::Destroyed;
        if size.max_element() > BIG {
            let lean = r.gen_range(-h.lean..=h.lean).to_radians();
            let axis = if size.x >= size.y { Vec3::X } else { Vec3::Y };
            let fall = if down && pc.min.z > 1.5 { pc.min.z } else { 0.0 };
            let snap = if down && pc.max.z > 3.0 && fall == 0.0 { (2.5 / size.z).min(1.0) } else { 1.0 };
            let xf = Mat4::from_translation(base - Vec3::Z * fall) * Mat4::from_quat(Quat::from_axis_angle(axis, lean)) * Mat4::from_scale(Vec3::new(1.0, 1.0, snap)) * Mat4::from_translation(-base);
            move_piece(m, &pc.polys, xf);
            continue;
        }
        let roll: f32 = if down && pc.min.z > 1.5 { r.gen_range(h.lost.min(0.99)..1.0) } else { r.gen_range(0.0..1.0) };
        if roll < h.lost {
            gone.extend(&pc.polys);
            if n_spill < MAX_SPILLS {
                n_spill += 1;
                let ground = if pc.min.z < -0.05 { pc.min.z } else { 0.0 };
                spill(&mut spills, pc.mat, base.truncate().extend(ground), size, &mut r);
            }
        } else if roll < h.lost + h.moved || (down && pc.min.z > 1.5) {
            let ground = if pc.min.z < -0.05 { pc.min.z } else { 0.0 };
            // Knocked loose: in a destroyed work it falls all the way down.
            let fall = if damage == RtsDamage::Destroyed { 1.0 } else { r.gen_range(0.0..1.0) };
            let drop = (pc.min.z - ground) * fall;
            let shift = Vec3::new(r.gen_range(-0.35..0.35), r.gen_range(-0.35..0.35), -drop);
            let rot = Quat::from_rotation_z(r.gen_range(-0.7..0.7)) * Quat::from_rotation_x(r.gen_range(-0.5..0.5));
            let xf = Mat4::from_translation(base + shift) * Mat4::from_quat(rot) * Mat4::from_translation(-base);
            move_piece(m, &pc.polys, xf);
        }
    }
    gone.into_iter().for_each(|q| _ = m.polygons.remove(q));
    if h.slump < 1.0 {
        // Rubble: everything left pancakes down toward the ground.
        m.vertices.values_mut().filter(|v| v.position.z > 0.0).for_each(|v| v.position.z *= h.slump);
    }
    for c in craters(h.craters, foot, holes, &mut r) {
        crater(&mut spills, c.0, c.1);
        if damage != RtsDamage::Damaged {
            scorch(m, c.0, c.1 * 1.8, &mut r);
        }
    }
    let mut k = Kit::new();
    k.append(m);
    k.append(&spills.finish());
    *m = k.finish();
    m.remove_isolated_vertices();
}

fn move_piece(m: &mut EditablePoly, polys: &[PolyId], xf: Mat4) {
    let mut seen = std::collections::HashSet::new();
    for v in polys.iter().flat_map(|&q| m.polygons[q].vertex_ids().collect::<Vec<_>>()) {
        if seen.insert(v) {
            let p = &mut m.vertices[v].position;
            *p = xf.transform_point3(*p);
        }
    }
}

/// What a blown-away piece leaves where it stood.
fn spill(k: &mut Kit, mat: u16, at: Vec3, size: Vec3, r: &mut ChaCha8Rng) {
    let s = size.truncate().max_element().clamp(0.3, 1.2);
    match mat {
        ids::CANVAS | ids::EARTH => {
            // Spilled sand and the burst bag lying flat on it.
            k.mat(ids::SAND).frustum(at, s * 0.55, s * 0.2, s * 0.22, 6, true);
            let rot = Quat::from_rotation_z(r.gen_range(0.0..std::f32::consts::TAU));
            k.mat(ids::CANVAS).cuboid(at + Vec3::new(0.0, 0.0, s * 0.2), Vec3::new(0.26, 0.15, 0.03), rot);
        }
        ids::CONCRETE => {
            for _ in 0..3 {
                let off = Vec3::new(r.gen_range(-0.4..0.4) * s, r.gen_range(-0.4..0.4) * s, 0.0);
                let half = Vec3::splat(r.gen_range(0.08..0.18) * s.max(0.6));
                let rot = Quat::from_euler(bevy::math::EulerRot::XYZ, r.gen_range(-0.6..0.6), r.gen_range(-0.6..0.6), r.gen_range(0.0..3.0));
                k.mat(ids::CONCRETE).cuboid(at + off + Vec3::Z * half.z, half, rot);
            }
        }
        ids::PLANKS => {
            let d = Vec2::from_angle(r.gen_range(0.0..std::f32::consts::TAU)) * s * 0.5;
            k.mat(ids::PLANKS).beam(at - d.extend(0.0) + Vec3::Z * 0.03, at + d.extend(0.0) + Vec3::Z * 0.03, 0.12, 0.04);
        }
        _ => {
            k.mat(sid::CHARRED).frustum(at, s * 0.35, s * 0.3, 0.02, 6, true);
        }
    }
}

/// Crater centres and radii inside the footprint, clear of the holes.
fn craters(n: usize, foot: Vec2, holes: &[Hole], r: &mut ChaCha8Rng) -> Vec<(Vec2, f32)> {
    let rad = (foot.min_element() * 0.35).clamp(0.4, 1.3);
    let room = (foot - Vec2::splat(rad * 1.45)).max(Vec2::ZERO);
    let mut out: Vec<(Vec2, f32)> = Vec::new();
    for _ in 0..n * 8 {
        if out.len() == n {
            break;
        }
        let c = Vec2::new(r.gen_range(-1.0..=1.0) * room.x, r.gen_range(-1.0..=1.0) * room.y);
        let rr = rad * r.gen_range(0.7..1.0);
        let clear_hole = holes.iter().all(|h| c.x < h.min.x - rr * 1.5 || c.x > h.max.x + rr * 1.5 || c.y < h.min.y - rr * 1.5 || c.y > h.max.y + rr * 1.5);
        let clear_other = out.iter().all(|&(o, orr)| o.distance(c) > (orr + rr) * 1.3);
        if clear_hole && clear_other {
            out.push((c, rr));
        }
    }
    out
}

/// A shell crater: a scorched disc, a dark earth dip and a thrown-up rim.
fn crater(k: &mut Kit, c: Vec2, rad: f32) {
    k.mat(sid::CHARRED).frustum(c.extend(0.0), rad * 1.05, rad * 1.05, 0.02, 12, true);
    k.mat(sid::LOT).frustum(c.extend(0.0), rad * 0.62, rad * 0.5, 0.04, 10, true);
    berm_ring(k, c, rad * 0.95, rad * 1.45, 0.22, None);
}

/// Blackens about a third of the low faces within `rad` of a crater.
fn scorch(m: &mut EditablePoly, c: Vec2, rad: f32, r: &mut ChaCha8Rng) {
    let near: Vec<PolyId> = m
        .polygons
        .keys()
        .filter(|&q| {
            let p = m.poly_centroid(q);
            p.z < 1.5 && p.truncate().distance(c) < rad
        })
        .collect();
    for q in near {
        if r.gen_bool(0.35) {
            m.polygons[q].material_id = sid::CHARRED;
        }
    }
}
