//! Base Power Plant: a turbine hall with a roof monitor, a tall exhaust
//! stack fed by pipes, a transformer yard with a portal gantry, all inside
//! a fenced compound. The stack top is where smoke goes.

use super::parts::{door, facade, fence, roof_unit, shell, PLINTH};
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid, Kit};
use bevy::math::{Mat4, Vec2, Vec3};

const HALL_H: f32 = 6.5;
const STACK_H: f32 = 20.0;
const STACK_R0: f32 = 1.0;
const STACK_R1: f32 = 0.6;

/// Stack radius at height `z` above the plinth.
fn stack_r(z: f32) -> f32 {
    STACK_R0 + (STACK_R1 - STACK_R0) * (z - PLINTH) / STACK_H
}

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, hy, 0.06));
    let hall_c = Vec2::new(-hx * 0.22, -hy * 0.05);
    let hall_h = Vec2::new(hx * 0.6, hy * 0.54);
    shell(s, hall_c, hall_h, 0.0, HALL_H, true);
    let mut r = kit::rng(s.p.seed, 0x90E4);
    facade(s, hall_c, hall_h, 9, true, &[(1.5, 1.2), (3.7, 1.2)], &mut r);
    hall_fittings(s, hall_c, hall_h);
    let stack = Vec2::new(hx * 0.55, hy * 0.55);
    stack_and_pipes(s, stack, hall_c, hall_h);
    let yard_x = hx * 0.66;
    yard(s, yard_x, hy);
    compound(s, hx, hy);
    forecourt(s, hx, hall_c.y - hall_h.y);
}

/// Front roller door, team bands, roof monitor, vents.
fn hall_fittings(s: &mut Site, c: Vec2, half: Vec2) {
    let y0 = c.y - half.y + 0.05;
    let k = s.k(Stage::Roof);
    k.at(Mat4::from_translation(Vec3::new(c.x, y0 - 0.03, PLINTH)), |k| {
        door(k, 0.0, 3.4, 3.4);
    });
    // Roof monitor: a raised glazed strip along the hall.
    let mh = Vec2::new(half.x * 0.7, 1.1);
    k.mat(ids::PAINT).block((c - mh).extend(HALL_H - 0.05), (c + mh).extend(HALL_H + 1.1));
    k.mat(sid::SLATE).block((c - mh - Vec2::splat(0.15)).extend(HALL_H + 1.1), (c + mh + Vec2::splat(0.15)).extend(HALL_H + 1.3));
    let mut r = kit::rng(s.p.seed, 0x90E5);
    let em = s.p.emissive;
    let k = s.k(Stage::Roof);
    k.at(Mat4::from_translation(c.extend(HALL_H + 0.05)), |k| {
        kit::sides(k, mh.x + 0.02, mh.y + 0.02, |k, side, w| {
            if side % 2 == 0 {
                for i in 0..4 {
                    let x = -w * 0.5 + w * (i as f32 + 0.5) / 4.0;
                    super::parts::window(k, x, 0.15, 1.2, 0.7, super::super::pane_id(&mut r, em, 0.5));
                }
            }
        });
    });
    for sx in [-0.55f32, 0.3] {
        roof_unit(k, c + Vec2::new(sx * half.x, -half.y * 0.6), HALL_H - 0.05, Vec2::new(0.6, 0.5), 0.55);
    }
    for sx in [-0.4f32, 0.5] {
        let at = c + Vec2::new(sx * half.x, half.y * 0.6);
        k.mat(ids::PAINT_DARK).frustum(at.extend(HALL_H - 0.05), 0.35, 0.35, 0.7, 10, true);
        k.mat(ids::SCAFFOLD).frustum(at.extend(HALL_H + 0.65), 0.5, 0.05, 0.3, 10, true);
    }
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM);
    t.block(Vec3::new(c.x - half.x - 0.12, y0 - 0.17, HALL_H - 1.1), Vec3::new(c.x + half.x + 0.12, y0 - 0.05, HALL_H - 0.7));
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * (half.x + 0.04);
        t.block(Vec3::new(x - 0.08, c.y - half.y, HALL_H - 1.1), Vec3::new(x + 0.08, c.y + half.y, HALL_H - 0.7));
    }
}

