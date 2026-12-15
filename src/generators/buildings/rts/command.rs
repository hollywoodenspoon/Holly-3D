//! Command Centre (RTS Base): a two-level core with a glazed control floor,
//! two side annexes (a helipad roof and a vehicle bay), a lattice mast with
//! aerials and a roof satellite dish. Parts go into their build stage; the
//! dish and door are separate parts for R3.

use super::super::pane_id;
use super::parts::{dish, door, facade, lattice, roof_unit, shell, PLINTH};
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid, Kit};
use bevy::math::{Mat4, Vec2, Vec3};
use rand::Rng;
use rand_chacha::ChaCha8Rng;

/// Lower roof, control-floor roof and annex heights.
const LH: f32 = 4.4;
const UH: f32 = 8.0;
const AH: f32 = 3.4;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    let core_hx = (hx * 0.5).clamp(3.0, 7.0);
    let (y0, y1) = (-hy + 3.6, hy - 0.6);
    let c = Vec2::new(0.0, (y0 + y1) * 0.5);
    let half = Vec2::new(core_hx, (y1 - y0) * 0.5);
    let up = half - Vec2::splat(0.9);
    let mut r = kit::rng(s.p.seed, 0xC0DE);
    shell(s, c, half, 0.0, LH, true);
    shell(s, c, up, LH, UH, true);
    facade(s, c, half, 9, true, &[(1.3, 1.2)], &mut r);
    control_floor(s, c, up, &mut r);
    bands(s, c, half, up);
    entrance(s, c, half);
    // Annexes: left carries the helipad, right is the vehicle bay.
    let (ax0, ax1) = (core_hx - 0.1, hx - 0.3);
    let ah = Vec2::new((ax1 - ax0) * 0.5, (y1 - y0 - 2.0) * 0.5);
    for (i, sign) in [-1.0f32, 1.0].into_iter().enumerate() {
        let ac = Vec2::new(sign * (ax0 + ax1) * 0.5, c.y);
        shell(s, ac, ah, 0.0, AH, true);
        facade(s, ac, ah, if i == 0 { 1 } else { 3 }, false, &[(1.2, 1.1)], &mut r);
        let k = s.k(Stage::Team);
        k.mat(ids::TEAM).block(Vec3::new(ac.x - ah.x - 0.12, ac.y - ah.y - 0.2, AH - 0.85), Vec3::new(ac.x + ah.x + 0.12, ac.y - ah.y - 0.08, AH - 0.6));
        if i == 0 {
            helipad(s.k(Stage::Roof), ac, ah.x.min(ah.y) - 0.45);
        } else {
            vehicle_bay(s, ac, ah);
        }
    }
    roof_kit(s, c, up, &mut r);
    mast_and_dish(s, c, up);
    apron(s, hx, y0);
}

/// Glazed control floor: curtain wall panes in dark mullions, set on every face.
fn control_floor(s: &mut Site, c: Vec2, up: Vec2, r: &mut ChaCha8Rng) {
    let em = s.p.emissive;
    s.k(Stage::Roof).at(Mat4::from_translation(c.extend(0.0)), |k| {
        kit::sides(k, up.x - 0.05, up.y - 0.05, |k, _, w| {
            let n = ((w / 1.8).round() as usize).max(2);
            let (z0, z1) = (LH + 1.0, UH - 1.4);
            for i in 0..n {
                let (l, rr) = (-w * 0.5 + 0.3 + (w - 0.6) * i as f32 / n as f32, -w * 0.5 + 0.3 + (w - 0.6) * (i + 1) as f32 / n as f32);
                k.mat(pane_id(r, em, 0.6)).quad(Vec3::new(l, 0.0, z0), Vec3::new(rr, 0.0, z0), Vec3::new(rr, 0.0, z1), Vec3::new(l, 0.0, z1));
                k.mat(ids::PAINT_DARK).block(Vec3::new(l - 0.05, -0.1, z0), Vec3::new(l + 0.05, 0.0, z1));
            }
            let rr = -w * 0.5 + w - 0.3;
            k.block(Vec3::new(rr - 0.05, -0.1, z0), Vec3::new(rr + 0.05, 0.0, z1));
            k.block(Vec3::new(-w * 0.5 + 0.2, -0.12, z0 - 0.12), Vec3::new(w * 0.5 - 0.2, 0.0, z0));
            k.block(Vec3::new(-w * 0.5 + 0.2, -0.12, z1), Vec3::new(w * 0.5 - 0.2, 0.0, z1 + 0.12));
        });
    });
}

