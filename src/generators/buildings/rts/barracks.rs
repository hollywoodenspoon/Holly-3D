//! Barracks (R1 reference template for the RTS buildings): two low
//! accommodation wings either side of a taller entrance block, a parade
//! strip out front and a flag mast. Each part goes into its build stage;
//! the door is its own part so R3 can joint it.

use super::super::pane_id;
use super::parts::{door, flag, mast, parapet, roof_unit, window};
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Mat4, Vec2, Vec3};
use rand::Rng;

/// Plinth, wing and entrance heights.
const PLINTH: f32 = 0.3;
const WING_H: f32 = 3.6;
const CORE_H: f32 = 5.2;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    // The front 1.8 m is the parade strip.
    let front = -hy + 1.8;
    let core_hx = (hx * 0.32).clamp(1.8, 3.2);
    let wing_c = |sign: f32| Vec2::new(sign * (core_hx + hx) * 0.5, (front + hy) * 0.5);
    let wing_half = Vec2::new((hx - core_hx) * 0.5, (hy - front) * 0.5);
    for (i, sign) in [-1.0f32, 1.0].into_iter().enumerate() {
        // Skip windows on the side that meets the entrance block.
        let inner = if sign < 0.0 { 1 } else { 3 };
        block(s, wing_c(sign), wing_half, WING_H, inner, i == 0);
    }
    let core_c = Vec2::new(0.0, (front - 1.0 + hy - 0.6) * 0.5);
    let core_half = Vec2::new(core_hx, (hy - 0.6 - front + 1.0) * 0.5);
    block(s, core_c, core_half, CORE_H, 9, false);
    entrance(s, core_c, core_half);
    parade(s, hx, hy, front);
}

/// One block: plinth, frame, walls, roof and fittings, team band.
fn block(s: &mut Site, c: Vec2, half: Vec2, h: f32, skip_side: usize, tank: bool) {
    let p = &s.p;
    let (em, lit) = (p.emissive, 0.45);
    // Tarred footing plinth (reads against the pale pad).
    s.k(Stage::Foundation).mat(sid::ASPHALT).block((c - half - Vec2::splat(0.15)).extend(0.0), (c + half + Vec2::splat(0.15)).extend(PLINTH));
    // Frame: corner and bay columns, ring beam.
    let k = s.k(Stage::Frame);
    k.mat(ids::PAINT_DARK);
    let bays_x = ((half.x * 2.0 / 3.0).round() as usize).max(1);
    let bays_y = ((half.y * 2.0 / 3.0).round() as usize).max(1);
    let mut cols = vec![];
    for i in 0..=bays_x {
        let x = c.x - half.x + half.x * 2.0 * i as f32 / bays_x as f32;
        cols.push(Vec2::new(x, c.y - half.y));
        cols.push(Vec2::new(x, c.y + half.y));
    }
    for j in 1..bays_y {
        let y = c.y - half.y + half.y * 2.0 * j as f32 / bays_y as f32;
        cols.push(Vec2::new(c.x - half.x, y));
        cols.push(Vec2::new(c.x + half.x, y));
    }
    for q in &cols {
        k.block((*q - Vec2::splat(0.16)).extend(PLINTH), (*q + Vec2::splat(0.16)).extend(h));
    }
    // Starter bars out of the footings (hidden in the columns later).
    let f = s.k(Stage::Foundation);
    for q in &cols {
        f.mat(sid::REBAR).block((*q - Vec2::splat(0.03)).extend(PLINTH), (*q + Vec2::splat(0.03)).extend(PLINTH + 0.9));
    }
    let k = s.k(Stage::Frame);
    parapet(k, c, half + Vec2::splat(0.1), h - 0.35, 0.35, 0.3, ids::PAINT_DARK);
    // Walls, a touch inside the frame.
    s.k(Stage::Walls).mat(ids::PAINT).block((c - half + Vec2::splat(0.05)).extend(PLINTH), (c + half - Vec2::splat(0.05)).extend(h - 0.35));
    // Roof slab, parapet, roof kit.
    let mut r = kit::rng(s.p.seed, (c.x * 100.0) as i64 as u64 ^ 0xBA22);
    let k = s.k(Stage::Roof);
    k.mat(sid::SLATE).block((c - half).extend(h - 0.3), (c + half).extend(h - 0.05));
    parapet(k, c, half + Vec2::splat(0.12), h - 0.05, 0.4, 0.22, ids::CONCRETE);
    let units = r.gen_range(1..=2);
    for u in 0..units {
        let at = c + Vec2::new((u as f32 - 0.5 * (units - 1) as f32) * half.x * 0.8, half.y * 0.2);
        roof_unit(k, at, h - 0.05, Vec2::new(0.5, 0.4), 0.55);
    }
    if tank {
        let at = c + Vec2::new(-half.x * 0.5, -half.y * 0.35);
        k.mat(ids::PAINT_DARK).frustum(at.extend(h - 0.05), 0.55, 0.55, 1.2, 10, true);
    }
    // Windows on the faces, bay by bay.
    k.at(Mat4::from_translation(c.extend(0.0)), |k| {
        kit::sides(k, half.x - 0.05, half.y - 0.05, |k, side, w| {
            if side == skip_side {
                return;
            }
            let n = ((w / 3.0).round() as usize).max(1);
            for i in 0..n {
                let x = -w * 0.5 + w * (i as f32 + 0.5) / n as f32;
                window(k, x, 1.3, 1.1, 1.0, pane_id(&mut r, em, lit));
                if h > 4.5 {
                    window(k, x, 3.4, 1.1, 0.9, pane_id(&mut r, em, lit));
                }
            }
        });
    });
    // Team band under the parapet on the front.
    s.k(Stage::Team).mat(ids::TEAM).block(Vec3::new(c.x - half.x - 0.12, c.y - half.y - 0.2, h - 0.8), Vec3::new(c.x + half.x + 0.12, c.y - half.y - 0.08, h - 0.55));
}

