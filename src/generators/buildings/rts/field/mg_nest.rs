//! Machine-gun nest: a dug-in circular position with a sandbag ring, an
//! embrasure gap facing -Y, and a traversing gun on a pintle mount.

use super::super::fparts::{bag_ring, berm_ring};
use super::super::ids;
use super::super::moving::Motion;
use super::super::site::{Site, Stage};
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

const DEPTH: f32 = 0.6;
const RING_R: f32 = 1.6;

pub fn build(s: &mut Site) {
    let min = Vec2::splat(-1.2);
    let max = Vec2::splat(1.2);
    s.hole(min, max, DEPTH);

    // Foundation: spoil berm ring outside the hole.
    let k = s.k(Stage::Foundation);
    berm_ring(k, Vec2::ZERO, 1.8, 2.3, 0.35, None);

    // Frame: timber firing platform at the bottom of the hole.
    let k = s.k(Stage::Frame);
    k.mat(ids::PLANKS).block(Vec3::new(-1.2, -1.2, -DEPTH), Vec3::new(1.2, 1.2, -DEPTH + 0.1));

    // Walls: sandbag ring: two full courses, then a capped course with
    // the forward embrasure gap facing -Y.
    let mut r = kit::rng(s.p.seed, 0x4D47);
    let k = s.k(Stage::Walls);
    bag_ring(k, Vec2::ZERO, RING_R, 0.0, 2, None, &mut r);
    bag_ring(k, Vec2::ZERO, RING_R, 0.3, 1, Some((3.0 * FRAC_PI_2, 0.5)), &mut r);

    // Roof: static pintle post, ammo box, and the turning gun part.
    let k = s.k(Stage::Roof);
    k.mat(sid::IRON).block(Vec3::new(-0.08, -0.08, -DEPTH), Vec3::new(0.08, 0.08, 0.45));
    k.mat(ids::PAINT_DARK).block(Vec3::new(-0.3, 0.4, -0.5), Vec3::new(0.0, 0.7, -0.2));
    s.part("gun", Motion::Turn, Vec3::new(0.0, 0.0, 0.55), Vec3::Z, Some((-60.0, 60.0)), |k| {
        k.mat(ids::PAINT_DARK).block(Vec3::new(-0.15, -0.5, 0.44), Vec3::new(0.15, 0.0, 0.66));
        k.mat(sid::IRON).beam(Vec3::new(0.0, -0.1, 0.55), Vec3::new(0.0, -1.3, 0.55), 0.05, 0.05);
        k.mat(ids::PAINT_DARK).block(Vec3::new(-0.3, -0.65, 0.42), Vec3::new(0.3, -0.45, 0.7));
    });

    // Team: pennant on a stick at the back corner.
    let t = s.k(Stage::Team);
    t.mat(ids::PLANKS).block(Vec3::new(1.5, 1.5, 0.0), Vec3::new(1.55, 1.55, 1.2));
    t.mat(ids::TEAM).block(Vec3::new(1.55, 1.5, 0.9), Vec3::new(1.95, 1.52, 1.2));
}
