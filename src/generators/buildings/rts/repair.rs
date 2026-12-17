//! Repair Bay (RTS Base): an open concrete service pad with hazard-striped
//! bay markings, an overhead portal gantry (two legs and a beam) over the
//! bay with a hoist trolley, two articulated repair arms on pedestals (each
//! a separate part built round its own pivot), a workshop hut with a roller
//! door and tool racks. Gantry legs and beam stay low; the arms and hoist
//! are roof-stage.

use super::parts::{facade, fence, roof_unit, shell, PLINTH};
use super::moving::Motion;
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid, Kit};
use bevy::math::{Mat4, Quat, Vec2, Vec3};

const GANTRY_H: f32 = 6.8;
const HUT_H: f32 = 3.6;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    pad(s);
    let hut_c = Vec2::new(-hx + 3.6, hy - 3.4);
    let hut_h = Vec2::new(3.0, 2.6);
    shell(s, hut_c, hut_h, 0.0, HUT_H, true);
    let mut r = kit::rng(s.p.seed, 0x4E9A);
    facade(s, hut_c, hut_h, 0, false, &[(1.4, 1.0)], &mut r);
    hut(s, hut_c, hut_h);
    let gy = -1.2;
    gantry(s, hx - 1.4, gy);
    for sx in [-1.0f32, 1.0] {
        arm(s, Vec2::new(sx * (hx - 3.4), gy - 3.2), if sx < 0.0 { 0.9 } else { 2.2 }, sx);
    }
    let f = Vec2::new(hx - 0.25, hy - 0.25);
    fence(s.k(Stage::Roof), Vec2::new(-hx + 7.4, f.y), f, 1.5);
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    for sx in [-1.0f32, 1.0] {
        let x = sx * (hx - 0.6);
        k.mat(ids::PAINT_DARK).frustum(Vec3::new(x, -hy + 0.6, 0.06), 0.06, 0.04, 4.2, 6, true);
        k.mat(glow).block(Vec3::new(x - 0.25, -hy + 0.45, 4.2), Vec3::new(x + 0.25, -hy + 0.75, 4.3));
    }
}

/// The concrete service pad, hazard bay outline, bay lines and wheel stops.
fn pad(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    let f = s.k(Stage::Foundation);
    f.mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, hy, 0.06));
    let (bx, by0, by1) = (hx - 1.4, -hy + 1.4, hy - 6.2);
    f.mat(ids::HAZARD);
    for (a, b) in [(Vec2::new(-bx, by0), Vec2::new(bx, by0)), (Vec2::new(-bx, by1), Vec2::new(bx, by1))] {
        let n = ((b.x - a.x) / 1.2) as usize;
        for i in 0..n {
            if i % 2 == 0 {
                f.block(Vec3::new(a.x + i as f32 * 1.2, a.y - 0.12, 0.06), Vec3::new(a.x + (i + 1) as f32 * 1.2, a.y + 0.12, 0.08));
            }
        }
    }
    for sx in [-bx, bx] {
        f.block(Vec3::new(sx - 0.12, by0, 0.06), Vec3::new(sx + 0.12, by1, 0.08));
    }
    f.mat(sid::LANE);
    for sx in [-2.4f32, 2.4] {
        f.block(Vec3::new(sx - 0.05, by0 + 0.6, 0.06), Vec3::new(sx + 0.05, by1 - 0.6, 0.075));
        f.mat(ids::PAINT_DARK).block(Vec3::new(sx - 0.4, by1 - 1.4, 0.06), Vec3::new(sx + 0.4, by1 - 1.2, 0.2));
        f.mat(sid::LANE);
    }
    f.block(Vec3::new(-bx + 0.6, (by0 + by1) * 0.5 - 0.05, 0.06), Vec3::new(bx - 0.6, (by0 + by1) * 0.5 + 0.05, 0.075));
}

