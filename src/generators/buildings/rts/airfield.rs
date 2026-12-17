//! Airfield (RTS Base): a short asphalt landing strip along the long axis
//! with centreline, threshold bars and edge lights, a concrete taxiway
//! apron, a curved-roof hangar with a big front door (the leaves slid
//! open), a glazed control tower on a three-storey shaft and a windsock.
//! Strip and markings are flat ground parts, so the build-up reads as the
//! hangar and the tower; the cab, antennas and windsock are roof-stage.

use super::super::pane_id;
use super::parts::{door, facade, shell, PLINTH};
use super::moving::Motion;
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Mat4, Vec2, Vec3, Vec4};
use std::f32::consts::{FRAC_PI_2, PI};

const EAVE: f32 = 5.8;
const SAG: f32 = 2.4;
const SEGS: usize = 8;
const DOOR_W: f32 = 9.0;
const DOOR_H: f32 = 4.8;
const TOWER_H: f32 = 8.4;
const CAB_Z: f32 = TOWER_H;
const CAB_H: f32 = 2.2;

/// Arch point `i` of `SEGS` in (y, z) about `cy`, half span `a`, offset `grow`.
fn arch(cy: f32, a: f32, i: usize, grow: f32) -> Vec2 {
    let t = PI * i as f32 / SEGS as f32;
    Vec2::new(cy - (a + grow) * t.cos(), EAVE + (SAG + grow) * t.sin())
}

/// Maps a prism over a (y, z) outline to extrusion along world X from `x`.
fn along_x(x: f32) -> Mat4 {
    Mat4::from_cols(Vec4::new(0.0, 1.0, 0.0, 0.0), Vec4::new(0.0, 0.0, 1.0, 0.0), Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(x, 0.0, 0.0, 1.0))
}

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    let half = Vec2::new(hx * 0.47, hy * 0.42);
    let c = Vec2::new(-hx + 1.0 + half.x, hy - 0.6 - half.y);
    let tc = Vec2::new(hx - 2.6, hy * 0.0 - 1.0);
    let th = Vec2::splat(1.7);
    let strip_top = -hy + 6.4;
    ground(s, strip_top, c.y - half.y, c.x + half.x);
    hangar(s, c, half);
    let mut r = kit::rng(s.p.seed, 0xA1F1);
    facade(s, c, half, 0, false, &[(1.8, 1.0)], &mut r);
    tower(s, tc, th, &mut r);
    windsock(s, Vec2::new(hx * 0.45, strip_top + 1.4));
}

/// Strip, centreline, threshold bars, edge lights, the taxiway apron.
fn ground(s: &mut Site, strip_top: f32, apron_top: f32, apron_x1: f32) {
    let (hx, hy) = (s.hx, s.hy);
    let f = s.k(Stage::Foundation);
    f.mat(sid::ASPHALT).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, strip_top, 0.05));
    f.mat(ids::CONCRETE).block(Vec3::new(-hx + 0.5, strip_top, 0.0), Vec3::new(apron_x1 + 0.5, apron_top, 0.05));
    f.block(Vec3::new(apron_x1 - 4.0, strip_top - 0.05, 0.0), Vec3::new(apron_x1 + 0.5, strip_top + 0.1, 0.05));
    let yc = (-hy + strip_top) * 0.5;
    f.mat(sid::LANE);
    let n = ((hx * 2.0 - 8.0) / 3.0) as usize;
    for i in 0..n {
        let x = -hx + 4.0 + i as f32 * 3.0;
        f.block(Vec3::new(x, yc - 0.1, 0.05), Vec3::new(x + 1.6, yc + 0.1, 0.065));
    }
    for sx in [-1.0f32, 1.0] {
        let x = sx * (hx - 1.6);
        for j in 0..6 {
            let y = yc - 1.9 + j as f32 * 0.76;
            f.block(Vec3::new(x - 0.9, y - 0.12, 0.05), Vec3::new(x + 0.9, y + 0.12, 0.065));
        }
        let x2 = sx * (hx - 3.6);
        f.block(Vec3::new(x2 - 0.1, yc - 2.4, 0.05), Vec3::new(x2 + 0.1, yc + 2.4, 0.065));
    }
    f.mat(ids::HAZARD);
    for sy in [strip_top - 0.15, -hy + 0.15] {
        f.block(Vec3::new(-hx + 0.3, sy - 0.07, 0.05), Vec3::new(hx - 0.3, sy + 0.07, 0.07));
    }
    f.block(Vec3::new(-hx + 1.0, apron_top - 0.12, 0.05), Vec3::new(apron_x1 - 0.5, apron_top + 0.12, 0.07));
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    for i in 0..=((hx * 2.0 - 2.0) / 3.0) as usize {
        let x = -hx + 1.0 + i as f32 * 3.0;
        for y in [-hy + 0.4, strip_top - 0.4] {
            k.mat(ids::PAINT_DARK).block(Vec3::new(x - 0.04, y - 0.04, 0.05), Vec3::new(x + 0.04, y + 0.04, 0.32));
            k.mat(glow).block(Vec3::new(x - 0.09, y - 0.09, 0.32), Vec3::new(x + 0.09, y + 0.09, 0.42));
        }
    }
}

