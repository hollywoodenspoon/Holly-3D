//! Vehicle Factory: a wide barrel-roofed hangar (segmented arch panels on
//! steel ribs) with a roller door on the front, a gantry crane inside, a
//! two-storey office annex and a hazard-marked vehicle apron.

use super::parts::{facade, fence, roof_unit, shell, PLINTH};
use super::moving::Motion;
use super::site::{Site, Stage};
use super::ids;
use crate::generators::kit::{self, ids as sid, Kit};
use bevy::math::{Mat4, Quat, Vec2, Vec3, Vec4};

const EAVE: f32 = 5.6;
const SAG: f32 = 2.8;
const SEGS: usize = 8;
const DOOR_W: f32 = 7.0;
const DOOR_H: f32 = 4.7;

/// Arch points in (y, z): `n + 1` points from the left eave to the right.
struct Arch {
    cy: f32,
    r: f32,
    phi: f32,
}

impl Arch {
    fn new(cy: f32, a: f32) -> Self {
        let r = (a * a + SAG * SAG) / (2.0 * SAG);
        Self { cy, r, phi: (a / r).asin() }
    }
    fn pt(&self, i: usize, grow: f32) -> Vec2 {
        let ph = -self.phi + 2.0 * self.phi * i as f32 / SEGS as f32;
        let r = self.r + grow;
        Vec2::new(self.cy + r * ph.sin(), EAVE + r * ph.cos() - (self.r - SAG))
    }
}

/// Maps local (x, y, z) to world (z, x, y): a prism over a (y, z) outline
/// extruded along world X.
fn along_x(x: f32) -> Mat4 {
    Mat4::from_cols(Vec4::new(0.0, 1.0, 0.0, 0.0), Vec4::new(0.0, 0.0, 1.0, 0.0), Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(x, 0.0, 0.0, 1.0))
}

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    let half = Vec2::new(hx * 0.66, (hy * 2.0 - 3.7) * 0.5);
    let c = Vec2::new(-hx + 0.4 + half.x, -hy + 3.3 + half.y);
    s.k(Stage::Foundation).mat(ids::CONCRETE).block(Vec3::new(-hx, -hy, 0.0), Vec3::new(hx, hy, 0.06));
    hangar_frame(s, c, half);
    hangar_walls(s, c, half);
    hangar_roof(s, c, half);
    door_part(s, c, half);
    crane(s, c, half);
    let mut r = kit::rng(s.p.seed, 0xFAC7);
    // Office annex beside the hangar's front end.
    let ax0 = c.x + half.x + 0.2;
    let ah = Vec2::new((hx - 0.4 - ax0) * 0.5, 2.8);
    let ac = Vec2::new((ax0 + hx - 0.4) * 0.5, c.y - half.y + ah.y);
    shell(s, ac, ah, 0.0, 6.2, true);
    facade(s, ac, ah, 3, false, &[(1.3, 1.1), (4.0, 1.1)], &mut r);
    let k = s.k(Stage::Roof);
    roof_unit(k, ac + Vec2::new(0.0, 1.0), 6.15, Vec2::new(0.6, 0.5), 0.6);
    k.mat(ids::PAINT_DARK).frustum((ac + Vec2::new(0.8, -1.0)).extend(6.15), 0.05, 0.04, 2.6, 5, true);
    s.k(Stage::Team).mat(ids::TEAM).block(Vec3::new(ac.x - ah.x - 0.12, ac.y - ah.y - 0.2, 5.0), Vec3::new(ac.x + ah.x + 0.12, ac.y - ah.y - 0.08, 5.35));
    apron(s, hx, hy, c.y - half.y, c.x);
    let glow = if s.p.emissive { sid::LIT } else { sid::GLASS };
    for sx in [-1.0f32, 1.0] {
        let x = c.x + sx * (DOOR_W * 0.5 + 1.3);
        let k = s.k(Stage::Roof);
        k.mat(ids::PAINT_DARK).block(Vec3::new(x - 0.1, c.y - half.y - 0.5, EAVE - 1.6), Vec3::new(x + 0.1, c.y - half.y, EAVE - 1.4));
        k.mat(glow).block(Vec3::new(x - 0.25, c.y - half.y - 0.7, EAVE - 1.6), Vec3::new(x + 0.25, c.y - half.y - 0.4, EAVE - 1.45));
    }
    let f = Vec2::new(hx - 0.2, hy - 0.2);
    fence(s.k(Stage::Roof), Vec2::new(-f.x, f.y), f, 1.6);
}

