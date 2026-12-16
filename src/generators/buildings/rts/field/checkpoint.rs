//! Road checkpoint: an asphalt road with stop line, a guard hut, sandbag
//! flanking wall, staggered concrete barriers, and a lifting boom barrier.

use super::super::fparts::bag_line;
use super::super::ids;
use super::super::moving::Motion;
use super::super::parts::{door, facade, roof_unit, shell};
use super::super::site::{Site, Stage};
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Mat4, Vec2, Vec3};

const HUT_H: f32 = 2.6;
const PLINTH: f32 = 0.3;

pub fn build(s: &mut Site) {
    let hy = s.hy;
    let road_half = 1.75;
    let hut_c = Vec2::new(3.3, 0.0);
    let hut_half = Vec2::splat(1.2);

    // Foundation: road slab and stop line.
    let k = s.k(Stage::Foundation);
    k.mat(sid::ASPHALT).block(Vec3::new(-road_half, -hy, 0.0), Vec3::new(road_half, hy, 0.05));
    k.mat(sid::LANE).block(Vec3::new(-road_half, -0.35, 0.05), Vec3::new(road_half, -0.15, 0.08));

    // Guard hut shell, facade, door, roof unit.
    shell(s, hut_c, hut_half, 0.0, HUT_H, true);
    let mut r_facade = kit::rng(s.p.seed, 0x7A23);
    facade(s, hut_c, hut_half, 9, true, &[(1.2, 1.0)], &mut r_facade);
    let y_front = hut_c.y - hut_half.y + 0.05;
    let k = s.k(Stage::Roof);
    k.at(Mat4::from_translation(Vec3::new(hut_c.x, y_front - 0.03, PLINTH)), |k| {
        door(k, 0.0, 1.2, 2.2);
    });
    roof_unit(k, hut_c + Vec2::new(0.4, 0.3), HUT_H - 0.05, Vec2::new(0.45, 0.45), 0.5);

    // Walls: sandbag wall on the left and staggered concrete barriers.
    let mut r_bags = kit::rng(s.p.seed, 0x2B33);
    let k = s.k(Stage::Walls);
    bag_line(k, Vec2::new(-2.5, -3.5), Vec2::new(-2.5, 3.5), 0.0, 3, false, &mut r_bags);
    for (cx, cy) in [(-0.5f32, -2.0f32), (0.5, 0.0), (-0.5, 2.0)] {
        k.mat(ids::CONCRETE).block(Vec3::new(cx - 0.25, cy - 1.0, 0.0), Vec3::new(cx + 0.25, cy + 1.0, 0.5));
        k.mat(ids::CONCRETE).block(Vec3::new(cx - 0.15, cy - 1.0, 0.5), Vec3::new(cx + 0.15, cy + 1.0, 0.8));
    }
    k.mat(ids::HAZARD).block(Vec3::new(-0.65, -2.5, 0.8), Vec3::new(-0.35, -1.5, 0.82));

    // Roof: boom barrier, floodlight, STOP sign.
    let lamp_mat = if s.p.emissive { sid::LIT } else { sid::GLASS };
    let k = s.k(Stage::Roof);
    k.mat(ids::PAINT_DARK).block(Vec3::new(1.65, -0.12, 0.0), Vec3::new(1.85, 0.12, 1.0));
    s.part("boom", Motion::Turn, Vec3::new(1.75, 0.0, 1.0), Vec3::Y, Some((0.0, 85.0)), |k| {
        // The arm, striped, with a counterweight behind the pivot.
        k.mat(ids::PAINT).block(Vec3::new(-1.75, -0.07, 0.94), Vec3::new(1.75, 0.07, 1.08));
        for x in [1.0f32, 0.0, -1.0] {
            k.mat(ids::HAZARD).block(Vec3::new(x - 0.25, -0.08, 0.93), Vec3::new(x + 0.25, 0.08, 1.09));
        }
        k.mat(ids::PAINT_DARK).block(Vec3::new(1.9, -0.12, 0.85), Vec3::new(2.3, 0.12, 1.15));
        k.mat(ids::PAINT).block(Vec3::new(1.75, -0.04, 0.98), Vec3::new(1.9, 0.04, 1.04));
    });
    let k = s.k(Stage::Roof);
    k.mat(ids::SCAFFOLD).frustum(Vec3::new(2.5, -2.5, 0.0), 0.06, 0.04, 3.5, 6, true);
    k.mat(lamp_mat).block(Vec3::new(2.4, -2.6, 3.3), Vec3::new(2.6, -2.4, 3.5));
    k.mat(ids::SCAFFOLD).frustum(Vec3::new(-1.9, -0.5, 0.0), 0.04, 0.03, 2.0, 6, true);
    k.mat(ids::PAINT).block(Vec3::new(-2.0, -0.6, 2.0), Vec3::new(-1.8, -0.4, 2.6));

    // Team: band round the hut front.
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(Vec3::new(hut_c.x - hut_half.x, hut_c.y - hut_half.y - 0.1, 1.0), Vec3::new(hut_c.x + hut_half.x, hut_c.y - hut_half.y + 0.1, 1.3));
}
