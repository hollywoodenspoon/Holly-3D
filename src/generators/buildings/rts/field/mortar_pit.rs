//! Mortar pit: a deep round firing position with a spoil parapet, sandbag
//! lip, timber revetment, and a mortar tube aimed forward over the rim.

use super::super::fparts::{bag_ring, berm_ring};
use super::super::ids;
use super::super::site::{Site, Stage};
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

const DEPTH: f32 = 1.0;

pub fn build(s: &mut Site) {
    let min = Vec2::splat(-1.5);
    let max = Vec2::splat(1.5);
    s.hole(min, max, DEPTH);

    // Foundation: spoil parapet ring with a rear entrance gap (+Y).
    let k = s.k(Stage::Foundation);
    berm_ring(k, Vec2::ZERO, 1.8, 2.4, 0.6, Some((FRAC_PI_2, 0.9)));

    // Frame: timber revetment lining the hole walls.
    let k = s.k(Stage::Frame);
    k.mat(ids::PLANKS);
    k.block(Vec3::new(min.x, min.y, -DEPTH), Vec3::new(max.x, min.y + 0.08, 0.0));
    k.block(Vec3::new(min.x, max.y - 0.08, -DEPTH), Vec3::new(max.x, max.y, 0.0));
    k.block(Vec3::new(min.x, min.y, -DEPTH), Vec3::new(min.x + 0.08, max.y, 0.0));
    k.block(Vec3::new(max.x - 0.08, min.y, -DEPTH), Vec3::new(max.x, max.y, 0.0));

    // Walls: sandbag ring on top of the parapet.
    let mut r = kit::rng(s.p.seed, 0xC441);
    let k = s.k(Stage::Walls);
    bag_ring(k, Vec2::ZERO, 2.0, 0.6, 2, Some((FRAC_PI_2, 0.9)), &mut r);

    // Roof: mortar, crates, aiming stake.
    let k = s.k(Stage::Roof);
    k.mat(sid::IRON).frustum(Vec3::new(0.0, 0.0, -0.85), 0.3, 0.2, 0.1, 8, true);
    k.mat(sid::IRON);
    for sx in [-0.2f32, 0.2] {
        k.beam(Vec3::new(sx, 0.0, -0.85), Vec3::new(0.0, -0.45, -0.35), 0.06, 0.06);
    }
    let start = Vec3::new(0.0, 0.0, -0.75);
    let len = 1.2;
    let end = Vec3::new(0.0, -len * 0.5, -0.75 + len * 0.866);
    k.tube(start, end, 0.07, 8);
    k.mat(ids::PAINT_DARK);
    k.block(Vec3::new(0.6, 0.6, -DEPTH), Vec3::new(1.0, 1.0, -DEPTH + 0.35));
    k.block(Vec3::new(0.6, 0.6, -DEPTH + 0.35), Vec3::new(1.0, 1.0, -DEPTH + 0.7));
    k.block(Vec3::new(0.65, 0.95, -DEPTH), Vec3::new(0.95, 1.05, -DEPTH + 0.3));
    k.mat(ids::PLANKS).block(Vec3::new(1.3, -2.2, 0.0), Vec3::new(1.4, -2.1, 1.0));

    // Team: team band round one crate.
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(Vec3::new(0.58, 0.58, -DEPTH + 0.2), Vec3::new(1.02, 1.02, -DEPTH + 0.28));
}
