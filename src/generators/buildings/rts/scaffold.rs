//! Generated construction-site parts for every RTS building: the marked-out
//! stage (corner stakes, tape, crates and plank stacks) and the scaffold
//! round the body (standards, ledgers, boards, braces), plus a site crane
//! on big footprints. All of it is temporary and gone once complete.

use super::ids;
use super::site::{Site, Stage};
use crate::generators::kit::Kit;
use bevy::math::{Mat4, Vec2, Vec3};
use rand::Rng;

/// Scaffold stand-off from the walls, lift height and bay width.
const GAP: f32 = 0.7;
const LIFT: f32 = 2.0;
const BAY: f32 = 2.4;
/// Footprints at least this long get a site crane.
pub const CRANE_FROM: f32 = 16.0;

pub fn build(s: &mut Site) {
    if s.field {
        // Field works: tape and stakes only, no scaffold or crane.
        let (hx, hy) = (s.hx, s.hy);
        marked(s, Vec2::ZERO, hx, hy);
        return;
    }
    // The frame's top, not masts or aerials on the roof.
    let top = s.extent(Stage::Frame).map_or(3.0, |(_, hi)| hi);
    let (hx, hy) = (s.hx, s.hy);
    let (c, half, base) = match s.scaffold_box {
        Some((c, h)) => (c, h, Vec2::new(h.x + 2.9, 0.0)),
        None => (Vec2::ZERO, Vec2::new(hx, hy), Vec2::new(hx + 2.9, hy + 2.9)),
    };
    marked(s, c, half.x, half.y);
    let big = 2.0 * hx.max(hy) >= CRANE_FROM;
    s.k(Stage::Scaffold).at(Mat4::from_translation(c.extend(0.0)), |k| {
        scaffold(k, half.x + GAP, half.y + GAP, top);
        if big {
            crane(k, base, half, top);
        }
    });
}

/// Stakes round the box at `o` (half size `hx`, `hy`), crates in front.
fn marked(s: &mut Site, o: Vec2, hx: f32, hy: f32) {
    let corners = [Vec2::new(-hx, -hy), Vec2::new(hx, -hy), Vec2::new(hx, hy), Vec2::new(-hx, hy)].map(|c| c + o);
    let k = s.k(Stage::Marked);
    for (i, c) in corners.iter().enumerate() {
        k.mat(ids::PLANKS).block((*c - Vec2::splat(0.05)).extend(0.0), (*c + Vec2::splat(0.05)).extend(0.8));
        k.mat(ids::HAZARD).block((*c - Vec2::splat(0.06)).extend(0.65), (*c + Vec2::splat(0.06)).extend(0.85));
        // Marker tape to the next stake.
        let n = corners[(i + 1) % 4];
        k.mat(ids::HAZARD).beam(c.extend(0.7), n.extend(0.7), 0.04, 0.04);
    }
    // Site crates and plank stacks beside the front-left corner.
    let n = s.r.gen_range(3..=5);
    for i in 0..n {
        let x = o.x - hx + 0.6 + i as f32 * 1.1;
        let y = o.y - hy - 1.2 - s.r.gen_range(0.0..0.4);
        let h = s.r.gen_range(0.5..0.9);
        let k = s.k(Stage::Marked);
        if i % 2 == 0 {
            k.mat(ids::PAINT).block(Vec3::new(x - 0.45, y - 0.35, 0.0), Vec3::new(x + 0.45, y + 0.35, h));
            k.mat(ids::PAINT_DARK).block(Vec3::new(x - 0.47, y - 0.1, h * 0.4), Vec3::new(x + 0.47, y + 0.1, h * 0.6));
        } else {
            for l in 0..3 {
                let z = l as f32 * 0.12;
                k.mat(ids::PLANKS).block(Vec3::new(x - 0.5, y - 0.3, z), Vec3::new(x + 0.5, y + 0.3, z + 0.1));
            }
        }
    }
}