/// Footings, columns every 3.5 m and arched steel ribs.
fn hangar_frame(s: &mut Site, c: Vec2, half: Vec2) {
    let bays = ((half.x * 2.0 / 3.5).round() as usize).max(2);
    let arch = Arch::new(c.y, half.y);
    s.k(Stage::Foundation).mat(sid::ASPHALT).block((c - half - Vec2::splat(0.2)).extend(0.0), (c + half + Vec2::splat(0.2)).extend(PLINTH));
    for i in 0..=bays {
        let x = c.x - half.x + 2.0 * half.x * i as f32 / bays as f32;
        for sy in [-1.0f32, 1.0] {
            let q = Vec2::new(x, c.y + sy * half.y);
            s.k(Stage::Foundation).mat(sid::REBAR).block((q - Vec2::splat(0.03)).extend(PLINTH), (q + Vec2::splat(0.03)).extend(PLINTH + 0.9));
            let k = s.k(Stage::Frame);
            k.mat(ids::PAINT_DARK).block(q.extend(PLINTH) - Vec3::new(0.18, 0.18, 0.0), q.extend(EAVE) + Vec3::new(0.18, 0.18, 0.0));
        }
        let k = s.k(Stage::Frame);
        k.mat(ids::PAINT_DARK);
        for j in 0..SEGS {
            let (a, b) = (arch.pt(j, -0.05), arch.pt(j + 1, -0.05));
            k.beam(Vec3::new(x, a.x, a.y), Vec3::new(x, b.x, b.y), 0.22, 0.3);
        }
    }
    // Eave ring beams along both long sides.
    let k = s.k(Stage::Frame);
    for sy in [-1.0f32, 1.0] {
        k.block(Vec3::new(c.x - half.x - 0.2, c.y + sy * half.y - 0.2, EAVE - 0.3), Vec3::new(c.x + half.x + 0.2, c.y + sy * half.y + 0.2, EAVE));
    }
}

/// Hollow walls: back, ends, and the front in two leaves plus a lintel.
fn hangar_walls(s: &mut Site, c: Vec2, half: Vec2) {
    let t = 0.3;
    let (x0, x1, y0, y1) = (c.x - half.x, c.x + half.x, c.y - half.y, c.y + half.y);
    let arch = Arch::new(c.y, half.y);
    let k = s.k(Stage::Walls);
    k.mat(ids::PAINT);
    k.block(Vec3::new(x0, y1 - t, PLINTH), Vec3::new(x1, y1, EAVE - 0.3));
    let (dl, dr) = (c.x - DOOR_W * 0.5, c.x + DOOR_W * 0.5);
    k.block(Vec3::new(x0, y0, PLINTH), Vec3::new(dl, y0 + t, EAVE - 0.3));
    k.block(Vec3::new(dr, y0, PLINTH), Vec3::new(x1, y0 + t, EAVE - 0.3));
    k.block(Vec3::new(dl, y0, PLINTH + DOOR_H), Vec3::new(dr, y0 + t, EAVE - 0.3));
    for (xa, xb) in [(x0, x0 + t), (x1 - t, x1)] {
        k.block(Vec3::new(xa, y0, PLINTH), Vec3::new(xb, y1, EAVE - 0.3));
        // Gable under the arch: convex outline in (y, z), right to left.
        let outline: Vec<Vec2> = (0..=SEGS).rev().map(|i| arch.pt(i, -0.25)).collect();
        k.at(along_x(xa), |k| k.prism(&outline, 0.0, t, true, true));
    }
    s.k(Stage::Roof).mat(ids::CONCRETE).block(Vec3::new(x0 + t, y0 + t, 0.06), Vec3::new(x1 - t, y1 - t, PLINTH));
}

