//! Naval Yard (RTS Base, R4): the back of the footprint is quay, the front
//! is water facing the camera (the pad and tile cut a basin there,
//! `pad.rs`). It is modelled with the water at +y, then turned half round. On the quay: a
//! boat shed, bollards, fenders, a slipway running down into the water and
//! a slewing dock crane on rails (its own part, built round its vertical
//! axis). A patrol boat lies at the berth once the yard is complete.

use super::parts::{door, facade, roof_unit, shell, PLINTH};
use super::moving::Motion;
use super::site::{Site, Stage};
use super::{ids, PAD_H, QUAY_FRAC, WATER_Z};
use crate::generators::kit::{self, ids as sid, Kit};
use bevy::math::{Mat4, Vec2, Vec3};

const SHED_H: f32 = 6.0;
/// Water surface in body space (the body stands on the pad).
const WATER: f32 = WATER_Z - PAD_H;
const CRANE_H: f32 = 9.0;

pub fn build(s: &mut Site) {
    let turn = Mat4::from_rotation_z(std::f32::consts::PI);
    for st in Stage::RISING.into_iter().chain([Stage::Team]) {
        s.k(st).xf = turn;
    }
    let (hx, hy) = (s.hx, s.hy);
    let quay = hy * QUAY_FRAC;
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, quay, 0.06));
    quay_edge(s, hx, quay);
    let c = Vec2::new(-hx * 0.5, -hy * 0.5);
    let half = Vec2::new(hx * 0.38, hy * 0.38);
    shell(s, c, half, 0.0, SHED_H, true);
    s.scaffold_box = Some((-c, half));
    let mut r = kit::rng(s.p.seed, 0x7A1);
    facade(s, c, half, 9, false, &[(2.6, 1.3)], &mut r);
    shed_fittings(s, c, half);
    slipway(s, Vec2::new(hx * 0.55, quay), hy);
    crane(s, Vec2::new(hx * 0.1, quay - 2.2));
    boat(s, Vec2::new(-hx * 0.45, quay + (hy - quay) * 0.5));
    for st in Stage::RISING.into_iter().chain([Stage::Team]) {
        s.k(st).xf = Mat4::IDENTITY;
    }
}

/// Hazard strip, bollards and fenders along the quay edge, and the crane rails.
fn quay_edge(s: &mut Site, hx: f32, quay: f32) {
    let k = s.k(Stage::Foundation);
    k.mat(ids::HAZARD).block(Vec3::new(-hx, quay - 0.35, 0.06), Vec3::new(hx, quay - 0.1, 0.08));
    for y in [quay - 1.2, quay - 3.2] {
        k.mat(sid::IRON).block(Vec3::new(-1.0, y - 0.06, 0.06), Vec3::new(hx * 0.35, y + 0.06, 0.16));
    }
    let k = s.k(Stage::Walls);
    let n = ((2.0 * hx) / 3.0) as usize;
    for i in 0..n {
        let x = -hx + 1.5 + i as f32 * 3.0;
        if x > hx * 0.3 {
            break;
        }
        k.mat(ids::PAINT_DARK).frustum(Vec3::new(x, quay - 0.6, 0.06), 0.16, 0.2, 0.45, 8, true);
        k.mat(ids::PAINT_DARK).block(Vec3::new(x - 0.35, quay, WATER + 0.15), Vec3::new(x + 0.35, quay + 0.25, -0.1));
    }
}