/// Double door, canopy, lamp and sign board on the entrance block.
fn entrance(s: &mut Site, c: Vec2, half: Vec2) {
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let y0 = c.y - half.y + 0.05;
    let k = s.k(Stage::Roof);
    k.at(Mat4::from_translation(Vec3::new(c.x, y0 - 0.03, PLINTH)), |k| {
        door(k, 0.0, 2.2, 2.6);
    });
    let z = PLINTH + 3.0;
    k.mat(ids::PAINT_DARK).block(Vec3::new(c.x - 1.8, y0 - 1.6, z), Vec3::new(c.x + 1.8, y0, z + 0.2));
    for sx in [-1.65, 1.65] {
        k.block(Vec3::new(c.x + sx - 0.07, y0 - 1.55, 0.0), Vec3::new(c.x + sx + 0.07, y0 - 1.41, z));
    }
    k.mat(glow).block(Vec3::new(c.x - 0.3, y0 - 0.9, z - 0.08), Vec3::new(c.x + 0.3, y0 - 0.6, z));
    // Sign board over the canopy (team-coloured on the finished building).
    s.k(Stage::Team).mat(ids::TEAM).block(Vec3::new(c.x - 1.4, y0 - 0.12, z + 0.45), Vec3::new(c.x + 1.4, y0 - 0.02, z + 1.15));
    // Comms whip on the entrance roof.
    let at = Vec2::new(c.x + half.x * 0.5, c.y + half.y * 0.4);
    s.k(Stage::Roof).mat(ids::SCAFFOLD).frustum(at.extend(CORE_H - 0.05), 0.05, 0.02, 3.2, 5, true);
}

/// Parade strip with painted lines, a flag mast and kerb posts.
fn parade(s: &mut Site, hx: f32, hy: f32, front: f32) {
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, front, 0.06));
    let k = s.k(Stage::Roof);
    let rows = ((hx * 2.0 - 2.0) / 1.6).floor().max(1.0) as usize;
    for i in 0..rows {
        let x = -hx + 1.0 + i as f32 * 1.6;
        k.mat(sid::LANE).block(Vec3::new(x, -hy + 0.5, 0.06), Vec3::new(x + 0.6, -hy + 0.58, 0.075));
    }
    let at = Vec2::new(hx - 0.7, -hy + 0.7);
    mast(s.k(Stage::Roof), at, 7.5);
    flag(s.k(Stage::Team), at, 7.5);
    let k = s.k(Stage::Roof);
    for x in [-hx + 0.3, hx - 1.6] {
        k.mat(ids::HAZARD).block(Vec3::new(x - 0.1, -hy + 0.1, 0.0), Vec3::new(x + 0.1, -hy + 0.3, 0.9));
    }
}