/// Exhaust stack with collars and ladder, plus the pipe runs from the hall.
fn stack_and_pipes(s: &mut Site, at: Vec2, hall_c: Vec2, hall_h: Vec2) {
    s.k(Stage::Foundation).mat(sid::ASPHALT).block((at - Vec2::splat(1.5)).extend(0.0), (at + Vec2::splat(1.5)).extend(PLINTH));
    s.k(Stage::Walls).mat(ids::CONCRETE).frustum(at.extend(PLINTH), STACK_R0, STACK_R1, STACK_H, 14, true);
    let k = s.k(Stage::Roof);
    for (za, zb) in [(11.0, 12.5), (15.0, 16.5), (18.0, 20.0)] {
        k.mat(ids::HAZARD).frustum(at.extend(za), stack_r(za) + 0.03, stack_r(zb) + 0.03, zb - za, 14, false);
    }
    let top = PLINTH + STACK_H;
    k.mat(ids::PAINT_DARK).frustum(at.extend(top), STACK_R1 + 0.05, STACK_R1 + 0.2, 0.3, 14, true);
    // Ladder on the front face.
    let ly = at.y - STACK_R0 - 0.15;
    k.mat(ids::SCAFFOLD);
    for sx in [-0.22, 0.22] {
        k.block(Vec3::new(at.x + sx - 0.025, ly - 0.025, 0.3), Vec3::new(at.x + sx + 0.025, ly + 0.025, 18.0));
    }
    let mut z = 0.8;
    while z < 18.0 {
        k.block(Vec3::new(at.x - 0.22, ly - 0.02, z), Vec3::new(at.x + 0.22, ly + 0.02, z + 0.03));
        z += 0.5;
    }
    for zz in [1.5, 5.0, 9.0, 13.0, 17.0] {
        let r = stack_r(zz);
        k.block(Vec3::new(at.x - 0.24, at.y - r, zz), Vec3::new(at.x - 0.2, ly, zz + 0.04));
        k.block(Vec3::new(at.x + 0.2, at.y - r, zz), Vec3::new(at.x + 0.24, ly, zz + 0.04));
    }
    // High pipe over the hall roof, low pipe along the hall's side wall.
    let hx_edge = hall_c.x + hall_h.x;
    pipe(k, &[Vec3::new(hx_edge - 0.8, at.y, HALL_H - 0.05), Vec3::new(hx_edge - 0.8, at.y, 9.0), Vec3::new(at.x - stack_r(9.0) + 0.1, at.y, 9.0)], 0.3);
    let y2 = hall_c.y + hall_h.y * 0.6;
    pipe(k, &[Vec3::new(hx_edge - 0.05, y2, 3.0), Vec3::new(hx_edge + 0.4, y2, 3.0), Vec3::new(hx_edge + 0.4, at.y - 0.5, 3.0), Vec3::new(at.x - STACK_R0 + 0.2, at.y - 0.5, 3.0)], 0.22);
    for (x, y) in [(hx_edge + 0.4, y2 + 1.0), (hx_edge + 0.4, at.y - 1.5)] {
        k.mat(ids::PAINT_DARK).block(Vec3::new(x - 0.12, y - 0.12, 0.0), Vec3::new(x + 0.12, y + 0.12, 2.75));
    }
}

/// A pipe through `pts` with a dark collar block at every corner.
fn pipe(k: &mut Kit, pts: &[Vec3], r: f32) {
    for w in pts.windows(2) {
        k.mat(ids::PAINT).tube(w[0], w[1], r, 8);
    }
    k.mat(ids::PAINT_DARK);
    for p in &pts[1..pts.len() - 1] {
        k.block(*p - Vec3::splat(r * 1.15), *p + Vec3::splat(r * 1.15));
    }
}

/// An insulator column: alternating sheds from `base` up.
fn insulator(k: &mut Kit, base: Vec3, len: f32) {
    let n = ((len / 0.1) as usize).max(2);
    for i in 0..n {
        let (r, id) = if i % 2 == 0 { (0.11, ids::CONCRETE) } else { (0.07, sid::SLATE) };
        k.mat(id).frustum(base + Vec3::Z * (len * i as f32 / n as f32), r, r, len / n as f32, 8, true);
    }
}

