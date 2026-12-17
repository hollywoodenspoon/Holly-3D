//! Radar / Comms Centre (RTS Base): a small operations building, a lattice
//! mast with antennas, a large dish on a turntable pedestal (the part that
//! turns: built round its vertical axis) and a fenced compound with a gate.

use super::parts::{dish, door, facade, fence, lattice, roof_unit, shell, PLINTH};
use super::moving::Motion;
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Mat4, Vec2, Vec3};

const OPS_H: f32 = 4.2;
const MAST_H: f32 = 15.0;
const DISH_R: f32 = 2.0;
/// Turntable pedestal height under the dish.
const PED_H: f32 = 1.6;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, hy, 0.06));
    let c = Vec2::new(0.0, -hy * 0.32);
    let half = Vec2::new(hx * 0.66, hy * 0.38);
    shell(s, c, half, 0.0, OPS_H, true);
    let mut r = kit::rng(s.p.seed, 0x2ADA);
    facade(s, c, half, 9, true, &[(1.4, 1.2)], &mut r);
    ops_fittings(s, c, half);
    let mast = Vec2::new(-hx * 0.62, hy * 0.58);
    s.k(Stage::Foundation).mat(ids::CONCRETE).block((mast - Vec2::splat(0.9)).extend(0.06), (mast + Vec2::splat(0.9)).extend(0.3));
    mast_part(s, mast);
    turntable_dish(s, Vec2::new(hx * 0.42, hy * 0.5));
    compound(s, hx, hy);
}

/// Door, roof units, antennas, team bands.
fn ops_fittings(s: &mut Site, c: Vec2, half: Vec2) {
    let y0 = c.y - half.y + 0.05;
    let k = s.k(Stage::Roof);
    k.at(Mat4::from_translation(Vec3::new(c.x, y0 - 0.03, PLINTH)), |k| {
        door(k, 0.0, 1.8, 2.7);
    });
    for sx in [-0.5f32, 0.45] {
        roof_unit(k, c + Vec2::new(sx * half.x, half.y * 0.3), OPS_H - 0.05, Vec2::new(0.55, 0.45), 0.5);
    }
    // Whip antennas and a small panel array on the roof edge.
    for (i, sx) in [-0.8f32, -0.6, 0.7].into_iter().enumerate() {
        let p = c + Vec2::new(sx * half.x, -half.y * 0.5);
        k.mat(ids::SCAFFOLD).frustum(p.extend(OPS_H + 0.2), 0.04, 0.015, 1.8 + 0.6 * i as f32, 5, true);
        k.mat(ids::PAINT_DARK).block((p - Vec2::splat(0.12)).extend(OPS_H + 0.1), (p + Vec2::splat(0.12)).extend(OPS_H + 0.35));
    }
    let q = c + Vec2::new(half.x * 0.1, -half.y * 0.55);
    k.mat(ids::PAINT).block(Vec3::new(q.x - 0.5, q.y - 0.05, OPS_H + 0.3), Vec3::new(q.x + 0.5, q.y + 0.05, OPS_H + 1.1));
    k.mat(ids::PAINT_DARK).block(Vec3::new(q.x - 0.04, q.y - 0.04, OPS_H + 0.1), Vec3::new(q.x + 0.04, q.y + 0.04, OPS_H + 0.3));
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM);
    t.block(Vec3::new(c.x - half.x - 0.12, y0 - 0.17, OPS_H - 1.0), Vec3::new(c.x + half.x + 0.12, y0 - 0.05, OPS_H - 0.65));
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * (half.x + 0.04);
        t.block(Vec3::new(x - 0.08, c.y - half.y, OPS_H - 1.0), Vec3::new(x + 0.08, c.y + half.y, OPS_H - 0.65));
    }
}

/// Lattice mast with cross-arms, aerials, a beacon and a team band.
fn mast_part(s: &mut Site, at: Vec2) {
    let em = s.p.emissive;
    lattice(s.k(Stage::Roof), at, 0.3, MAST_H, 0.7, 0.3);
    let k = s.k(Stage::Roof);
    for (z, w) in [(MAST_H - 2.0, 1.2f32), (MAST_H - 4.5, 0.9)] {
        k.mat(ids::PAINT_DARK).beam(Vec3::new(at.x - w, at.y, z), Vec3::new(at.x + w, at.y, z), 0.08, 0.08);
        for sx in [-w, w] {
            k.mat(ids::PAINT).block(Vec3::new(at.x + sx - 0.1, at.y - 0.05, z - 0.5), Vec3::new(at.x + sx + 0.1, at.y + 0.05, z + 0.5));
        }
    }
    k.mat(ids::SCAFFOLD).frustum((at).extend(0.3 + MAST_H), 0.04, 0.02, 2.0, 5, true);
    k.mat(if em { sid::LIT } else { sid::GLASS }).block(Vec3::new(at.x - 0.1, at.y - 0.1, MAST_H + 0.3), Vec3::new(at.x + 0.1, at.y + 0.1, MAST_H + 0.5));
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(Vec3::new(at.x - 0.6, at.y - 0.6, 3.0), Vec3::new(at.x + 0.6, at.y + 0.6, 3.5));
}

/// The dish part: concrete foot, turntable pedestal and slewing ring (all
/// round the vertical axis through `at`), then the dish itself.
fn turntable_dish(s: &mut Site, at: Vec2) {
    s.k(Stage::Foundation).mat(ids::CONCRETE).block((at - Vec2::splat(1.3)).extend(0.06), (at + Vec2::splat(1.3)).extend(0.3));
    let k = s.k(Stage::Walls);
    k.mat(ids::CONCRETE).frustum(at.extend(0.3), 0.9, 0.7, PED_H - 0.3, 12, true);
    s.part("dish", Motion::Turn, at.extend(PED_H), Vec3::Z, None, |k| {
        k.mat(ids::PAINT_DARK).frustum(at.extend(PED_H), 1.05, 1.05, 0.15, 16, true);
        k.mat(ids::HAZARD).frustum(at.extend(PED_H + 0.15), 0.95, 0.95, 0.05, 16, false);
        dish(k, at.extend(PED_H + 0.2), DISH_R);
    });
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).frustum(at.extend(0.5), 0.92, 0.82, 0.3, 12, false);
}

/// Perimeter fence with a front gate gap.
fn compound(s: &mut Site, hx: f32, hy: f32) {
    let (fx, fy) = (hx - 0.4, hy - 0.4);
    let k = s.k(Stage::Roof);
    let c = [Vec2::new(-fx, -fy), Vec2::new(fx, -fy), Vec2::new(fx, fy), Vec2::new(-fx, fy)];
    for i in 1..4 {
        fence(k, c[i], c[(i + 1) % 4], 1.8);
    }
    let g = (hx * 0.3).min(1.5);
    fence(k, c[0], Vec2::new(-g, -fy), 1.8);
    fence(k, Vec2::new(g, -fy), c[1], 1.8);
    for sx in [-g, g] {
        k.mat(ids::PAINT_DARK).block(Vec3::new(sx - 0.12, -fy - 0.12, 0.0), Vec3::new(sx + 0.12, -fy + 0.12, 2.2));
        k.mat(ids::HAZARD).block(Vec3::new(sx - 0.13, -fy - 0.13, 1.0), Vec3::new(sx + 0.13, -fy + 0.13, 1.3));
    }
}
