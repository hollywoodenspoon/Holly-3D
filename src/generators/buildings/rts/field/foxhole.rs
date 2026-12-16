//! Foxhole: a two-man fighting hole dug 1.4 m into the ground, a spoil
//! berm in front, a sandbag lip round the rim and a firing step inside.

use super::super::fparts::{bag_line, berm};
use super::super::ids;
use super::super::site::{Site, Stage};
use crate::generators::kit;
use bevy::math::{Vec2, Vec3};

const DEPTH: f32 = 1.4;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    let mut r = kit::rng(s.p.seed, 0xF0C5);
    let (min, max) = (Vec2::new(-hx * 0.5, -hy * 0.3), Vec2::new(hx * 0.5, hy * 0.3));
    s.hole(min, max, DEPTH);
    // Foundation: spoil thrown forward into a berm, a shovel stuck in it.
    let k = s.k(Stage::Foundation);
    berm(k, Vec2::new(min.x - 0.3, min.y - 0.6), Vec2::new(max.x + 0.3, min.y - 0.6), 0.9, 0.4);
    k.mat(ids::PLANKS).beam(Vec3::new(max.x + 0.5, min.y - 0.6, 0.0), Vec3::new(max.x + 0.6, min.y - 0.5, 1.0), 0.04, 0.04);
    // Frame: plank revetment on the front and back walls, a firing step.
    let k = s.k(Stage::Frame);
    k.mat(ids::PLANKS);
    k.block(Vec3::new(min.x, min.y, -DEPTH), Vec3::new(max.x, min.y + 0.05, -0.05));
    k.block(Vec3::new(min.x, max.y - 0.05, -DEPTH), Vec3::new(max.x, max.y, -0.05));
    k.mat(ids::EARTH).block(Vec3::new(min.x + 0.05, min.y + 0.05, -DEPTH), Vec3::new(max.x - 0.05, min.y + 0.4, -DEPTH + 0.45));
    // Walls: the sandbag lip round the rim, front side two courses.
    let k = s.k(Stage::Walls);
    let e = 0.2;
    bag_line(k, Vec2::new(min.x - e, min.y - e), Vec2::new(max.x + e, min.y - e), 0.0, 2, false, &mut r);
    bag_line(k, Vec2::new(max.x + e, min.y), Vec2::new(max.x + e, max.y + e), 0.0, 1, false, &mut r);
    bag_line(k, Vec2::new(max.x + e, max.y + e), Vec2::new(min.x - e, max.y + e), 0.0, 1, false, &mut r);
    bag_line(k, Vec2::new(min.x - e, max.y), Vec2::new(min.x - e, min.y), 0.0, 1, false, &mut r);
    // Team: a small pennant on a stick at the back corner.
    let t = s.k(Stage::Team);
    t.mat(ids::PLANKS).block(Vec3::new(max.x + 0.4, max.y + 0.4, 0.0), Vec3::new(max.x + 0.45, max.y + 0.45, 1.3));
    t.mat(ids::TEAM).block(Vec3::new(max.x + 0.45, max.y + 0.42, 0.95), Vec3::new(max.x + 0.85, max.y + 0.44, 1.25));
}