/// Team-colour bands on the core and the control floor.
fn bands(s: &mut Site, c: Vec2, half: Vec2, up: Vec2) {
    let k = s.k(Stage::Team);
    k.mat(ids::TEAM);
    k.block(Vec3::new(c.x - half.x - 0.12, c.y - half.y - 0.2, LH - 0.85), Vec3::new(c.x + half.x + 0.12, c.y - half.y - 0.08, LH - 0.55));
    k.block(Vec3::new(c.x - up.x - 0.12, c.y - up.y - 0.2, UH - 1.0), Vec3::new(c.x + up.x + 0.12, c.y - up.y - 0.08, UH - 0.65));
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * (half.x + 0.1);
        k.block(Vec3::new(x - 0.1, c.y - half.y + 0.5, LH - 0.85), Vec3::new(x + 0.1, c.y + half.y - 0.5, LH - 0.55));
    }
}

/// Double door, canopy, lamps and a team sign board on the front.
fn entrance(s: &mut Site, c: Vec2, half: Vec2) {
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let y0 = c.y - half.y + 0.05;
    let k = s.k(Stage::Roof);
    k.at(Mat4::from_translation(Vec3::new(c.x, y0 - 0.03, PLINTH)), |k| {
        door(k, 0.0, 2.8, 2.8);
    });
    let z = PLINTH + 3.2;
    k.mat(ids::PAINT_DARK).block(Vec3::new(c.x - 2.2, y0 - 1.8, z), Vec3::new(c.x + 2.2, y0, z + 0.22));
    for sx in [-2.0, 2.0] {
        k.block(Vec3::new(c.x + sx - 0.08, y0 - 1.72, 0.0), Vec3::new(c.x + sx + 0.08, y0 - 1.56, z));
        k.mat(glow).block(Vec3::new(c.x + sx * 0.5 - 0.25, y0 - 1.1, z - 0.08), Vec3::new(c.x + sx * 0.5 + 0.25, y0 - 0.8, z));
        k.mat(ids::PAINT_DARK);
    }
    s.k(Stage::Team).mat(ids::TEAM).block(Vec3::new(c.x - 1.6, y0 - 0.12, z + 0.5), Vec3::new(c.x + 1.6, y0 - 0.02, z + 1.2));
}

/// Concrete helipad disc with a hazard ring and an H.
fn helipad(k: &mut Kit, c: Vec2, r: f32) {
    let z = AH - 0.05;
    k.mat(ids::HAZARD).frustum(c.extend(z), r, r, 0.06, 20, true);
    k.mat(ids::CONCRETE).frustum(c.extend(z), r - 0.2, r - 0.2, 0.08, 20, true);
    let (a, w) = (r * 0.4, 0.12);
    k.mat(ids::HAZARD);
    for sx in [-a, a] {
        k.block(Vec3::new(c.x + sx - w, c.y - a, z + 0.08), Vec3::new(c.x + sx + w, c.y + a, z + 0.1));
    }
    k.block(Vec3::new(c.x - a, c.y - w, z + 0.08), Vec3::new(c.x + a, c.y + w, z + 0.1));
}

/// Roller door and hazard apron step for the right annex's vehicle bay.
fn vehicle_bay(s: &mut Site, ac: Vec2, ah: Vec2) {
    let y = ac.y - ah.y;
    let w = (ah.x * 2.0 - 1.0).min(3.2);
    let k = s.k(Stage::Roof);
    k.mat(ids::PAINT_DARK).block(Vec3::new(ac.x - w * 0.5 - 0.15, y - 0.12, PLINTH), Vec3::new(ac.x - w * 0.5, y, 2.9));
    k.block(Vec3::new(ac.x + w * 0.5, y - 0.12, PLINTH), Vec3::new(ac.x + w * 0.5 + 0.15, y, 2.9));
    k.block(Vec3::new(ac.x - w * 0.5 - 0.15, y - 0.18, 2.75), Vec3::new(ac.x + w * 0.5 + 0.15, y, 3.0));
    for i in 0..6 {
        let z = PLINTH + 0.05 + i as f32 * 0.42;
        k.mat(ids::PAINT).block(Vec3::new(ac.x - w * 0.5, y - 0.07, z), Vec3::new(ac.x + w * 0.5, y, z + 0.38));
    }
    k.mat(ids::HAZARD).block(Vec3::new(ac.x - w * 0.5, y - 0.9, 0.0), Vec3::new(ac.x + w * 0.5, y - 0.7, 0.07));
}