/// Columns, arched ribs, hollow walls with the big door opening, curved roof.
fn hangar(s: &mut Site, c: Vec2, half: Vec2) {
    let (x0, x1, y0, y1) = (c.x - half.x, c.x + half.x, c.y - half.y, c.y + half.y);
    let bays = ((half.x * 2.0 / 3.4).round() as usize).max(2);
    s.k(Stage::Foundation).mat(sid::ASPHALT).block((c - half - Vec2::splat(0.2)).extend(0.0), (c + half + Vec2::splat(0.2)).extend(PLINTH));
    for i in 0..=bays {
        let x = x0 + 2.0 * half.x * i as f32 / bays as f32;
        for sy in [-1.0f32, 1.0] {
            let q = Vec2::new(x, c.y + sy * half.y);
            s.k(Stage::Foundation).mat(sid::REBAR).block((q - Vec2::splat(0.03)).extend(PLINTH), (q + Vec2::splat(0.03)).extend(PLINTH + 0.9));
            s.k(Stage::Frame).mat(ids::PAINT_DARK).block(q.extend(PLINTH) - Vec3::new(0.18, 0.18, 0.0), q.extend(EAVE) + Vec3::new(0.18, 0.18, 0.0));
        }
        let k = s.k(Stage::Frame);
        k.mat(ids::PAINT_DARK);
        for j in 0..SEGS {
            let (a, b) = (arch(c.y, half.y, j, -0.05), arch(c.y, half.y, j + 1, -0.05));
            k.beam(Vec3::new(x, a.x, a.y), Vec3::new(x, b.x, b.y), 0.22, 0.3);
        }
    }
    let t = 0.3;
    let k = s.k(Stage::Walls);
    k.mat(ids::PAINT);
    k.block(Vec3::new(x0, y1 - t, PLINTH), Vec3::new(x1, y1, EAVE - 0.3));
    let (dl, dr) = (c.x - DOOR_W * 0.5, c.x + DOOR_W * 0.5);
    k.block(Vec3::new(x0, y0, PLINTH), Vec3::new(dl, y0 + t, EAVE - 0.3));
    k.block(Vec3::new(dr, y0, PLINTH), Vec3::new(x1, y0 + t, EAVE - 0.3));
    k.block(Vec3::new(dl, y0, PLINTH + DOOR_H), Vec3::new(dr, y0 + t, EAVE - 0.3));
    for (xa, xb) in [(x0, x0 + t), (x1 - t, x1)] {
        k.block(Vec3::new(xa, y0, PLINTH), Vec3::new(xb, y1, EAVE - 0.3));
        let outline: Vec<Vec2> = (0..=SEGS).rev().map(|i| arch(c.y, half.y, i, -0.25)).collect();
        k.at(along_x(xa), |k| k.prism(&outline, 0.0, t, true, true));
    }
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    k.mat(ids::CONCRETE).block(Vec3::new(x0 + t, y0 + t, 0.05), Vec3::new(x1 - t, y1 - t, PLINTH));
    k.mat(sid::SLATE);
    let (rx, len) = (x0 - 0.3, half.x * 2.0 + 0.6);
    for j in 0..SEGS {
        let pts = [arch(c.y, half.y, j, -0.12), arch(c.y, half.y, j + 1, -0.12), arch(c.y, half.y, j + 1, 0.12), arch(c.y, half.y, j, 0.12)];
        k.at(along_x(rx), |k| k.prism(&pts, 0.0, len, true, true));
    }
    let top = arch(c.y, half.y, SEGS / 2, 0.12).y;
    k.mat(ids::PAINT_DARK);
    for i in 0..3 {
        let x = c.x - half.x * 0.6 + i as f32 * half.x * 0.6;
        k.block(Vec3::new(x - 0.5, c.y - 0.4, top - 0.05), Vec3::new(x + 0.5, c.y + 0.4, top + 0.35));
    }
    // Door guide rail and the two leaves slid open to either side.
    k.block(Vec3::new(x0, y0 - 0.5, PLINTH + DOOR_H + 0.15), Vec3::new(x1, y0 - 0.38, PLINTH + DOOR_H + 0.3));
    // Each leaf is a moving part: it slides in along X to close the door.
    let mid = (dl + dr) * 0.5;
    for (name, a, b, dir) in [("door_left", x0 + 0.2, dl - 0.1, 1.0f32), ("door_right", dr + 0.1, x1 - 0.2, -1.0)] {
        let pivot = Vec3::new((a + b) * 0.5, y0 - 0.29, PLINTH);
        let shut = if dir > 0.0 { mid - b } else { a - mid };
        s.part(name, Motion::Slide, pivot, Vec3::X * dir, Some((0.0, shut)), |k| {
            k.mat(ids::PAINT).block(Vec3::new(a, y0 - 0.38, PLINTH), Vec3::new(b, y0 - 0.2, PLINTH + DOOR_H + 0.1));
            k.mat(ids::PAINT_DARK).block(Vec3::new(a, y0 - 0.4, PLINTH + 1.0), Vec3::new(b, y0 - 0.38, PLINTH + 1.15));
        });
    }
    let k = s.k(Stage::Roof);
    k.mat(ids::HAZARD).block(Vec3::new(dl, y0 - 0.9, 0.05), Vec3::new(dr, y0 - 0.7, 0.08));
    k.mat(ids::PAINT_DARK).block(Vec3::new(x1 + 0.2, y0 + 0.2, PLINTH), Vec3::new(x1 + 0.7, y0 + 0.5, 3.2));
    k.mat(glow).block(Vec3::new(x1 + 0.1, y0 + 0.1, 3.2), Vec3::new(x1 + 0.8, y0 + 0.6, 3.4));
    s.k(Stage::Team).mat(ids::TEAM).block(Vec3::new(x0, y0 - 0.2, EAVE - 0.9), Vec3::new(x1, y0 - 0.08, EAVE - 0.55));
    let t2 = s.k(Stage::Team);
    for sx in [x0 - 0.12, x1 + 0.02] {
        t2.block(Vec3::new(sx, y0, EAVE - 0.9), Vec3::new(sx + 0.1, y1, EAVE - 0.55));
    }
}

