//! Storage Silo (RTS Base): a pair of tall silos on a concrete base joined
//! by a top gantry, with an access ladder, domed roofs with a hatch, a
//! small control hut and a sight gauge whose HAZARD-coloured fill column
//! rises with `rts.fill` (the only HAZARD above ground level here).

use super::parts::{band, facade, ladder, shell};
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Vec2, Vec3};

const R: f32 = 1.9;
const H: f32 = 11.0;
/// Sight gauge: bottom and usable height.
pub const GAUGE_Z0: f32 = 1.0;
pub const GAUGE_LEN: f32 = 8.0;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    let (fx, fy) = (hx / 5.0, hy / 4.0);
    let sx = 2.2 * fx.min(1.2);
    let cy = 0.4 * fy;
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, hy, 0.12));
    let cs = [Vec2::new(-sx, cy), Vec2::new(sx, cy)];
    for c in cs {
        silo(s, c);
    }
    gantry(s, cs);
    gauge(s, Vec2::new(cs[0].x - 1.1, cs[0].y - (R * R - 1.1f32 * 1.1).sqrt() - 0.3));
    let hut_c = Vec2::new(0.0, -2.7 * fy);
    let hut_h = Vec2::new(1.5, 1.0);
    shell(s, hut_c, hut_h, 0.0, 3.0, true);
    let mut r = kit::rng(s.p.seed, 0x5110);
    facade(s, hut_c, hut_h, 9, false, &[(1.0, 1.0)], &mut r);
    let k = s.k(Stage::Roof);
    k.mat(ids::PAINT_DARK).block(Vec3::new(hut_c.x - 0.6, hut_c.y - hut_h.y - 0.7, 0.0), Vec3::new(hut_c.x + 0.6, hut_c.y - hut_h.y, 2.3));
    k.mat(ids::PAINT_DARK).block(Vec3::new(hut_c.x - 1.0, hut_c.y, 3.0), Vec3::new(hut_c.x - 0.5, hut_c.y + 0.5, 3.4));
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(Vec3::new(hut_c.x - hut_h.x - 0.12, hut_c.y - hut_h.y - 0.17, 2.0), Vec3::new(hut_c.x + hut_h.x + 0.12, hut_c.y - hut_h.y - 0.05, 2.4));
}

/// One silo: ribs, body, dome, hatch, hopper cone foot and team band.
fn silo(s: &mut Site, c: Vec2) {
    let f = s.k(Stage::Foundation);
    f.mat(ids::CONCRETE).block((c - Vec2::splat(R + 0.25)).extend(0.12), (c + Vec2::splat(R + 0.25)).extend(0.4));
    let k = s.k(Stage::Frame);
    k.mat(ids::PAINT_DARK);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        let p = c + Vec2::new(a.cos(), a.sin()) * (R + 0.02);
        k.block((p - Vec2::splat(0.1)).extend(0.4), (p + Vec2::splat(0.1)).extend(H - 0.4));
    }
    for z in [3.0, 6.0, 9.0] {
        band(k, c, R + 0.04, z, z + 0.14, ids::PAINT_DARK);
    }
    s.k(Stage::Walls).mat(ids::PAINT).frustum(c.extend(0.4), R, R, H - 0.4, 16, true);
    let k = s.k(Stage::Roof);
    k.mat(sid::SLATE).frustum(c.extend(H), R + 0.1, 0.6, 1.0, 16, true);
    k.mat(ids::PAINT_DARK).frustum(c.extend(H + 1.0), 0.45, 0.45, 0.15, 8, true);
    // Top hatch with a lid and a hinge block.
    k.mat(ids::CONCRETE).block(Vec3::new(c.x - 0.3, c.y - 0.3, H + 1.15), Vec3::new(c.x + 0.3, c.y + 0.3, H + 1.3));
    k.mat(ids::PAINT_DARK).block(Vec3::new(c.x + 0.25, c.y - 0.15, H + 1.3), Vec3::new(c.x + 0.4, c.y + 0.15, H + 1.45));
    // Discharge chute at the foot.
    k.mat(ids::PAINT).frustum((c + Vec2::new(0.0, R)).extend(0.5), 0.4, 0.2, 0.7, 8, true);
    let t = s.k(Stage::Team);
    band(t, c, R, H - 2.4, H - 1.6, ids::TEAM);
}