/// Front roller doors facing the quay side, roof units, a vent and team bands.
fn shed_fittings(s: &mut Site, c: Vec2, half: Vec2) {
    let y1 = c.y + half.y - 0.05;
    let k = s.k(Stage::Roof);
    k.at(Mat4::from_translation(Vec3::new(c.x, y1 + 0.03, PLINTH)) * Mat4::from_rotation_z(std::f32::consts::PI), |k| {
        door(k, -half.x * 0.35, 4.2, 4.4);
        door(k, half.x * 0.5, 1.6, 2.4);
    });
    let y0 = c.y - half.y + 0.05;
    k.at(Mat4::from_translation(Vec3::new(c.x, y0 - 0.03, PLINTH)), |k| {
        door(k, 0.0, 1.6, 2.4);
    });
    for sx in [-0.45f32, 0.4] {
        roof_unit(k, c + Vec2::new(sx * half.x, 0.0), SHED_H - 0.05, Vec2::new(0.7, 0.55), 0.55);
    }
    k.mat(ids::SCAFFOLD).frustum((c + Vec2::new(half.x * 0.6, -half.y * 0.5)).extend(SHED_H), 0.25, 0.2, 1.4, 8, true);
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM);
    for (y, d) in [(y0, -1.0f32), (y1, 1.0)] {
        let (a, b) = (y + d * 0.05, y + d * 0.17);
        t.block(Vec3::new(c.x - half.x - 0.12, a.min(b), SHED_H - 1.1), Vec3::new(c.x + half.x + 0.12, a.max(b), SHED_H - 0.7));
    }
}

/// A concrete ramp from the quay down into the water, with cradle rails and
/// a winch house at its head.
fn slipway(s: &mut Site, head: Vec2, hy: f32) {
    let (w, len) = (4.2f32, hy - head.y - 0.2);
    let k = s.k(Stage::Foundation);
    let (top, toe) = (0.06, WATER - 0.4);
    let p = |x: f32, y: f32, z: f32| Vec3::new(head.x + x, y, z);
    k.mat(ids::CONCRETE);
    k.quad(p(-w * 0.5, head.y, top), p(w * 0.5, head.y, top), p(w * 0.5, head.y + len, toe), p(-w * 0.5, head.y + len, toe));
    for sx in [-0.5f32, 0.5] {
        let x = sx * w;
        k.quad(p(x, head.y, top), p(x, head.y + len, toe), p(x, head.y + len, WATER - 0.6), p(x, head.y, WATER - 0.6));
    }
    k.mat(sid::IRON);
    for sx in [-0.28f32, 0.28] {
        k.beam(p(sx * w, head.y - 2.0, top + 0.05), p(sx * w, head.y + len, toe + 0.05), 0.12, 0.1);
    }
    let k = s.k(Stage::Walls);
    let hut = Vec2::new(head.x, head.y - 3.4);
    k.mat(ids::PAINT).block((hut - Vec2::new(1.1, 0.8)).extend(0.06), (hut + Vec2::new(1.1, 0.8)).extend(2.2));
    k.mat(ids::PAINT_DARK).block((hut - Vec2::new(1.25, 0.95)).extend(2.2), (hut + Vec2::new(1.25, 0.95)).extend(2.4));
    k.mat(ids::PAINT_DARK).frustum(Vec3::new(hut.x, hut.y + 0.8, 0.8), 0.35, 0.35, 0.5, 10, true);
}

/// Rail-mounted slewing crane: portal legs on the rails, then (as the
/// turning part, round the vertical axis at `at`) a cab, counterweight and
/// a jib reaching out over the water.
fn crane(s: &mut Site, at: Vec2) {
    let k = s.k(Stage::Roof);
    k.mat(ids::PAINT);
    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let foot = at + Vec2::new(sx * 1.6, sy * 1.0);
        k.mat(ids::PAINT_DARK).block((foot - Vec2::new(0.35, 0.2)).extend(0.06), (foot + Vec2::new(0.35, 0.2)).extend(0.5));
        k.mat(ids::PAINT).beam(foot.extend(0.5), (at + Vec2::new(sx * 0.8, sy * 0.6)).extend(4.5), 0.25, 0.25);
    }
    k.mat(ids::PAINT_DARK).block((at - Vec2::splat(1.0)).extend(4.5), (at + Vec2::splat(1.0)).extend(5.0));
    k.mat(ids::PAINT_DARK).frustum(at.extend(5.0), 0.8, 0.8, 0.3, 12, true);
    let em = s.p.emissive;
    s.part("crane_top", Motion::Turn, at.extend(5.3), Vec3::Z, None, |k| {
        k.at(Mat4::from_translation(at.extend(5.3)), |k| slewing(k, em));
    });
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(Vec3::new(at.x - 1.02, at.y - 1.02, 4.6), Vec3::new(at.x + 1.02, at.y + 1.02, 4.85));
}

