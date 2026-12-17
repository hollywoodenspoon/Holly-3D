//! Ore Refinery (RTS Base): a processing hall with a roller door, three
//! vertical settling tanks linked by a catwalk and pipes, an inclined
//! conveyor gantry, a canopied truck unloading bay and a slewing loading
//! crane (its own part: everything is built round the vertical pivot axis).

use super::parts::{band, door, facade, ladder, roof_unit, shell, PLINTH};
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Mat4, Vec2, Vec3};

const HALL_H: f32 = 6.0;
/// Tank centres, radius and heights.
const TANK_R: f32 = 1.7;
const TANKS: [(f32, f32, f32); 3] = [(6.0, 5.0, 9.5), (6.0, 1.0, 10.5), (6.0, -3.0, 8.5)];
const CAT_Z: f32 = 7.8;
/// Crane pivot (world XY), mast height and slew yaw.
const CRANE: Vec2 = Vec2::new(7.0, -5.8);
const CRANE_H: f32 = 4.6;
const CRANE_YAW: f32 = std::f32::consts::PI + 0.35;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    let (fx, fy) = (hx / 10.0, hy / 8.0);
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, hy, 0.06));
    let hall_c = Vec2::new(-3.2 * fx, 1.2 * fy);
    let hall_h = Vec2::new(5.2 * fx, 3.4 * fy);
    shell(s, hall_c, hall_h, 0.0, HALL_H, true);
    let mut r = kit::rng(s.p.seed, 0x4EF1);
    facade(s, hall_c, hall_h, 9, true, &[(1.6, 1.2)], &mut r);
    hall_fittings(s, hall_c, hall_h);
    for &(x, y, h) in &TANKS {
        tank(s, Vec2::new(x * fx, y * fy), h);
    }
    catwalk(s, fx, fy);
    pipes(s, hall_c, hall_h, fx, fy);
    conveyor(s, hall_c, hall_h, fx, fy);
    bay(s, hall_c, hall_h, hy);
    crane(s, Vec2::new(CRANE.x * fx, CRANE.y * fy));
}

/// Roller door, roof units, team band round the hall.
fn hall_fittings(s: &mut Site, c: Vec2, half: Vec2) {
    let y0 = c.y - half.y + 0.05;
    let k = s.k(Stage::Roof);
    k.at(Mat4::from_translation(Vec3::new(c.x, y0 - 0.03, PLINTH)), |k| {
        door(k, 0.0, 3.6, 3.6);
    });
    for sx in [-0.5f32, 0.45] {
        roof_unit(k, c + Vec2::new(sx * half.x, half.y * 0.45), HALL_H - 0.05, Vec2::new(0.7, 0.55), 0.6);
    }
    k.mat(ids::PAINT_DARK).frustum((c + Vec2::new(0.0, -half.y * 0.4)).extend(HALL_H - 0.05), 0.45, 0.45, 1.4, 10, true);
    k.mat(ids::SCAFFOLD).frustum((c + Vec2::new(0.0, -half.y * 0.4)).extend(HALL_H + 1.35), 0.6, 0.08, 0.3, 10, true);
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM);
    t.block(Vec3::new(c.x - half.x - 0.12, y0 - 0.17, HALL_H - 1.1), Vec3::new(c.x + half.x + 0.12, y0 - 0.05, HALL_H - 0.7));
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * (half.x + 0.04);
        t.block(Vec3::new(x - 0.08, c.y - half.y, HALL_H - 1.1), Vec3::new(x + 0.08, c.y + half.y, HALL_H - 0.7));
    }
}

/// One settling tank: footing, shell with weld bands, dome, ladder, team band.
fn tank(s: &mut Site, c: Vec2, h: f32) {
    s.k(Stage::Foundation).mat(ids::CONCRETE).block((c - Vec2::splat(TANK_R + 0.3)).extend(0.06), (c + Vec2::splat(TANK_R + 0.3)).extend(PLINTH));
    s.k(Stage::Walls).mat(ids::PAINT).frustum(c.extend(PLINTH), TANK_R, TANK_R, h - PLINTH, 16, true);
    let k = s.k(Stage::Frame);
    for z in [2.5, 5.0, 7.5] {
        if z < h - 1.0 {
            band(k, c, TANK_R, z, z + 0.14, ids::PAINT_DARK);
        }
    }
    let em = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    k.mat(sid::SLATE).frustum(c.extend(h), TANK_R + 0.08, 0.5, 0.8, 16, true);
    k.mat(ids::PAINT_DARK).frustum((c + Vec2::ZERO).extend(h + 0.8), 0.3, 0.3, 0.25, 8, true);
    ladder(k, Vec2::new(c.x + TANK_R + 0.12, c.y), 0.3, h - 0.4, 0.5, false);
    // Sight port and inlet valve.
    k.mat(em).block(Vec3::new(c.x - 0.2, c.y - TANK_R - 0.04, 1.4), Vec3::new(c.x + 0.2, c.y - TANK_R, 2.2));
    k.mat(ids::HAZARD).block(Vec3::new(c.x - 0.3, c.y - TANK_R - 0.1, 0.4), Vec3::new(c.x + 0.3, c.y - TANK_R, 0.8));
    let t = s.k(Stage::Team);
    band(t, c, TANK_R, h - 2.2, h - 1.5, ids::TEAM);
}