/// Control tower: three-storey shaft, glazed cab, antennas, beacon.
fn tower(s: &mut Site, c: Vec2, half: Vec2, r: &mut rand_chacha::ChaCha8Rng) {
    shell(s, c, half, 0.0, TOWER_H, true);
    facade(s, c, half, 0, false, &[(1.4, 1.0), (4.2, 1.0)], r);
    let y0 = c.y - half.y + 0.05;
    s.k(Stage::Roof).at(Mat4::from_translation(Vec3::new(c.x, y0 - 0.03, PLINTH)), |k| {
        door(k, 0.0, 1.2, 2.3);
    });
    let (em, glow) = (s.p.emissive, if s.p.emissive { sid::LIT } else { sid::GLASS });
    let ch = half + Vec2::splat(0.7);
    let k = s.k(Stage::Roof);
    k.mat(ids::PAINT_DARK).block((c - ch).extend(CAB_Z - 0.05), (c + ch).extend(CAB_Z + 0.3));
    k.at(Mat4::from_translation(c.extend(0.0)), |k| {
        kit::sides(k, ch.x - 0.1, ch.y - 0.1, |k, _, w| {
            let n = ((w / 1.1).round() as usize).max(2);
            let (z0, z1) = (CAB_Z + 0.5, CAB_Z + CAB_H);
            for i in 0..n {
                let (l, rr) = (-w * 0.5 + w * i as f32 / n as f32, -w * 0.5 + w * (i + 1) as f32 / n as f32);
                k.mat(pane_id(r, em, 0.85)).quad(Vec3::new(l, 0.0, z0), Vec3::new(rr, 0.0, z0), Vec3::new(rr, 0.0, z1), Vec3::new(l, 0.0, z1));
                k.mat(ids::PAINT_DARK).block(Vec3::new(l - 0.04, -0.1, z0), Vec3::new(l + 0.04, 0.0, z1));
            }
            k.block(Vec3::new(-w * 0.5, -0.1, z0 - 0.15), Vec3::new(w * 0.5, 0.0, z0));
        });
    });
    let rt = CAB_Z + CAB_H;
    k.mat(ids::PAINT_DARK).block((c - ch - Vec2::splat(0.25)).extend(rt), (c + ch + Vec2::splat(0.25)).extend(rt + 0.25));
    k.mat(ids::SCAFFOLD).frustum((c + Vec2::new(0.6, 0.5)).extend(rt + 0.25), 0.05, 0.03, 3.2, 6, true);
    k.frustum((c + Vec2::new(-0.7, -0.4)).extend(rt + 0.25), 0.04, 0.02, 2.0, 6, true);
    k.mat(ids::PAINT).block(Vec3::new(c.x - 0.7, c.y - 0.1, rt + 1.4), Vec3::new(c.x - 0.1, c.y + 0.1, rt + 1.5));
    k.mat(ids::PAINT_DARK).block(Vec3::new(c.x - 0.6, c.y - 0.5, rt + 0.25), Vec3::new(c.x + 0.6, c.y - 0.3, rt + 0.9));
    k.mat(glow).block(Vec3::new(c.x + 0.5, c.y + 0.4, rt + 3.45), Vec3::new(c.x + 0.7, c.y + 0.6, rt + 3.65));
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM);
    t.block(Vec3::new(c.x - half.x - 0.12, y0 - 0.17, TOWER_H - 1.2), Vec3::new(c.x + half.x + 0.12, y0 - 0.05, TOWER_H - 0.8));
    t.block((c - ch).extend(CAB_Z + 0.3), Vec3::new(c.x + ch.x, c.y - ch.y + 0.1, CAB_Z + 0.5));
}

/// Windsock: a pole, a stay ring and four striped, tapering cone segments.
fn windsock(s: &mut Site, at: Vec2) {
    let k = s.k(Stage::Roof);
    k.mat(ids::CONCRETE).block((at - Vec2::splat(0.3)).extend(0.0), (at + Vec2::splat(0.3)).extend(0.2));
    k.mat(ids::SCAFFOLD).frustum(at.extend(0.2), 0.06, 0.04, 4.8, 6, true);
    let top = Vec3::new(at.x, at.y, 4.7);
    k.at(Mat4::from_translation(top) * Mat4::from_rotation_y(FRAC_PI_2), |k| {
        for i in 0..4 {
            let (r0, r1) = (0.36 - 0.06 * i as f32, 0.30 - 0.06 * i as f32);
            k.mat(if i % 2 == 0 { ids::HAZARD } else { ids::CANVAS });
            k.frustum(Vec3::new(0.0, 0.0, 0.1 + i as f32 * 0.45), r0, r1, 0.45, 8, false);
        }
    });
}