/// Portal gantry spanning the bay: two legs on footings, a box beam, rails
/// and a hoist trolley (its own part: hook block hangs on a cable).
fn gantry(s: &mut Site, hw: f32, y: f32) {
    let top = GANTRY_H;
    let em = if s.p.emissive { sid::LIT } else { sid::GLASS };
    for sx in [-hw, hw] {
        s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(sx - 0.7, y - 0.7, 0.06), Vec3::new(sx + 0.7, y + 0.7, 0.4));
        let k = s.k(Stage::Frame);
        k.mat(ids::PAINT_DARK).block(Vec3::new(sx - 0.25, y - 0.25, 0.4), Vec3::new(sx + 0.25, y + 0.25, top));
        k.mat(ids::HAZARD).block(Vec3::new(sx - 0.27, y - 0.27, 0.4), Vec3::new(sx + 0.27, y + 0.27, 1.0));
        k.mat(ids::PAINT_DARK).beam(Vec3::new(sx, y - 0.3, 0.8), Vec3::new(sx, y - 1.3, 0.4), 0.12, 0.12);
        k.beam(Vec3::new(sx, y + 0.3, 0.8), Vec3::new(sx, y + 1.3, 0.4), 0.12, 0.12);
        k.beam(Vec3::new(sx, y - 0.3, top - 0.9), Vec3::new(sx - sx.signum() * 0.9, y, top - 0.1), 0.1, 0.1);
        k.beam(Vec3::new(sx, y - 0.3, top - 1.0), Vec3::new(sx, y - 0.3, top - 0.1), 0.1, 0.1);
    }
    let k = s.k(Stage::Frame);
    k.mat(ids::PAINT).block(Vec3::new(-hw - 0.5, y - 0.35, top), Vec3::new(hw + 0.5, y + 0.35, top + 0.7));
    s.k(Stage::Team).mat(ids::TEAM).block(Vec3::new(-hw - 0.5, y - 0.37, top + 0.2), Vec3::new(hw + 0.5, y - 0.35, top + 0.5));
    let k = s.k(Stage::Roof);
    k.mat(ids::SCAFFOLD).block(Vec3::new(-hw - 0.5, y - 0.1, top + 0.7), Vec3::new(hw + 0.5, y + 0.1, top + 0.8));
    // Hoist trolley at x = 1.0: bogie, drum, cable and hook block.
    let tx = 1.0;
    k.mat(ids::PAINT_DARK).block(Vec3::new(tx - 0.7, y - 0.5, top + 0.8), Vec3::new(tx + 0.7, y + 0.5, top + 1.5));
    k.mat(ids::SCAFFOLD).tube(Vec3::new(tx, y - 0.4, top + 1.1), Vec3::new(tx, y + 0.4, top + 1.1), 0.22, 10);
    k.tube(Vec3::new(tx, y, top + 0.7), Vec3::new(tx, y, 3.4), 0.02, 4);
    k.mat(ids::HAZARD).block(Vec3::new(tx - 0.2, y - 0.2, 2.9), Vec3::new(tx + 0.2, y + 0.2, 3.4));
    k.mat(ids::PAINT_DARK).block(Vec3::new(tx - 0.04, y - 0.04, 2.5), Vec3::new(tx + 0.04, y + 0.04, 2.9));
    k.mat(em).block(Vec3::new(tx + 0.7, y - 0.1, top + 1.0), Vec3::new(tx + 0.8, y + 0.1, top + 1.2));
}

/// One repair arm round its own pivot: concrete pedestal, a turntable that
/// yaws `yaw` about the vertical axis through `at`, a shoulder joint, an
/// upper arm, an elbow and a forearm with a tool head. Built about `at` so a
/// game can joint it: base turn axis = Z at `at`, shoulder axle along local
/// X at z = 1.7, elbow axle along local X at the upper arm's tip.
fn arm(s: &mut Site, at: Vec2, yaw: f32, side: f32) {
    let k = s.k(Stage::Roof);
    k.mat(ids::CONCRETE).frustum(at.extend(0.06), 0.8, 0.7, 1.2, 12, true);
    k.mat(ids::HAZARD).frustum(at.extend(0.06), 0.84, 0.84, 0.12, 12, false);
    let name = if side < 0.0 { "arm_left" } else { "arm_right" };
    s.part(name, Motion::Turn, at.extend(1.26), Vec3::Z, Some((-150.0, 150.0)), |k| {
        k.at(Mat4::from_translation(at.extend(1.26)) * Mat4::from_rotation_z(yaw), |k| turret(k, side));
    });
}