fn scaffold(k: &mut Kit, ax: f32, ay: f32, top: f32) {
    let lifts = ((top / LIFT).ceil() as usize).max(1);
    // Inner and outer standards on each side, bay by bay.
    let sides = [(Vec2::new(-ax, -ay), Vec2::new(ax, -ay), -Vec2::Y), (Vec2::new(ax, -ay), Vec2::new(ax, ay), Vec2::X), (Vec2::new(ax, ay), Vec2::new(-ax, ay), Vec2::Y), (Vec2::new(-ax, ay), Vec2::new(-ax, -ay), -Vec2::X)];
    for (a, b, out) in sides {
        let len = (b - a).length();
        let bays = ((len / BAY).round() as usize).max(1);
        for i in 0..=bays {
            let p = a.lerp(b, i as f32 / bays as f32);
            for q in [p, p + out * 0.9] {
                k.mat(ids::SCAFFOLD).block((q - Vec2::splat(0.04)).extend(0.0), (q + Vec2::splat(0.04)).extend(lifts as f32 * LIFT + 1.0));
            }
        }
        for l in 1..=lifts {
            let z = l as f32 * LIFT;
            for o in [0.0, 0.9] {
                k.mat(ids::SCAFFOLD).beam((a + out * o).extend(z), (b + out * o).extend(z), 0.06, 0.06);
                // Guard rail on the outside.
                if o > 0.0 {
                    k.beam((a + out * o).extend(z + 1.0), (b + out * o).extend(z + 1.0), 0.05, 0.05);
                }
            }
            // Boards between the standards.
            let (c0, c1) = (a + out * 0.05, b + out * 0.85);
            let (mn, mx) = (c0.min(c1), c0.max(c1));
            k.mat(ids::PLANKS).block(mn.extend(z + 0.03), mx.extend(z + 0.08));
        }
        // One diagonal brace per side on the outer face.
        let o = out * 0.95;
        k.mat(ids::SCAFFOLD).beam((a + o).extend(0.1), (a.lerp(b, 0.5) + o).extend(LIFT * lifts as f32), 0.05, 0.05);
    }
}

/// A small tower crane at `base` (beside the box of half size `half`, both
/// round its centre), jib over the building.
fn crane(k: &mut Kit, base: Vec2, half: Vec2, top: f32) {
    let h = top + 8.0;
    // Its base stands on the tile, off the pad.
    k.mat(ids::CONCRETE).block((base - Vec2::splat(1.0)).extend(-super::PAD_H), (base + Vec2::splat(1.0)).extend(0.5));
    let m = 0.55;
    for (dx, dy) in [(-m, -m), (m, -m), (m, m), (-m, m)] {
        let c = base + Vec2::new(dx, dy);
        k.mat(ids::HAZARD).block((c - Vec2::splat(0.08)).extend(0.5), (c + Vec2::splat(0.08)).extend(h));
    }
    let mut z = 1.5;
    while z < h {
        for (a, b) in [(Vec2::new(-m, -m), Vec2::new(m, m)), (Vec2::new(m, -m), Vec2::new(-m, m))] {
            k.beam((base + a).extend(z), (base + b).extend(z + 1.5), 0.05, 0.05);
        }
        z += 3.0;
    }
    // Slewing cab, jib over the site and counter-jib with its weight.
    k.mat(ids::PAINT_DARK).block((base - Vec2::splat(0.9)).extend(h), (base + Vec2::splat(0.9)).extend(h + 1.4));
    let dir = (-base).normalize_or_zero();
    let jib = (half.x.max(half.y) * 2.0).max(10.0);
    k.mat(ids::HAZARD).beam(base.extend(h + 1.6), (base + dir * jib).extend(h + 1.6), 0.5, 0.6);
    k.beam(base.extend(h + 1.6), (base - dir * jib * 0.3).extend(h + 1.6), 0.5, 0.6);
    let cw = base - dir * jib * 0.28;
    k.mat(ids::CONCRETE).block((cw - Vec2::splat(0.6)).extend(h + 0.4), (cw + Vec2::splat(0.6)).extend(h + 1.3));
    // Hook line and hook block over the middle.
    let hook = base + dir * jib * 0.6;
    k.mat(ids::SCAFFOLD).beam(hook.extend(h + 1.3), hook.extend(top + 2.0), 0.04, 0.04);
    k.mat(ids::PAINT_DARK).block((hook - Vec2::splat(0.25)).extend(top + 1.6), (hook + Vec2::splat(0.25)).extend(top + 2.0));
}
