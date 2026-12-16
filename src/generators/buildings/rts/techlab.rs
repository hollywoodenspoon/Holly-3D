//! Tech Lab (RTS Base): a modern two-storey research block wrapped in
//! glazed curtain wall, a glazed entrance atrium with a canopy, a rear
//! plant yard with two gas bottles, and a roof of plant units, a small
//! dome, a dish and antennas (the roof kit is roof-stage so the scaffold
//! stays at the block's height).

use super::super::pane_id;
use super::parts::{dish, door, facade, parapet, roof_unit, shell, PLINTH};
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Mat4, Vec2, Vec3};
use rand_chacha::ChaCha8Rng;

/// Storey height and block height.
const FH: f32 = 3.5;
const TOP: f32 = FH * 2.0;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, hy, 0.06));
    let half = Vec2::new(hx - 0.7, (hy * 2.0 - 5.0) * 0.5);
    let c = Vec2::new(0.0, hy - 0.6 - half.y);
    let mut r = kit::rng(s.p.seed, 0x7EC4);
    shell(s, c, half, 0.0, TOP, true);
    facade(s, c, half, 9, false, &[(1.3, 1.1), (4.8, 1.1)], &mut r);
    curtain(s, c, half, &mut r);
    atrium(s, c, half, &mut r);
    roof(s, c, half);
    plant_yard(s, c, half);
    bands(s, c, half);
}

/// Glazed curtain wall on the front and both side faces: two storeys of
/// panes in dark mullions with slab edges between the floors.
fn curtain(s: &mut Site, c: Vec2, half: Vec2, r: &mut ChaCha8Rng) {
    let em = s.p.emissive;
    let (z0, z1) = (PLINTH + 0.5, TOP - 0.7);
    s.k(Stage::Roof).at(Mat4::from_translation(c.extend(0.0)), |k| {
        kit::sides(k, half.x - 0.05, half.y - 0.05, |k, side, w| {
            if side == 2 {
                return;
            }
            let n = ((w / 1.4).round() as usize).max(3);
            let inset = if side == 0 { 0.5 } else { 0.8 };
            let span = w - inset * 2.0;
            for i in 0..n {
                let (l, rr) = (-span * 0.5 + span * i as f32 / n as f32, -span * 0.5 + span * (i + 1) as f32 / n as f32);
                for (a, b) in [(z0, FH - 0.12), (FH + 0.12, z1)] {
                    k.mat(pane_id(r, em, 0.55)).quad(Vec3::new(l, 0.0, a), Vec3::new(rr, 0.0, a), Vec3::new(rr, 0.0, b), Vec3::new(l, 0.0, b));
                }
                k.mat(ids::PAINT_DARK).block(Vec3::new(l - 0.04, -0.08, z0), Vec3::new(l + 0.04, 0.0, z1));
            }
            k.mat(ids::PAINT_DARK);
            k.block(Vec3::new(span * 0.5 - 0.04, -0.08, z0), Vec3::new(span * 0.5 + 0.04, 0.0, z1));
            for z in [z0 - 0.12, FH - 0.12, z1] {
                k.block(Vec3::new(-span * 0.5, -0.1, z), Vec3::new(span * 0.5, 0.0, z + 0.12));
            }
        });
    });
}

/// Glazed entrance atrium on the front with a glass roof, a door and canopy.
fn atrium(s: &mut Site, c: Vec2, half: Vec2, r: &mut ChaCha8Rng) {
    let em = s.p.emissive;
    let (ax, ah, y0, y1) = (2.9f32, 5.2f32, c.y - half.y - 2.0, c.y - half.y);
    let (hy, hx) = (y1 - y0, ax);
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx - 0.2, y0 - 0.1, 0.0), Vec3::new(hx + 0.2, y1, PLINTH));
    let f = s.k(Stage::Frame);
    f.mat(ids::PAINT_DARK);
    for sx in [-hx, hx] {
        for y in [y0, y1 - 0.3] {
            f.block(Vec3::new(sx - 0.1, y, PLINTH), Vec3::new(sx + 0.1, y + 0.2, ah));
        }
    }
    f.block(Vec3::new(-hx - 0.15, y0, ah - 0.2), Vec3::new(hx + 0.15, y1, ah));
    let k = s.k(Stage::Roof);
    k.mat(sid::GLASS).block(Vec3::new(-hx + 0.1, y0 + 0.2, ah), Vec3::new(hx - 0.1, y1 - 0.4, ah + 0.08));
    k.at(Mat4::from_translation(Vec3::new(0.0, y0, 0.0)), |k| {
        {
            let n = 6;
            for i in 0..n {
                let (l, rr) = (-hx + 0.1 + (2.0 * hx - 0.2) * i as f32 / n as f32, -hx + 0.1 + (2.0 * hx - 0.2) * (i + 1) as f32 / n as f32);
                if (l + rr).abs() < 1.0 {
                    continue; // the door bay stays open
                }
                k.mat(pane_id(r, em, 0.7)).quad(Vec3::new(l, 0.0, PLINTH + 0.1), Vec3::new(rr, 0.0, PLINTH + 0.1), Vec3::new(rr, 0.0, ah - 0.2), Vec3::new(l, 0.0, ah - 0.2));
                k.mat(ids::PAINT_DARK).block(Vec3::new(l - 0.04, -0.06, PLINTH), Vec3::new(l + 0.04, 0.0, ah - 0.2));
            }
        }
        for sgn in [-1.0f32, 1.0] {
            let n = 3;
            for i in 0..n {
                let (a, b) = (0.2 + (hy - 0.5) * i as f32 / n as f32, 0.2 + (hy - 0.5) * (i + 1) as f32 / n as f32);
                k.mat(pane_id(r, em, 0.7)).quad(Vec3::new(sgn * hx, a, PLINTH + 0.1), Vec3::new(sgn * hx, b, PLINTH + 0.1), Vec3::new(sgn * hx, b, ah - 0.2), Vec3::new(sgn * hx, a, ah - 0.2));
            }
        }
    });
    k.at(Mat4::from_translation(Vec3::new(0.0, y0 + 0.05, PLINTH)), |k| {
        door(k, 0.0, 2.0, 2.7);
    });
    k.mat(ids::PAINT_DARK).block(Vec3::new(-hx - 0.4, y0 - 1.1, ah + 0.1), Vec3::new(hx + 0.4, y0, ah + 0.3));
    for sx in [-hx - 0.2, hx + 0.2] {
        k.block(Vec3::new(sx - 0.08, y0 - 1.0, 0.0), Vec3::new(sx + 0.08, y0 - 0.84, ah + 0.1));
    }
    s.k(Stage::Team).mat(ids::TEAM).block(Vec3::new(-hx, y0 - 0.9, ah + 0.3), Vec3::new(hx, y0 - 0.8, ah + 1.1));
}

