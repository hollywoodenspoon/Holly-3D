//! Shared RTS parts for the building templates: framed windows, doors with
//! a hazard-striped step, roof units, a flag mast and team-colour bands.
//! All take a wall-face frame from `kit::sides` (face at y = 0, facing -Y)
//! or world coordinates, as noted.

use super::ids;
use super::site::{Site, Stage};
use crate::generators::kit::{self, ids as sid, Kit};
use bevy::math::{Mat4, Vec2, Vec3};
use rand_chacha::ChaCha8Rng;

/// Footing plinth height under ground-level shells.
pub const PLINTH: f32 = 0.3;

/// A recessed pane in a dark-painted frame with a sill (wall frame).
pub fn window(k: &mut Kit, x: f32, z: f32, w: f32, h: f32, pane: u16) {
    let (l, r, t, d) = (x - w * 0.5, x + w * 0.5, 0.08, 0.08);
    k.mat(pane).quad(Vec3::new(l, 0.0, z), Vec3::new(r, 0.0, z), Vec3::new(r, 0.0, z + h), Vec3::new(l, 0.0, z + h));
    k.mat(ids::PAINT_DARK);
    k.block(Vec3::new(l - t, -d, z + h), Vec3::new(r + t, 0.0, z + h + t));
    k.block(Vec3::new(l - t, -d, z), Vec3::new(l, 0.0, z + h));
    k.block(Vec3::new(r, -d, z), Vec3::new(r + t, 0.0, z + h));
    k.block(Vec3::new(l - t * 1.5, -d * 2.0, z - t), Vec3::new(r + t * 1.5, 0.0, z));
    // Security bars.
    for i in 1..=2 {
        let bx = l + w * i as f32 / 3.0;
        k.block(Vec3::new(bx - 0.02, -d * 0.6, z), Vec3::new(bx + 0.02, -d * 0.3, z + h));
    }
}

/// A steel door (`w` x `h`) with a frame, a step and a hazard edge (wall
/// frame). Returns the door leaf's hinge-side bottom corner for a joint.
pub fn door(k: &mut Kit, x: f32, w: f32, h: f32) -> Vec3 {
    let (l, r) = (x - w * 0.5, x + w * 0.5);
    k.mat(ids::PAINT_DARK).block(Vec3::new(l, -0.06, 0.0), Vec3::new(r, 0.0, h));
    k.mat(ids::CONCRETE);
    k.block(Vec3::new(l - 0.12, -0.12, h), Vec3::new(r + 0.12, 0.0, h + 0.14));
    k.block(Vec3::new(l - 0.12, -0.12, 0.0), Vec3::new(l, 0.0, h));
    k.block(Vec3::new(r, -0.12, 0.0), Vec3::new(r + 0.12, 0.0, h));
    k.block(Vec3::new(l - 0.3, -0.7, -0.2), Vec3::new(r + 0.3, 0.0, 0.0));
    k.mat(ids::HAZARD).block(Vec3::new(l - 0.3, -0.72, -0.05), Vec3::new(r + 0.3, -0.62, 0.01));
    Vec3::new(l, -0.06, 0.0)
}

/// A boxy roof unit (air handler) with a fan grille, in world coordinates.
pub fn roof_unit(k: &mut Kit, c: Vec2, z: f32, half: Vec2, h: f32) {
    k.mat(ids::PAINT_DARK).block((c - half).extend(z), (c + half).extend(z + h));
    let g = half.min_element() * 0.7;
    k.mat(ids::SCAFFOLD).block((c - Vec2::splat(g)).extend(z + h), (c + Vec2::splat(g)).extend(z + h + 0.06));
    k.mat(ids::PAINT_DARK).block((c - Vec2::splat(0.08)).extend(z + h), (c + Vec2::splat(0.08)).extend(z + h + 0.12));
}

/// A parapet band round a roof of half size `half` at `z` (world, centred on `c`).
pub fn parapet(k: &mut Kit, c: Vec2, half: Vec2, z: f32, h: f32, t: f32, id: u16) {
    let (hx, hy) = (half.x, half.y);
    k.mat(id);
    k.block(Vec3::new(c.x - hx, c.y - hy, z), Vec3::new(c.x + hx, c.y - hy + t, z + h));
    k.block(Vec3::new(c.x - hx, c.y + hy - t, z), Vec3::new(c.x + hx, c.y + hy, z + h));
    k.block(Vec3::new(c.x - hx, c.y - hy + t, z), Vec3::new(c.x - hx + t, c.y + hy - t, z + h));
    k.block(Vec3::new(c.x + hx - t, c.y - hy + t, z), Vec3::new(c.x + hx, c.y + hy - t, z + h));
}

