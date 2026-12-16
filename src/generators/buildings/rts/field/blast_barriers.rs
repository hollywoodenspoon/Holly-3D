//! Blast barriers: a line of mesh-and-canvas cubes with a stacked middle
//! layer, a low spoil berm, end pickets and a stencilled team plate.

use super::super::fparts::{barrier_cube, berm, picket};
use super::super::ids;
use super::super::site::{Site, Stage};
use bevy::math::{Vec2, Vec3};

pub fn build(s: &mut Site) {
    // Foundation: levelled spoil strip and a small earth heap at one end.
    let k = s.k(Stage::Foundation);
    berm(k, Vec2::new(-3.8, 0.0), Vec2::new(3.8, 0.0), 1.4, 0.15);
    k.mat(ids::EARTH).frustum(Vec3::new(3.5, 0.5, 0.0), 0.5, 0.3, 0.4, 8, true);

    // Frame: screw pickets at both ends of the barrier line.
    let k = s.k(Stage::Frame);
    picket(k, Vec2::new(-3.4, 0.0), 1.2);
    picket(k, Vec2::new(3.4, 0.0), 1.2);

    // Walls: six lower cubes side by side along X.
    let k = s.k(Stage::Walls);
    for i in 0..6 {
        let x = -3.3 + i as f32 * 1.1;
        barrier_cube(k, Vec3::new(x, -0.55, 0.0), Vec3::new(x + 1.1, 0.55, 1.4));
    }

    // Roof: three cubes stacked on the middle of the lower layer.
    let k = s.k(Stage::Roof);
    for i in 2..5 {
        let x = -3.3 + i as f32 * 1.1;
        barrier_cube(k, Vec3::new(x, -0.55, 1.4), Vec3::new(x + 1.1, 0.55, 2.8));
    }

    // Team: stencil block on the front face of the first cube.
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(Vec3::new(-3.2, -0.58, 0.5), Vec3::new(-2.3, -0.54, 0.8));
}