fn turret(k: &mut Kit, side: f32) {
    k.mat(ids::PAINT_DARK).frustum(Vec3::ZERO, 0.55, 0.5, 0.5, 12, true);
    k.mat(ids::PAINT).block(Vec3::new(-0.4, -0.3, 0.5), Vec3::new(0.4, 0.3, 1.1));
    k.mat(ids::SCAFFOLD).tube(Vec3::new(-0.55, 0.0, 1.0), Vec3::new(0.55, 0.0, 1.0), 0.14, 10);
    let upper = Mat4::from_translation(Vec3::new(0.0, 0.0, 1.0)) * Mat4::from_rotation_x(-0.55 * side.signum().max(0.6));
    k.at(upper, |k| {
        k.mat(ids::PAINT).beam(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 2.6), 0.28, 0.28);
        k.mat(ids::HAZARD).block(Vec3::new(-0.16, -0.16, 0.8), Vec3::new(0.16, 0.16, 1.0));
        k.mat(ids::SCAFFOLD).tube(Vec3::new(-0.25, 0.0, 2.6), Vec3::new(0.25, 0.0, 2.6), 0.12, 10);
        let fore = Mat4::from_translation(Vec3::new(0.0, 0.0, 2.6)) * Mat4::from_quat(Quat::from_rotation_x(1.9));
        k.at(fore, |k| {
            k.mat(ids::PAINT).beam(Vec3::ZERO, Vec3::new(0.0, 0.0, 2.0), 0.2, 0.2);
            k.mat(ids::PAINT_DARK).block(Vec3::new(-0.14, -0.14, 2.0), Vec3::new(0.14, 0.14, 2.4));
            k.mat(ids::HAZARD).frustum(Vec3::new(0.0, 0.0, 2.4), 0.1, 0.02, 0.3, 6, true);
        });
    });
}

/// Workshop hut details: roller door, roof unit, tool racks, team band.
fn hut(s: &mut Site, c: Vec2, half: Vec2) {
    let y0 = c.y - half.y;
    let k = s.k(Stage::Roof);
    let w = 2.8;
    k.mat(ids::PAINT_DARK);
    k.block(Vec3::new(c.x - w * 0.5 - 0.15, y0 - 0.12, PLINTH), Vec3::new(c.x - w * 0.5, y0, 2.8));
    k.block(Vec3::new(c.x + w * 0.5, y0 - 0.12, PLINTH), Vec3::new(c.x + w * 0.5 + 0.15, y0, 2.8));
    k.block(Vec3::new(c.x - w * 0.5 - 0.15, y0 - 0.18, 2.65), Vec3::new(c.x + w * 0.5 + 0.15, y0, 2.95));
    for i in 0..6 {
        let z = PLINTH + 0.05 + i as f32 * 0.4;
        k.mat(ids::PAINT).block(Vec3::new(c.x - w * 0.5, y0 - 0.07, z), Vec3::new(c.x + w * 0.5, y0, z + 0.36));
    }
    k.mat(ids::HAZARD).block(Vec3::new(c.x - w * 0.5, y0 - 0.9, 0.06), Vec3::new(c.x + w * 0.5, y0 - 0.7, 0.1));
    // Tool racks on the front, either side of the door, and a side window.
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * (w * 0.5 + 0.9);
        k.mat(ids::SCAFFOLD).block(Vec3::new(x - 0.5, y0 - 0.12, 1.4), Vec3::new(x + 0.5, y0 - 0.1, 1.5));
        k.mat(ids::PAINT_DARK).block(Vec3::new(x - 0.5, y0 - 0.2, 0.3), Vec3::new(x + 0.5, y0 - 0.05, 0.4));
        for i in 0..4 {
            k.mat(if i % 2 == 0 { ids::HAZARD } else { ids::PAINT }).block(Vec3::new(x - 0.4 + i as f32 * 0.25, y0 - 0.22, 1.0), Vec3::new(x - 0.32 + i as f32 * 0.25, y0 - 0.12, 1.4));
        }
    }
    roof_unit(k, c + Vec2::new(0.8, 0.5), HUT_H - 0.05, Vec2::new(0.6, 0.5), 0.6);
    s.k(Stage::Team).mat(ids::TEAM).block(Vec3::new(c.x - half.x - 0.12, y0 - 0.2, HUT_H - 0.9), Vec3::new(c.x + half.x + 0.12, y0 - 0.08, HUT_H - 0.6));
}