/// Barrel roof: one thin prism panel per arch segment, plus ridge vents.
fn hangar_roof(s: &mut Site, c: Vec2, half: Vec2) {
    let arch = Arch::new(c.y, half.y);
    let (x0, len) = (c.x - half.x - 0.35, half.x * 2.0 + 0.7);
    let k = s.k(Stage::Roof);
    k.mat(sid::SLATE);
    for j in 0..SEGS {
        let pts = [arch.pt(j, -0.12), arch.pt(j + 1, -0.12), arch.pt(j + 1, 0.12), arch.pt(j, 0.12)];
        k.at(along_x(x0), |k| k.prism(&pts, 0.0, len, true, true));
    }
    let top = arch.pt(SEGS / 2, 0.12).y;
    k.mat(ids::PAINT_DARK);
    for i in 0..4 {
        let x = c.x - half.x * 0.7 + i as f32 * half.x * 0.47;
        k.block(Vec3::new(x - 0.5, c.y - 0.4, top - 0.05), Vec3::new(x + 0.5, c.y + 0.4, top + 0.35));
    }
    for sy in [-1.0f32, 1.0] {
        k.block(Vec3::new(x0, c.y + sy * half.y - 0.35, EAVE - 0.1), Vec3::new(x0 + len, c.y + sy * half.y + 0.35, EAVE + 0.1));
    }
    let team = s.k(Stage::Team);
    team.mat(ids::TEAM);
    for sy in [-1.0f32, 1.0] {
        let y = c.y + sy * (half.y + 0.17);
        team.block(Vec3::new(c.x - half.x, y - 0.1, EAVE - 0.95), Vec3::new(c.x + half.x, y + 0.1, EAVE - 0.55));
    }
}

/// The roller door: the slat curtain is a moving part (built shut, it
/// slides up along +Z into the header drum), then the side guides, the
/// drum and a team-colour frame.
fn door_part(s: &mut Site, c: Vec2, half: Vec2) {
    let y = c.y - half.y;
    let (dl, dr) = (c.x - DOOR_W * 0.5, c.x + DOOR_W * 0.5);
    let top = PLINTH + DOOR_H;
    let n = (DOOR_H / 0.4) as usize;
    s.part("door", Motion::Slide, Vec3::new(c.x, y - 0.04, PLINTH), Vec3::Z, Some((0.0, DOOR_H - 0.5)), |k| {
        for i in 0..n {
            let z = top - 0.4 * (i + 1) as f32;
            k.mat(if i % 2 == 0 { ids::PAINT } else { ids::PAINT_DARK }).block(Vec3::new(dl, y - 0.07, z), Vec3::new(dr, y - 0.01, z + 0.38));
        }
        let z = top - 0.4 * n as f32;
        k.mat(ids::HAZARD).block(Vec3::new(dl, y - 0.09, z - 0.12), Vec3::new(dr, y - 0.01, z));
    });
    let k = s.k(Stage::Roof);
    k.mat(ids::PAINT_DARK).tube(Vec3::new(dl, y - 0.25, top - 0.25), Vec3::new(dr, y - 0.25, top - 0.25), 0.25, 10);
    k.block(Vec3::new(dl - 0.05, y - 0.1, PLINTH), Vec3::new(dl + 0.1, y, top));
    k.block(Vec3::new(dr - 0.1, y - 0.1, PLINTH), Vec3::new(dr + 0.05, y, top));
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM);
    t.block(Vec3::new(dl - 0.35, y - 0.2, PLINTH), Vec3::new(dl - 0.05, y - 0.02, top + 0.35));
    t.block(Vec3::new(dr + 0.05, y - 0.2, PLINTH), Vec3::new(dr + 0.35, y - 0.02, top + 0.35));
    t.block(Vec3::new(dl - 0.35, y - 0.2, top), Vec3::new(dr + 0.35, y - 0.02, top + 0.35));
}