/// A catwalk along the tanks' west tangent with rails and a ladder down.
fn catwalk(s: &mut Site, fx: f32, fy: f32) {
    let (x0, x1) = (3.6 * fx, 4.45 * fx);
    let (y0, y1) = (-4.6 * fy, 6.7 * fy);
    let k = s.k(Stage::Roof);
    k.mat(ids::SCAFFOLD).block(Vec3::new(x0, y0, CAT_Z), Vec3::new(x1, y1, CAT_Z + 0.08));
    let n = ((y1 - y0) / 2.0).ceil() as usize;
    for i in 0..=n {
        let y = y0 + (y1 - y0) * i as f32 / n as f32;
        k.block(Vec3::new(x0, y - 0.04, CAT_Z), Vec3::new(x0 + 0.08, y + 0.04, CAT_Z + 1.1));
    }
    k.beam(Vec3::new(x0 + 0.04, y0, CAT_Z + 1.1), Vec3::new(x0 + 0.04, y1, CAT_Z + 1.1), 0.06, 0.06);
    k.beam(Vec3::new(x0 + 0.04, y0, CAT_Z + 0.55), Vec3::new(x0 + 0.04, y1, CAT_Z + 0.55), 0.05, 0.05);
    for y in [y0 + 0.1, y1 - 0.1] {
        k.block(Vec3::new(x0, y - 0.1, 0.06), Vec3::new(x0 + 0.15, y + 0.1, CAT_Z));
    }
    ladder(k, Vec2::new(x0 - 0.05, y0 + 0.1), 0.06, CAT_Z + 1.0, 0.5, false);
}

/// Process pipes hall to tanks, with valve blocks.
fn pipes(s: &mut Site, hc: Vec2, hh: Vec2, fx: f32, fy: f32) {
    let k = s.k(Stage::Roof);
    let xe = hc.x + hh.x;
    for (j, &(_, y, _)) in TANKS.iter().enumerate() {
        let (y, z) = (y * fy, 2.6 + 0.35 * j as f32);
        k.mat(ids::PAINT).tube(Vec3::new(xe - 0.05, y, z), Vec3::new((6.0 - TANK_R) * fx + 0.1, y, z), 0.18, 8);
        k.mat(sid::IRON).block(Vec3::new(xe + 0.9, y - 0.25, z - 0.25), Vec3::new(xe + 1.2, y + 0.25, z + 0.25));
        k.mat(ids::PAINT_DARK).block(Vec3::new(xe + 1.0, y - 0.04, z + 0.25), Vec3::new(xe + 1.1, y + 0.04, z + 0.6));
    }
}

/// Inclined conveyor from a feed hopper up to the hall roof.
fn conveyor(s: &mut Site, hc: Vec2, hh: Vec2, fx: f32, fy: f32) {
    let a = Vec3::new(-8.6 * fx, 6.9 * fy, 1.3);
    let b = Vec3::new(hc.x + 0.4, hc.y + hh.y + 0.1, HALL_H + 0.3);
    let k = s.k(Stage::Roof);
    k.mat(ids::CONCRETE).block(Vec3::new(a.x - 0.8, a.y - 0.6, 0.06), Vec3::new(a.x + 0.4, a.y + 0.6, 0.6));
    k.mat(ids::PAINT).frustum(Vec3::new(a.x - 0.2, a.y, 0.6), 0.2, 0.7, 0.8, 8, true);
    k.mat(ids::PAINT_DARK).beam(a, b, 1.0, 0.7);
    k.mat(sid::IRON).beam(a + Vec3::Z * 0.36, b + Vec3::Z * 0.36, 0.7, 0.05);
    for t in [0.35f32, 0.75] {
        let p = a.lerp(b, t);
        k.mat(ids::SCAFFOLD).block(Vec3::new(p.x - 0.5, p.y - 0.06, 0.06), Vec3::new(p.x - 0.4, p.y + 0.06, p.z));
        k.block(Vec3::new(p.x + 0.4, p.y - 0.06, 0.06), Vec3::new(p.x + 0.5, p.y + 0.06, p.z));
        k.beam(Vec3::new(p.x - 0.45, p.y, p.z - 0.6), Vec3::new(p.x + 0.45, p.y, p.z), 0.05, 0.05);
    }
}

