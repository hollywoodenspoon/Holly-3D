//! Sandbag Wall (field): a straight wall of staggered sandbag courses,
//! two bags deep, with short returns at both ends and a firing gap.

use super::super::fparts::{bag_line, berm, BAG};
use super::super::ids;
use super::super::site::{Site, Stage};
use crate::generators::kit;
use bevy::math::{Vec2, Vec3};

const COURSES: u32 = 7;

pub fn build(s: &mut Site) {
    let (hx, hy) = (s.hx, s.hy);
    let mut r = kit::rng(s.p.seed, 0x5A1D);
    let y = hy * 0.2;
    // Foundation: a shallow scrape and a spoil heap behind the line.
    berm(s.k(Stage::Foundation), Vec2::new(-hx * 0.6, hy * 0.7), Vec2::new(hx * 0.6, hy * 0.7), 0.9, 0.25);
    let k = s.k(Stage::Walls);
    let (a, b) = (Vec2::new(-hx + 0.4, y), Vec2::new(hx - 0.4, y));
    bag_line(k, a, b, 0.0, COURSES, true, &mut r);
    for x in [a.x, b.x] {
        bag_line(k, Vec2::new(x, y + 0.4), Vec2::new(x, y + 1.3), 0.0, COURSES - 2, false, &mut r);
    }
    // Roof: a capping course with a firing gap in the middle.
    let top = BAG.z * COURSES as f32;
    let k = s.k(Stage::Roof);
    bag_line(k, a, Vec2::new(-0.5, y), top, 1, true, &mut r);
    bag_line(k, Vec2::new(0.5, y), b, top, 1, true, &mut r);
    // Team: a painted marker board on a stake at the end.
    let t = s.k(Stage::Team);
    t.mat(ids::PLANKS).block(Vec3::new(b.x + 0.1, y - 0.05, 0.0), Vec3::new(b.x + 0.16, y + 0.05, 1.5));
    t.mat(ids::TEAM).block(Vec3::new(b.x + 0.16, y - 0.25, 1.1), Vec3::new(b.x + 0.2, y + 0.25, 1.45));
}
