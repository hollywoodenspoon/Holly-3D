//! Tank barriers: two staggered rows of concrete dragon's teeth across the
//! back half and a row of steel hedgehogs across the front half.

use super::super::fparts::{hedgehog, tooth};
use super::super::ids;
use super::super::site::{Site, Stage};
use crate::generators::kit;
use rand::Rng;
use bevy::math::{Vec2, Vec3};

pub fn build(s: &mut Site) {
    let mut rng = kit::rng(s.p.seed, 0x7A21);

    // Foundation: strip footings under the two teeth rows.
    let k = s.k(Stage::Foundation);
    k.mat(ids::CONCRETE).block(Vec3::new(-3.5, 0.5, 0.0), Vec3::new(3.5, 1.5, 0.2));
    k.mat(ids::CONCRETE).block(Vec3::new(-3.5, 1.5, 0.0), Vec3::new(3.5, 2.5, 0.2));

    // Frame: first row of teeth (closer to front) at y = 1.0.
    let k = s.k(Stage::Frame);
    let xs: [f32; 5] = [-3.0, -1.5, 0.0, 1.5, 3.0];
    for (i, x) in xs.iter().enumerate() {
        let size = rng.gen_range(0.9..1.3);
        let yaw = rng.gen_range(-0.15..0.15);
        tooth(k, Vec2::new(*x, 1.0 + if i % 2 == 0 { 0.0 } else { 0.1 }), size, yaw);
    }

    // Walls: second row of teeth at y = 2.0.
    let k = s.k(Stage::Walls);
    for (i, x) in xs.iter().enumerate() {
        let size = rng.gen_range(0.9..1.3);
        let yaw = rng.gen_range(-0.15..0.15);
        tooth(k, Vec2::new(*x, 2.0 + if i % 2 == 0 { 0.1 } else { 0.0 }), size, yaw);
    }

    // Roof: row of steel hedgehogs across the front half.
    let k = s.k(Stage::Roof);
    for x in xs {
        let yaw = rng.gen_range(-0.2..0.2);
        hedgehog(k, Vec2::new(x, -1.0), 1.0, yaw);
    }

    // Team: marker stakes at the ends of the two rows.
    let t = s.k(Stage::Team);
    t.mat(ids::PLANKS).block(Vec3::new(-3.5, 1.0 - 0.05, 0.0), Vec3::new(-3.44, 1.0 + 0.05, 1.0));
    t.mat(ids::TEAM).block(Vec3::new(-3.44, 1.0 - 0.12, 0.8), Vec3::new(-3.32, 1.0 + 0.12, 0.95));

    t.mat(ids::PLANKS).block(Vec3::new(3.5, 2.0 - 0.05, 0.0), Vec3::new(3.44, 2.0 + 0.05, 1.0));
    t.mat(ids::TEAM).block(Vec3::new(3.32, 2.0 - 0.12, 0.8), Vec3::new(3.44, 2.0 + 0.12, 0.95));
}