/// Truck unloading bay: apron, receiving pit, canopy on columns, lamps.
fn bay(s: &mut Site, hc: Vec2, hh: Vec2, hy: f32) {
    let front = hc.y - hh.y;
    let (x0, x1) = (hc.x - hh.x * 0.5 - 0.6, hc.x + hh.x * 0.5 + 0.6);
    let y_end = (front - 5.2).max(-hy + 0.4);
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    k.mat(ids::CONCRETE).block(Vec3::new(x0, y_end, 0.06), Vec3::new(x1, front - 0.7, 0.14));
    k.mat(sid::LANE).block(Vec3::new(hc.x - 0.05, y_end + 0.2, 0.14), Vec3::new(hc.x + 0.05, front - 1.0, 0.16));
    k.mat(ids::PAINT_DARK).block(Vec3::new(hc.x - 1.4, front - 2.4, 0.1), Vec3::new(hc.x + 1.4, front - 1.4, 0.18));
    for i in 0..6 {
        let x = hc.x - 1.3 + i as f32 * 0.5;
        k.mat(sid::IRON).block(Vec3::new(x, front - 2.35, 0.18), Vec3::new(x + 0.06, front - 1.45, 0.22));
    }
    for sx in [x0 + 0.1, x1 - 0.1] {
        k.mat(ids::PAINT_DARK).block(Vec3::new(sx - 0.14, y_end + 0.3 - 0.14, 0.14), Vec3::new(sx + 0.14, y_end + 0.3 + 0.14, 4.6));
        k.mat(ids::HAZARD).block(Vec3::new(sx - 0.15, y_end + 0.3 - 0.15, 0.4), Vec3::new(sx + 0.15, y_end + 0.3 + 0.15, 1.2));
        k.mat(glow).block(Vec3::new(sx - 0.2, y_end + 0.6, 4.3), Vec3::new(sx + 0.2, y_end + 1.0, 4.4));
    }
    k.mat(sid::SLATE).block(Vec3::new(x0 - 0.2, y_end, 4.6), Vec3::new(x1 + 0.2, front - 0.1, 4.85));
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(Vec3::new(x0 - 0.22, y_end - 0.1, 4.0), Vec3::new(x1 + 0.22, y_end + 0.05, 4.6));
}

/// The loading crane, built round its vertical slew axis at `at`.
fn crane(s: &mut Site, at: Vec2) {
    let k = s.k(Stage::Roof);
    k.mat(ids::CONCRETE).block((at - Vec2::splat(0.7)).extend(0.06), (at + Vec2::splat(0.7)).extend(0.4));
    k.mat(ids::PAINT_DARK).frustum(at.extend(0.4), 0.45, 0.32, CRANE_H, 10, true);
    let top = 0.4 + CRANE_H;
    k.at(Mat4::from_translation(at.extend(top)) * Mat4::from_rotation_z(CRANE_YAW), |k| {
        k.mat(ids::SCAFFOLD).frustum(Vec3::ZERO, 0.55, 0.55, 0.12, 12, true);
        k.mat(ids::PAINT).block(Vec3::new(-0.5, -0.45, 0.12), Vec3::new(0.5, 0.45, 1.3));
        k.mat(sid::GLASS).block(Vec3::new(0.5, -0.3, 0.55), Vec3::new(0.56, 0.3, 1.15));
        k.mat(ids::PAINT_DARK).block(Vec3::new(-1.6, -0.35, 0.2), Vec3::new(-0.5, 0.35, 1.0));
        k.mat(ids::HAZARD).block(Vec3::new(-1.6, -0.36, 0.2), Vec3::new(-1.4, 0.36, 1.0));
        k.mat(ids::PAINT).beam(Vec3::new(0.0, 0.0, 0.9), Vec3::new(5.0, 0.0, 1.6), 0.4, 0.3);
        k.mat(ids::PAINT_DARK).beam(Vec3::new(0.0, 0.0, 2.4), Vec3::new(5.0, 0.0, 1.7), 0.06, 0.06);
        k.beam(Vec3::new(0.0, 0.0, 0.9), Vec3::new(0.0, 0.0, 2.4), 0.12, 0.12);
        k.mat(ids::HAZARD).block(Vec3::new(4.6, -0.22, 1.35), Vec3::new(5.1, 0.22, 1.9));
        k.mat(sid::IRON).tube(Vec3::new(4.85, 0.0, 1.35), Vec3::new(4.85, 0.0, -1.2), 0.025, 5);
        k.mat(ids::PAINT_DARK).block(Vec3::new(4.7, -0.15, -1.6), Vec3::new(5.0, 0.15, -1.2));
    });
    s.k(Stage::Team).at(Mat4::from_translation(at.extend(top)) * Mat4::from_rotation_z(CRANE_YAW), |k| {
        k.mat(ids::TEAM).block(Vec3::new(-0.52, -0.47, 0.8), Vec3::new(0.52, 0.47, 0.98));
    });
}