/// Roof plant, a small dome, a dish and antennas.
fn roof(s: &mut Site, c: Vec2, half: Vec2) {
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    for (i, sx) in [-0.55f32, -0.1, 0.35].into_iter().enumerate() {
        roof_unit(k, c + Vec2::new(sx * half.x, half.y * 0.5), TOP - 0.05, Vec2::new(0.8, 0.6 + 0.1 * i as f32), 0.7);
    }
    let dc = c + Vec2::new(half.x * 0.55, half.y * 0.15);
    k.mat(ids::CONCRETE).frustum(dc.extend(TOP - 0.05), 1.7, 1.7, 0.4, 20, true);
    for (i, (r0, r1, h)) in [(1.5, 1.25, 0.45), (1.25, 0.8, 0.5), (0.8, 0.0, 0.5)].into_iter().enumerate() {
        k.mat(if i == 2 { ids::PAINT } else { ids::PAINT_DARK });
        k.frustum(dc.extend(TOP + 0.35 + [0.0, 0.45, 0.95][i]), r0, r1, h, 20, i < 2);
    }
    dish(k, (c + Vec2::new(-half.x * 0.55, -half.y * 0.3)).extend(TOP - 0.05), 1.0);
    for (sx, h) in [(0.8f32, 3.2f32), (-0.15, 2.2)] {
        let at = c + Vec2::new(sx * half.x, -half.y + 0.7);
        k.mat(ids::SCAFFOLD).frustum(at.extend(TOP - 0.05), 0.05, 0.025, h, 6, true);
        k.mat(glow).block((at - Vec2::splat(0.08)).extend(TOP - 0.05 + h), (at + Vec2::splat(0.08)).extend(TOP + h + 0.1));
    }
    parapet(k, c, half + Vec2::splat(0.12), TOP + 0.35, 0.15, 0.1, ids::PAINT_DARK);
}

/// Rear plant yard: two gas bottles on a pad with a hazard rail.
fn plant_yard(s: &mut Site, c: Vec2, half: Vec2) {
    let y = c.y + half.y + 0.65;
    let k = s.k(Stage::Roof);
    k.mat(ids::HAZARD).block(Vec3::new(-half.x * 0.6, y - 0.5, 0.06), Vec3::new(half.x * 0.6, y - 0.4, 0.08));
    for sx in [-0.3f32, 0.25] {
        let at = Vec2::new(sx * half.x, y);
        k.mat(ids::PAINT).frustum(at.extend(0.1), 0.4, 0.4, 2.0, 12, false);
        k.mat(ids::PAINT_DARK).frustum(at.extend(2.1), 0.4, 0.12, 0.3, 12, true);
        k.mat(ids::PAINT_DARK).frustum(at.extend(0.1), 0.43, 0.43, 0.12, 12, true);
    }
}

/// Team bands round the block between the floors.
fn bands(s: &mut Site, c: Vec2, half: Vec2) {
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM);
    t.block(Vec3::new(c.x - half.x - 0.12, c.y - half.y - 0.2, TOP - 0.55), Vec3::new(c.x + half.x + 0.12, c.y - half.y - 0.08, TOP - 0.25));
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * (half.x + 0.1);
        t.block(Vec3::new(x - 0.1, c.y - half.y + 0.5, TOP - 0.55), Vec3::new(x + 0.1, c.y + half.y - 0.5, TOP - 0.25));
    }
}
