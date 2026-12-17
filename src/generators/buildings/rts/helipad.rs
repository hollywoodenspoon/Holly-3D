//! Helipad (RTS Base): a raised concrete helicopter pad with painted
//! markings and perimeter lights, a small operations hut, a windsock and
//! a fuel bowser.

use super::parts::{door, facade, roof_unit, shell, PLINTH};
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Mat4, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

const HUT_H: f32 = 3.0;
const PAD_R: f32 = 5.0;
const PAD_TOP: f32 = 0.06 + 0.35;
const RING_R: f32 = 4.3;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, hy, 0.06));
    let pad_c = Vec2::new(hx * 0.1, -hy * 0.12);
    s.k(Stage::Foundation).mat(ids::CONCRETE).frustum(pad_c.extend(0.06), PAD_R, PAD_R, 0.35, 24, true);
    pad_markings(s, pad_c);
    perimeter_lights(s, pad_c);
    let hut_c = Vec2::new(-hx + 2.5, hy - 2.0);
    let hut_half = Vec2::new(2.0, 1.5);
    shell(s, hut_c, hut_half, 0.0, HUT_H, true);
    let mut r = kit::rng(s.p.seed, 0x101);
    facade(s, hut_c, hut_half, 9, true, &[(1.3, 1.1)], &mut r);
    hut_fittings(s, hut_c, hut_half);
    windsock(s, Vec2::new(hx - 1.2, -hy + 1.2));
    // Back-left corner, clear of the pad.
    fuel_bowser(s, Vec2::new(-hx + 1.6, -hy + 1.6));
    team_trim(s, hut_c, hut_half, pad_c);
}

/// Painted ring, H and touchdown box on the raised pad.
fn pad_markings(s: &mut Site, c: Vec2) {
    let k = s.k(Stage::Foundation);
    let z = PAD_TOP;
    let thickness = 0.02;
    let n = 20;
    let seg_angle = TAU / n as f32;
    let seg_len = 2.0 * RING_R * (seg_angle * 0.5).sin();
    let width = 0.08;
    for i in 0..n {
        let angle = i as f32 * seg_angle;
        let p = c + Vec2::new(angle.cos(), angle.sin()) * RING_R;
        let m = Mat4::from_translation(p.extend(z)) * Mat4::from_rotation_z(angle);
        k.at(m, |k| {
            k.mat(sid::LANE).block(Vec3::new(-width * 0.5, -seg_len * 0.5, 0.0), Vec3::new(width * 0.5, seg_len * 0.5, thickness));
        });
    }
    k.mat(sid::LANE);
    let hw = 0.12;
    let hh = 1.0;
    let hl = 0.55;
    for sx in [-hl, hl] {
        k.block(Vec3::new(c.x + sx - hw, c.y - hh, z), Vec3::new(c.x + sx + hw, c.y + hh, z + thickness));
    }
    k.block(Vec3::new(c.x - hl, c.y - hw, z), Vec3::new(c.x + hl, c.y + hw, z + thickness));
    let box_half = 1.4;
    let line_w = 0.06;
    k.mat(ids::HAZARD);
    k.block(Vec3::new(c.x - box_half, c.y - box_half, z), Vec3::new(c.x + box_half, c.y - box_half + line_w, z + thickness));
    k.block(Vec3::new(c.x - box_half, c.y + box_half - line_w, z), Vec3::new(c.x + box_half, c.y + box_half, z + thickness));
    k.block(Vec3::new(c.x - box_half, c.y - box_half + line_w, z), Vec3::new(c.x - box_half + line_w, c.y + box_half - line_w, z + thickness));
    k.block(Vec3::new(c.x + box_half - line_w, c.y - box_half + line_w, z), Vec3::new(c.x + box_half, c.y + box_half - line_w, z + thickness));
}

/// Small landing-light posts round the pad edge.
fn perimeter_lights(s: &mut Site, c: Vec2) {
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    let n = 10;
    for i in 0..n {
        let angle = i as f32 * TAU / n as f32;
        let p = c + Vec2::new(angle.cos(), angle.sin()) * (PAD_R - 0.12);
        k.mat(ids::PAINT_DARK).frustum(p.extend(PAD_TOP), 0.06, 0.045, 0.35, 6, true);
        k.mat(glow).block((p - Vec2::splat(0.07)).extend(PAD_TOP + 0.35), (p + Vec2::splat(0.07)).extend(PAD_TOP + 0.48));
    }
}