/// Interior gantry crane: runway rails on both long walls, a bridge, a
/// trolley and a hook, visible through the raised door.
fn crane(s: &mut Site, c: Vec2, half: Vec2) {
    let k: &mut Kit = s.k(Stage::Roof);
    let z = 4.1;
    let (x0, x1) = (c.x - half.x + 0.4, c.x + half.x - 0.4);
    for sy in [-1.0f32, 1.0] {
        let y = c.y + sy * (half.y - 0.55);
        k.mat(ids::PAINT_DARK).block(Vec3::new(x0, y - 0.25, z - 0.4), Vec3::new(x1, y + 0.25, z));
        k.mat(sid::IRON).block(Vec3::new(x0, y - 0.05, z), Vec3::new(x1, y + 0.05, z + 0.08));
        for i in 0..6 {
            let x = x0 + (x1 - x0) * i as f32 / 5.0;
            k.mat(ids::PAINT_DARK).block(Vec3::new(x - 0.15, c.y + sy * (half.y - 0.3) - 0.15, z - 1.2), Vec3::new(x + 0.15, c.y + sy * (half.y - 0.3) + 0.15, z - 0.4));
        }
    }
    let bx = c.x + 0.8;
    let by = half.y - 0.55;
    k.mat(ids::HAZARD).block(Vec3::new(bx - 0.3, c.y - by - 0.3, z + 0.08), Vec3::new(bx + 0.3, c.y + by + 0.3, z + 0.45));
    k.mat(ids::PAINT).block(Vec3::new(bx - 0.2, c.y - by, z + 0.45), Vec3::new(bx + 0.2, c.y + by, z + 0.95));
    let ty = c.y - 1.2;
    k.mat(ids::PAINT_DARK).block(Vec3::new(bx - 0.5, ty - 0.45, z - 0.45), Vec3::new(bx + 0.5, ty + 0.45, z + 0.08));
    k.mat(sid::IRON).tube(Vec3::new(bx, ty, z - 0.45), Vec3::new(bx, ty, 1.5), 0.03, 5);
    k.mat(ids::HAZARD).block(Vec3::new(bx - 0.15, ty - 0.1, 1.2), Vec3::new(bx + 0.15, ty + 0.1, 1.5));
}

/// Vehicle apron: lane lines, hazard chevrons at the door, bay boxes, bollards.
fn apron(s: &mut Site, hx: f32, hy: f32, front: f32, dx: f32) {
    let k = s.k(Stage::Roof);
    let ys = -hy + 0.25;
    k.mat(ids::HAZARD).block(Vec3::new(-hx + 0.4, ys, 0.06), Vec3::new(hx - 0.4, ys + 0.14, 0.08));
    k.block(Vec3::new(-hx + 0.4, front - 0.45, 0.06), Vec3::new(hx - 0.4, front - 0.31, 0.08));
    let n = (DOOR_W / 0.7) as usize + 2;
    for i in 0..n {
        let x = dx - DOOR_W * 0.5 - 0.7 + i as f32 * 0.7;
        k.cuboid(Vec3::new(x, (ys + front) * 0.5 + 0.5, 0.07), Vec3::new(0.12, (front - ys) * 0.32, 0.015), Quat::from_rotation_z(0.7));
    }
    for i in 0..4 {
        let x = -hx + 2.0 + i as f32 * 3.0;
        k.mat(sid::LANE).block(Vec3::new(x, ys + 0.5, 0.06), Vec3::new(x + 0.1, ys + 2.1, 0.075));
    }
    for sx in [-1.0f32, 1.0] {
        let x = dx + sx * (DOOR_W * 0.5 + 0.9);
        k.mat(ids::HAZARD).frustum(Vec3::new(x, front - 0.9, 0.0), 0.12, 0.12, 0.9, 8, true);
    }
}