/// The crane's turning part, in its own frame (origin on the slewing axis).
fn slewing(k: &mut Kit, em: bool) {
    k.mat(ids::PAINT).block(Vec3::new(-1.0, -1.4, 0.0), Vec3::new(1.0, 0.6, 2.0));
    k.mat(if em { sid::LIT } else { sid::GLASS }).block(Vec3::new(-0.8, 0.6, 0.8), Vec3::new(0.8, 0.65, 1.7));
    k.mat(ids::CONCRETE).block(Vec3::new(-0.9, -2.4, 0.2), Vec3::new(0.9, -1.4, 1.4));
    k.mat(ids::HAZARD);
    k.beam(Vec3::new(0.0, 0.4, 1.6), Vec3::new(0.0, 7.5, CRANE_H - 3.2), 0.35, 0.45);
    k.beam(Vec3::new(0.0, -0.8, 2.0), Vec3::new(0.0, 0.2, CRANE_H - 4.2), 0.2, 0.2);
    k.mat(ids::SCAFFOLD).beam(Vec3::new(0.0, 0.2, CRANE_H - 4.2), Vec3::new(0.0, 7.4, CRANE_H - 3.3), 0.05, 0.05);
    k.beam(Vec3::new(0.0, 7.4, CRANE_H - 3.4), Vec3::new(0.0, 7.4, 1.4), 0.04, 0.04);
    k.mat(ids::PAINT_DARK).block(Vec3::new(-0.25, 7.15, 1.0), Vec3::new(0.25, 7.65, 1.4));
}

/// A patrol boat moored alongside the quay: hull sitting in the water, deck,
/// wheelhouse, mast and a deck gun mount.
fn boat(s: &mut Site, at: Vec2) {
    let em = s.p.emissive;
    let mut r = kit::rng(s.p.seed, 0xB0A7);
    let k = s.k(Stage::Roof);
    let place = Mat4::from_translation(at.extend(WATER));
    k.at(place, |k| {
        let hull = [Vec2::new(-4.5, -1.2), Vec2::new(2.6, -1.2), Vec2::new(4.6, 0.0), Vec2::new(2.6, 1.2), Vec2::new(-4.5, 1.2)];
        k.mat(ids::PAINT_DARK).prism(&hull, -0.5, 0.5, false, true);
        k.mat(ids::PAINT).prism(&hull, 0.0, 1.0, true, false);
        k.mat(ids::PAINT).block(Vec3::new(-2.6, -0.8, 1.0), Vec3::new(0.2, 0.8, 2.6));
        for i in 0..3 {
            let x = -2.1 + i as f32 * 0.8;
            k.mat(super::super::pane_id(&mut r, em, 0.4)).block(Vec3::new(x, -0.82, 1.9), Vec3::new(x + 0.6, 0.82, 2.4));
        }
        k.mat(ids::PAINT_DARK).block(Vec3::new(-2.7, -0.9, 2.6), Vec3::new(0.3, 0.9, 2.75));
        k.mat(ids::SCAFFOLD).frustum(Vec3::new(-1.4, 0.0, 2.75), 0.07, 0.04, 2.4, 6, true);
        k.mat(ids::PAINT_DARK).frustum(Vec3::new(2.0, 0.0, 1.0), 0.45, 0.4, 0.3, 10, true);
        k.mat(ids::PAINT_DARK).beam(Vec3::new(2.0, 0.0, 1.45), Vec3::new(3.6, 0.0, 1.6), 0.1, 0.1);
    });
    s.k(Stage::Team).at(place, |t| {
        t.mat(ids::TEAM).block(Vec3::new(-4.3, -1.22, 0.55), Vec3::new(2.4, -1.18, 0.8));
        t.block(Vec3::new(-4.3, 1.18, 0.55), Vec3::new(2.4, 1.22, 0.8));
    });
}