/// A mast at `at` (world) `h` tall; the flag itself is returned separately
/// via `flag` so it can go into the team-trim stage.
pub fn mast(k: &mut Kit, at: Vec2, h: f32) {
    k.mat(ids::CONCRETE).block((at - Vec2::splat(0.35)).extend(0.0), (at + Vec2::splat(0.35)).extend(0.25));
    k.mat(ids::SCAFFOLD).frustum(at.extend(0.25), 0.07, 0.045, h, 6, true);
    k.frustum(at.extend(h + 0.25), 0.09, 0.09, 0.12, 6, true);
}

/// A team-colour flag on a mast from `mast` (world).
pub fn flag(k: &mut Kit, at: Vec2, h: f32) {
    let top = h + 0.1;
    k.mat(ids::TEAM).block(Vec3::new(at.x + 0.07, at.y - 0.015, top - 0.9), Vec3::new(at.x + 1.5, at.y + 0.015, top));
}

/// A boxy shell centred on `c` (half size `half`) from `z0` up to `top`:
/// tarred plinth and rebar starters (ground level only), frame columns and
/// ring beam, walls, and with `cap` a roof slab and parapet.
pub fn shell(s: &mut Site, c: Vec2, half: Vec2, z0: f32, top: f32, cap: bool) {
    let ground = z0 <= 0.0;
    let base = if ground { PLINTH } else { z0 };
    if ground {
        s.k(Stage::Foundation).mat(sid::ASPHALT).block((c - half - Vec2::splat(0.15)).extend(0.0), (c + half + Vec2::splat(0.15)).extend(PLINTH));
    }
    let bays_x = ((half.x * 2.0 / 3.0).round() as usize).max(1);
    let bays_y = ((half.y * 2.0 / 3.0).round() as usize).max(1);
    let mut cols = vec![];
    for i in 0..=bays_x {
        let x = c.x - half.x + half.x * 2.0 * i as f32 / bays_x as f32;
        cols.extend([Vec2::new(x, c.y - half.y), Vec2::new(x, c.y + half.y)]);
    }
    for j in 1..bays_y {
        let y = c.y - half.y + half.y * 2.0 * j as f32 / bays_y as f32;
        cols.extend([Vec2::new(c.x - half.x, y), Vec2::new(c.x + half.x, y)]);
    }
    let k = s.k(Stage::Frame);
    k.mat(ids::PAINT_DARK);
    for q in &cols {
        k.block((*q - Vec2::splat(0.16)).extend(base), (*q + Vec2::splat(0.16)).extend(top));
    }
    parapet(k, c, half + Vec2::splat(0.1), top - 0.35, 0.35, 0.3, ids::PAINT_DARK);
    if ground {
        let f = s.k(Stage::Foundation);
        for q in &cols {
            f.mat(sid::REBAR).block((*q - Vec2::splat(0.03)).extend(PLINTH), (*q + Vec2::splat(0.03)).extend(PLINTH + 0.9));
        }
    }
    s.k(Stage::Walls).mat(ids::PAINT).block((c - half + Vec2::splat(0.05)).extend(base), (c + half - Vec2::splat(0.05)).extend(top - 0.35));
    if cap {
        let k = s.k(Stage::Roof);
        k.mat(sid::SLATE).block((c - half).extend(top - 0.3), (c + half).extend(top - 0.05));
        parapet(k, c, half + Vec2::splat(0.12), top - 0.05, 0.4, 0.22, ids::CONCRETE);
    }
}

/// Window rows `(z, height)` on every face of a shell except `skip`
/// (side index from `kit::sides`; 9 = none). With `door`, the front face
/// gets an even bay count so a door fits in the middle.
pub fn facade(s: &mut Site, c: Vec2, half: Vec2, skip: usize, door: bool, rows: &[(f32, f32)], r: &mut ChaCha8Rng) {
    let em = s.p.emissive;
    s.k(Stage::Roof).at(Mat4::from_translation(c.extend(0.0)), |k| {
        kit::sides(k, half.x - 0.05, half.y - 0.05, |k, side, w| {
            if side == skip {
                return;
            }
            let mut n = ((w / 3.0).round() as usize).max(1);
            if door && side == 0 && n % 2 == 1 {
                n += 1;
            }
            for i in 0..n {
                let x = -w * 0.5 + w * (i as f32 + 0.5) / n as f32;
                for &(z, h) in rows {
                    window(k, x, z, 1.1, h, super::super::pane_id(r, em, 0.45));
                }
            }
        });
    });
}