/// Air handlers and roof lamps on the control-floor roof.
fn roof_kit(s: &mut Site, c: Vec2, up: Vec2, r: &mut ChaCha8Rng) {
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    for sx in [-0.55f32, 0.1] {
        let at = c + Vec2::new(sx * up.x, up.y * 0.55 + r.gen_range(-0.2..0.2));
        roof_unit(k, at, UH - 0.05, Vec2::new(0.6, 0.5), 0.6);
    }
    for sx in [-1.0f32, 1.0] {
        let at = c + Vec2::new(sx * (up.x - 0.4), -up.y + 0.4);
        k.mat(ids::PAINT_DARK).frustum(at.extend(UH - 0.05), 0.05, 0.04, 1.4, 5, true);
        k.mat(glow).block((at - Vec2::splat(0.1)).extend(UH + 1.35), (at + Vec2::splat(0.1)).extend(UH + 1.5));
    }
}

/// Lattice mast with platform and aerials, and the dish part.
fn mast_and_dish(s: &mut Site, c: Vec2, up: Vec2) {
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let at = c + Vec2::new(up.x * 0.62, up.y * 0.1);
    let (z0, h) = (UH - 0.05, 12.0);
    let k = s.k(Stage::Roof);
    k.mat(ids::CONCRETE).block((at - Vec2::splat(0.9)).extend(z0), (at + Vec2::splat(0.9)).extend(z0 + 0.3));
    lattice(k, at, z0 + 0.3, h, 0.7, 0.25);
    let pz = z0 + 0.3 + h * 0.7;
    k.mat(ids::PAINT_DARK).block((at - Vec2::splat(0.6)).extend(pz), (at + Vec2::splat(0.6)).extend(pz + 0.08));
    for (i, a) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].into_iter().enumerate() {
        let p = at + Vec2::new(a.0, a.1) * 1.0;
        k.mat(ids::SCAFFOLD).frustum(p.extend(pz), 0.03, 0.015, 1.0 + 0.4 * i as f32, 5, true);
    }
    let top = z0 + 0.3 + h;
    for sy in [-1.0f32, 1.0] {
        k.mat(ids::PAINT).block(Vec3::new(at.x - 0.2, at.y + sy * 0.4 - 0.05, top - 2.4), Vec3::new(at.x + 0.2, at.y + sy * 0.4 + 0.05, top - 1.1));
    }
    k.mat(ids::SCAFFOLD).frustum(at.extend(top), 0.05, 0.02, 3.0, 6, true);
    k.mat(glow).block(at.extend(top + 3.0) - Vec3::new(0.1, 0.1, 0.0), at.extend(top + 3.2) + Vec3::new(0.1, 0.1, 0.0));
    s.k(Stage::Team).mat(ids::TEAM).block(Vec3::new(at.x - 0.74, at.y - 0.95, z0 + 0.3), Vec3::new(at.x + 0.74, at.y - 0.88, z0 + 1.1));
    // Dish part: built around the vertical turn axis through (x, y).
    let d = c + Vec2::new(-up.x * 0.45, -up.y * 0.1);
    dish(s.k(Stage::Roof), d.extend(UH - 0.05), 1.5);
}

/// Front apron: slab, parking bay lines, hazard bay edges, lamp posts.
fn apron(s: &mut Site, hx: f32, y0: f32) {
    let hy = s.hy;
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, y0, 0.06));
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    let n = ((hx * 2.0 - 2.0) / 3.0).floor().max(1.0) as usize;
    for i in 0..=n {
        let x = -hx + 1.0 + i as f32 * (hx * 2.0 - 2.0) / n as f32;
        k.mat(sid::LANE).block(Vec3::new(x - 0.05, -hy + 0.4, 0.06), Vec3::new(x + 0.05, -hy + 2.2, 0.075));
    }
    k.mat(ids::HAZARD).block(Vec3::new(-hx + 1.0, -hy + 0.3, 0.06), Vec3::new(hx - 1.0, -hy + 0.4, 0.08));
    for sx in [-1.0f32, 1.0] {
        let x = sx * (hx - 0.5);
        k.mat(ids::PAINT_DARK).frustum(Vec3::new(x, y0 - 0.5, 0.0), 0.06, 0.04, 3.4, 6, true);
        k.mat(glow).block(Vec3::new(x - 0.2, y0 - 0.65, 3.4), Vec3::new(x + 0.2, y0 - 0.35, 3.5));
    }
}