/// Transformer yard: two finned transformers and a portal gantry.
fn yard(s: &mut Site, x: f32, hy: f32) {
    let k = s.k(Stage::Roof);
    k.mat(ids::CONCRETE).block(Vec3::new(x - 1.6, -hy + 2.2, 0.06), Vec3::new(x + 1.6, 1.8, 0.14));
    for (i, y) in [-hy * 0.45, -hy * 0.1].into_iter().enumerate() {
        let (hxl, hyl) = (0.7, 0.95);
        k.mat(ids::CONCRETE).block(Vec3::new(x - hxl - 0.2, y - hyl - 0.2, 0.14), Vec3::new(x + hxl + 0.2, y + hyl + 0.2, 0.3));
        k.mat(ids::PAINT_DARK).block(Vec3::new(x - hxl, y - hyl, 0.3), Vec3::new(x + hxl, y + hyl, 2.0));
        for sx in [-1.0f32, 1.0] {
            for j in 0..7 {
                let yy = y - hyl + 0.2 + j as f32 * (hyl * 2.0 - 0.4) / 6.0;
                k.mat(ids::PAINT).block(Vec3::new(x + sx * hxl - 0.01 * sx - if sx > 0.0 { 0.0 } else { 0.22 }, yy - 0.04, 0.5), Vec3::new(x + sx * hxl + if sx > 0.0 { 0.22 } else { 0.01 }, yy + 0.04, 1.8));
            }
        }
        k.mat(ids::PAINT).tube(Vec3::new(x - 0.4, y - 0.7, 2.35), Vec3::new(x - 0.4, y + 0.7, 2.35), 0.22, 8);
        k.mat(ids::PAINT_DARK).block(Vec3::new(x - 0.5, y - 0.55, 2.0), Vec3::new(x - 0.3, y - 0.45, 2.2));
        for j in 0..3 {
            insulator(k, Vec3::new(x + 0.2, y - 0.6 + j as f32 * 0.6, 2.0), 0.9 + 0.1 * i as f32);
            k.mat(sid::IRON).block(Vec3::new(x + 0.14, y - 0.66 + j as f32 * 0.6, 2.9 + 0.1 * i as f32), Vec3::new(x + 0.26, y - 0.54 + j as f32 * 0.6, 2.97 + 0.1 * i as f32));
        }
    }
    // Portal gantry across the yard with hanging insulators.
    let gy = -hy * 0.275;
    k.mat(ids::SCAFFOLD);
    for sx in [-1.5f32, 1.5] {
        k.block(Vec3::new(x + sx - 0.1, gy - 0.1, 0.14), Vec3::new(x + sx + 0.1, gy + 0.1, 5.2));
    }
    k.beam(Vec3::new(x - 1.6, gy, 5.1), Vec3::new(x + 1.6, gy, 5.1), 0.14, 0.18);
    for j in 0..3 {
        insulator(k, Vec3::new(x - 1.0 + j as f32, gy, 4.2), 0.9);
        k.mat(sid::IRON).beam(Vec3::new(x - 1.0 + j as f32, gy, 4.2), Vec3::new(x + 0.3, gy - 0.5 + j as f32 * 0.5, 3.0), 0.03, 0.03);
    }
}

/// Perimeter fence with a front gate gap, and gate posts.
fn compound(s: &mut Site, hx: f32, hy: f32) {
    let (fx, fy) = (hx - 0.4, hy - 0.4);
    let k = s.k(Stage::Roof);
    let c = [Vec2::new(-fx, -fy), Vec2::new(fx, -fy), Vec2::new(fx, fy), Vec2::new(-fx, fy)];
    for i in 1..4 {
        fence(k, c[i], c[(i + 1) % 4], 1.8);
    }
    fence(k, c[0], Vec2::new(-1.6, -fy), 1.8);
    fence(k, Vec2::new(1.6, -fy), c[1], 1.8);
    for sx in [-1.6f32, 1.6] {
        k.mat(ids::PAINT_DARK).block(Vec3::new(sx - 0.12, -fy - 0.12, 0.0), Vec3::new(sx + 0.12, -fy + 0.12, 2.2));
        k.mat(ids::HAZARD).block(Vec3::new(sx - 0.13, -fy - 0.13, 1.0), Vec3::new(sx + 0.13, -fy + 0.13, 1.3));
    }
    k.mat(ids::PAINT).block(Vec3::new(-1.6, -fy - 0.05, 0.1), Vec3::new(0.2, -fy + 0.05, 1.6));
}

/// Hazard-striped forecourt strip in front of the hall.
fn forecourt(s: &mut Site, hx: f32, hall_front: f32) {
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    k.mat(sid::LANE).block(Vec3::new(-hx + 1.5, hall_front - 1.2, 0.06), Vec3::new(hx - 1.5, hall_front - 1.1, 0.075));
    for i in 0..8 {
        let x = -hx + 1.5 + i as f32 * (hx * 2.0 - 3.0) / 8.0;
        k.mat(ids::HAZARD).block(Vec3::new(x, hall_front - 0.9, 0.06), Vec3::new(x + 0.5, hall_front - 0.6, 0.075));
    }
    for sx in [-1.0f32, 1.0] {
        let x = sx * (hx - 1.2);
        k.mat(ids::PAINT_DARK).frustum(Vec3::new(x, hall_front - 0.8, 0.0), 0.06, 0.04, 3.4, 6, true);
        k.mat(glow).block(Vec3::new(x - 0.2, hall_front - 0.95, 3.4), Vec3::new(x + 0.2, hall_front - 0.65, 3.5));
    }
}