/// A four-legged lattice mast from `z0`, `h` tall, tapering from half
/// width `base` to `tip` (world coordinates, steel tube look).
pub fn lattice(k: &mut Kit, at: Vec2, z0: f32, h: f32, base: f32, tip: f32) {
    k.mat(ids::SCAFFOLD);
    let n = ((h / 1.6).round() as usize).max(2);
    let corner = |i: usize, q: usize| {
        let r = base + (tip - base) * i as f32 / n as f32;
        let (sx, sy) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][q];
        Vec3::new(at.x + sx * r, at.y + sy * r, z0 + h * i as f32 / n as f32)
    };
    for i in 0..n {
        for q in 0..4 {
            let nq = (q + 1) % 4;
            k.beam(corner(i, q), corner(i + 1, q), 0.1, 0.1);
            if (i + q) % 2 == 0 {
                k.beam(corner(i, q), corner(i + 1, nq), 0.05, 0.05);
            } else {
                k.beam(corner(i, nq), corner(i + 1, q), 0.05, 0.05);
            }
        }
    }
    for i in 1..=n {
        for q in 0..4 {
            k.beam(corner(i, q), corner(i, (q + 1) % 4), 0.06, 0.06);
        }
    }
}

/// A satellite dish on a pedestal and yoke, radius `r`. PIVOT: the dish
/// turns about the vertical axis through `(at.x, at.y)`; the elevation
/// axle is the cross tube at `at.z + 0.8 + 0.9 r`. All geometry is built
/// around that vertical axis so a game can spin the part on it.
pub fn dish(k: &mut Kit, at: Vec3, r: f32) {
    let hub = at + Vec3::Z * (0.8 + r * 0.9);
    k.mat(ids::PAINT_DARK).frustum(at, 0.35, 0.25, 0.8, 8, true);
    for sx in [-0.4, 0.4] {
        k.beam(at + Vec3::new(sx * 0.5, 0.0, 0.8), hub + Vec3::new(sx, 0.0, 0.0), 0.12, 0.12);
    }
    k.mat(ids::SCAFFOLD).tube(hub - Vec3::X * 0.5, hub + Vec3::X * 0.5, 0.06, 6);
    k.at(Mat4::from_translation(hub) * Mat4::from_rotation_x(1.0), |k| {
        k.mat(ids::PAINT).frustum(Vec3::new(0.0, 0.0, -0.1), 0.2, r, r * 0.3, 18, true);
        k.mat(ids::SCAFFOLD).tube(Vec3::Z * 0.2, Vec3::Z * r * 0.8, 0.03, 5);
        k.mat(ids::PAINT_DARK).block(Vec3::new(-0.1, -0.1, r * 0.8), Vec3::new(0.1, 0.1, r * 0.8 + 0.18));
    });
}

/// A post-and-rail fence from `a` to `b`, `h` tall (world).
pub fn fence(k: &mut Kit, a: Vec2, b: Vec2, h: f32) {
    let n = (((b - a).length() / 2.0).ceil() as usize).max(1);
    k.mat(ids::SCAFFOLD);
    for i in 0..=n {
        let p = a.lerp(b, i as f32 / n as f32);
        k.block((p - Vec2::splat(0.05)).extend(0.0), (p + Vec2::splat(0.05)).extend(h));
    }
    for z in [0.3, h * 0.55, h - 0.04] {
        k.beam(a.extend(z), b.extend(z), 0.04, 0.04);
    }
}

/// A vertical steel ladder at `at` from `z0` to `z1`; the rungs run along X
/// (`along_x`) or Y, `w` wide (world coordinates).
pub fn ladder(k: &mut Kit, at: Vec2, z0: f32, z1: f32, w: f32, along_x: bool) {
    let d = if along_x { Vec2::X } else { Vec2::Y };
    k.mat(ids::SCAFFOLD);
    for sgn in [-0.5f32, 0.5] {
        let p = at + d * (sgn * w);
        k.block((p - Vec2::splat(0.025)).extend(z0), (p + Vec2::splat(0.025)).extend(z1));
    }
    let mut z = z0 + 0.4;
    while z < z1 {
        let (a, b) = (at - d * (w * 0.5), at + d * (w * 0.5));
        k.block((a - Vec2::splat(0.02)).extend(z), (b + Vec2::splat(0.02)).extend(z + 0.03));
        z += 0.4;
    }
}

/// A round band (ring) of material `id` round a vertical cylinder of radius
/// `r` centred at `c` (world), from `z0` to `z1`.
pub fn band(k: &mut Kit, c: Vec2, r: f32, z0: f32, z1: f32, id: u16) {
    k.mat(id).frustum(c.extend(z0), r + 0.04, r + 0.04, z1 - z0, 16, false);
}