/// Door, roof units and a short whip antenna for the operations hut.
fn hut_fittings(s: &mut Site, c: Vec2, half: Vec2) {
    let y0 = c.y - half.y + 0.05;
    let k = s.k(Stage::Roof);
    k.at(Mat4::from_translation(Vec3::new(c.x, y0 - 0.03, PLINTH)), |k| {
        door(k, 0.0, 1.4, 2.2);
    });
    roof_unit(k, c + Vec2::new(-half.x * 0.4, half.y * 0.3), HUT_H - 0.05, Vec2::new(0.6, 0.5), 0.5);
    roof_unit(k, c + Vec2::new(half.x * 0.5, -half.y * 0.4), HUT_H - 0.05, Vec2::new(0.55, 0.45), 0.5);
    let p = c + Vec2::new(half.x * 0.6, -half.y * 0.5);
    k.mat(ids::SCAFFOLD).frustum(p.extend(HUT_H + 0.2), 0.04, 0.015, 1.8, 5, true);
    k.mat(ids::PAINT_DARK).block((p - Vec2::splat(0.12)).extend(HUT_H + 0.1), (p + Vec2::splat(0.12)).extend(HUT_H + 0.35));
}

/// Windsock on a 5 m pole with a tapered hazard sock.
fn windsock(s: &mut Site, at: Vec2) {
    let k = s.k(Stage::Roof);
    k.mat(ids::SCAFFOLD).frustum(at.extend(0.06), 0.08, 0.05, 5.0, 6, true);
    let top = at.extend(5.06);
    k.mat(ids::PAINT_DARK).frustum(top, 0.09, 0.09, 0.2, 6, true);
    k.at(Mat4::from_translation(top) * Mat4::from_rotation_y(-FRAC_PI_2), |k| {
        k.mat(ids::HAZARD).frustum(Vec3::ZERO, 0.14, 0.05, 1.5, 12, true);
    });
}

/// Fuel bowser: a horizontal tank on two saddles with a hazard band.
fn fuel_bowser(s: &mut Site, at: Vec2) {
    let len = 2.4;
    let r = 0.45;
    let z = 0.8;
    let k = s.k(Stage::Walls);
    k.mat(ids::CONCRETE);
    for sx in [-1.0f32, 1.0] {
        let p = at + Vec2::new(sx * len * 0.45, 0.0);
        k.block((p - Vec2::splat(0.2)).extend(0.06), (p + Vec2::splat(0.2)).extend(z - r));
    }
    k.at(Mat4::from_translation(at.extend(z)) * Mat4::from_rotation_y(FRAC_PI_2), |k| {
        k.mat(ids::PAINT).frustum(Vec3::new(0.0, 0.0, -len * 0.5), r, r, len, 16, true);
        k.mat(ids::HAZARD).frustum(Vec3::new(0.0, 0.0, -0.15), r + 0.02, r + 0.02, 0.3, 16, false);
    });
}

/// Team band round the hut and four pad-edge chevrons.
fn team_trim(s: &mut Site, hut_c: Vec2, hut_half: Vec2, pad_c: Vec2) {
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM);
    let y0 = hut_c.y - hut_half.y + 0.05;
    t.block(Vec3::new(hut_c.x - hut_half.x - 0.12, y0 - 0.17, HUT_H - 1.0), Vec3::new(hut_c.x + hut_half.x + 0.12, y0 - 0.05, HUT_H - 0.65));
    for sx in [-1.0f32, 1.0] {
        let x = hut_c.x + sx * (hut_half.x + 0.04);
        t.block(Vec3::new(x - 0.08, hut_c.y - hut_half.y, HUT_H - 1.0), Vec3::new(x + 0.08, hut_c.y + hut_half.y, HUT_H - 0.65));
    }
    for i in 0..4 {
        let angle = (i as f32 + 0.5) * TAU / 4.0;
        let p = pad_c + Vec2::new(angle.cos(), angle.sin()) * (PAD_R - 0.15);
        let m = Mat4::from_translation(p.extend(PAD_TOP)) * Mat4::from_rotation_z(angle);
        t.at(m, |t| {
            t.mat(ids::TEAM).block(Vec3::new(-0.25, -0.35, 0.0), Vec3::new(0.05, 0.35, 0.08));
        });
    }
}