/// Top gantry joining the silos, with rails, and the access ladder.
fn gantry(s: &mut Site, cs: [Vec2; 2]) {
    let (a, b) = (cs[0], cs[1]);
    let z = H - 0.5;
    let k = s.k(Stage::Roof);
    k.mat(ids::SCAFFOLD).block(Vec3::new(a.x, a.y - 0.4, z), Vec3::new(b.x, a.y + 0.4, z + 0.07));
    for sy in [-0.4f32, 0.4] {
        k.beam(Vec3::new(a.x, a.y + sy, z + 1.0), Vec3::new(b.x, a.y + sy, z + 1.0), 0.05, 0.05);
        k.beam(Vec3::new(a.x, a.y + sy, z + 0.5), Vec3::new(b.x, a.y + sy, z + 0.5), 0.04, 0.04);
        for i in 0..=4 {
            let x = a.x + (b.x - a.x) * i as f32 / 4.0;
            k.block(Vec3::new(x - 0.03, a.y + sy - 0.03, z), Vec3::new(x + 0.03, a.y + sy + 0.03, z + 1.0));
        }
    }
    let mid = (a.x + b.x) * 0.5;
    k.mat(ids::PAINT_DARK).beam(Vec3::new(mid, a.y, 0.4), Vec3::new(mid, a.y, z), 0.14, 0.14);
    ladder(k, Vec2::new(b.x + R + 0.12, b.y), 0.4, H - 0.2, 0.5, false);
    // Cage hoops.
    k.mat(ids::SCAFFOLD);
    let mut hz = 3.0;
    while hz < H - 0.4 {
        let p = Vec2::new(b.x + R + 0.12, b.y);
        k.block(Vec3::new(p.x + 0.35, p.y - 0.3, hz), Vec3::new(p.x + 0.4, p.y + 0.3, hz + 0.04));
        hz += 1.4;
    }
}

/// The sight gauge: a glass-fronted housing, with the fill column in front
/// of the pane rising to `GAUGE_Z0 + GAUGE_LEN * fill`.
fn gauge(s: &mut Site, at: Vec2) {
    let fill = s.p.rts.fill.clamp(0.0, 1.0);
    let top = GAUGE_Z0 + GAUGE_LEN * fill;
    let k = s.k(Stage::Roof);
    k.mat(ids::PAINT_DARK).block(Vec3::new(at.x - 0.22, at.y - 0.02, GAUGE_Z0 - 0.15), Vec3::new(at.x + 0.22, at.y + 0.22, GAUGE_Z0 + GAUGE_LEN + 0.15));
    k.mat(sid::GLASS).block(Vec3::new(at.x - 0.1, at.y - 0.06, GAUGE_Z0), Vec3::new(at.x + 0.1, at.y - 0.02, GAUGE_Z0 + GAUGE_LEN));
    for i in 0..=4 {
        let z = GAUGE_Z0 + GAUGE_LEN * i as f32 / 4.0;
        k.mat(ids::SCAFFOLD).block(Vec3::new(at.x + 0.12, at.y - 0.05, z - 0.02), Vec3::new(at.x + 0.3, at.y - 0.02, z + 0.02));
    }
    if fill > 0.001 {
        k.mat(ids::HAZARD).block(Vec3::new(at.x - 0.07, at.y - 0.05, GAUGE_Z0), Vec3::new(at.x + 0.07, at.y - 0.01, top));
    }
    // Brackets back to the silo wall.
    for z in [GAUGE_Z0 + 1.0, GAUGE_Z0 + GAUGE_LEN - 1.0] {
        k.mat(ids::SCAFFOLD).block(Vec3::new(at.x - 0.04, at.y + 0.2, z), Vec3::new(at.x + 0.04, at.y + 0.5, z + 0.06));
    }
}

