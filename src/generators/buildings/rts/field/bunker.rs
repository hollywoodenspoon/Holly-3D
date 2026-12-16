//! Bunker: a half-buried command post with a stair entrance, sloped earth
//! mound, observation slit, antennas and a camouflage net on the back half.

use super::super::fparts::{berm, net};
use super::super::ids;
use super::super::parts::mast;
use super::super::site::{Site, Stage};
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Vec2, Vec3};

const DEPTH: f32 = 1.6;

pub fn build(s: &mut Site) {
    let mut rng = kit::rng(s.p.seed, 0x8A7C);

    // Dig the main bunker pit and the stair/ramp pit.
    s.hole(Vec2::new(-3.5, -2.0), Vec2::new(3.5, 3.0), DEPTH);
    s.hole(Vec2::new(-0.6, 2.9), Vec2::new(0.6, 4.0), DEPTH);

    // Foundation: spoil berms around the excavation and beside the stair.
    let k = s.k(Stage::Foundation);
    berm(k, Vec2::new(-3.5, -2.2), Vec2::new(3.5, -2.2), 1.0, 0.3);
    berm(k, Vec2::new(-3.7, -2.0), Vec2::new(-3.7, 3.0), 1.0, 0.25);
    berm(k, Vec2::new(3.7, -2.0), Vec2::new(3.7, 3.0), 1.0, 0.25);

    // Frame: plank shuttering inside the pit bottom.
    let k = s.k(Stage::Frame);
    k.mat(ids::PLANKS);
    k.block(Vec3::new(-3.4, -1.9, -DEPTH), Vec3::new(3.4, -1.8, -DEPTH + 0.5));
    k.block(Vec3::new(-3.4, 2.8, -DEPTH), Vec3::new(3.4, 2.9, -DEPTH + 0.5));
    k.block(Vec3::new(-3.4, -2.0, -DEPTH), Vec3::new(-3.3, 3.0, -DEPTH + 0.5));
    k.block(Vec3::new(3.3, -2.0, -DEPTH), Vec3::new(3.4, 3.0, -DEPTH + 0.5));

    // Walls: concrete walls from pit floor up to +1.0; back wall has a gap for the stair.
    let k = s.k(Stage::Walls);
    k.mat(ids::CONCRETE);
    // Front wall.
    k.block(Vec3::new(-3.5, -2.0, -DEPTH), Vec3::new(3.5, -1.5, 1.0));
    // Side walls.
    k.block(Vec3::new(-3.5, -2.0, -DEPTH), Vec3::new(-3.0, 3.0, 1.0));
    k.block(Vec3::new(3.0, -2.0, -DEPTH), Vec3::new(3.5, 3.0, 1.0));
    // Back wall segments leaving central gap.
    k.block(Vec3::new(-3.5, 2.5, -DEPTH), Vec3::new(-0.6, 3.0, 1.0));
    k.block(Vec3::new(0.6, 2.5, -DEPTH), Vec3::new(3.5, 3.0, 1.0));

    // Roof: concrete slab, sloped earth mound, net, steps, slit, masts, vent.
    let k = s.k(Stage::Roof);
    k.mat(ids::CONCRETE).block(Vec3::new(-3.4, -1.9, 1.0), Vec3::new(3.4, 2.9, 1.5));

    // Earth banked against the side and back walls, and a stepped cover
    // over the roof; the front wall with its slit stays exposed.
    k.mat(ids::EARTH);
    berm(k, Vec2::new(-3.5, -1.8), Vec2::new(-3.5, 3.0), 2.4, 1.5);
    berm(k, Vec2::new(3.5, -1.8), Vec2::new(3.5, 3.0), 2.4, 1.5);
    berm(k, Vec2::new(-3.5, 3.0), Vec2::new(-0.7, 3.0), 1.6, 1.5);
    berm(k, Vec2::new(0.7, 3.0), Vec2::new(3.5, 3.0), 1.6, 1.5);
    for (x, y0, y1, z0, z1) in [(3.4_f32, -1.4_f32, 2.9_f32, 1.5_f32, 1.8_f32), (2.6, -0.8, 2.5, 1.8, 2.05), (1.6, -0.1, 1.9, 2.05, 2.25)] {
        k.block(Vec3::new(-x, y0, z0), Vec3::new(x, y1, z1));
    }

    // Camouflage net over the back half.
    net(k, Vec2::new(-3.0, 0.0), Vec2::new(3.0, 3.0), 2.5, &mut rng);

    // Stair steps from ground level down to the bunker floor.
    for i in 0..4 {
        let y0 = 3.5 - i as f32 * 0.25;
        let y1 = y0 + 0.25;
        let z_top = -0.4 * i as f32;
        let z_bot = z_top - 0.4;
        k.mat(ids::CONCRETE).block(Vec3::new(-0.5, y0, z_bot), Vec3::new(0.5, y1, z_top));
    }

    // Front observation slit at ground+0.6.
    k.mat(ids::PAINT_DARK).block(Vec3::new(-0.45, -2.05, 0.5), Vec3::new(0.45, -1.95, 0.75));

    // Two antenna masts emerging from the mound.
    mast(k, Vec2::new(-2.0, 1.0), 3.0);
    mast(k, Vec2::new(2.0, 1.0), 2.5);

    // Ventilation pipe on top of the mound.
    k.mat(sid::IRON).frustum(Vec3::new(0.0, 1.0, 2.25), 0.08, 0.08, 0.6, 6, true);

    // Team: sign board by the stair entrance.
    let t = s.k(Stage::Team);
    t.mat(ids::PLANKS).block(Vec3::new(0.7, 3.8, 0.0), Vec3::new(0.76, 3.86, 1.2));
    t.mat(ids::TEAM).block(Vec3::new(0.76, 3.8, 0.8), Vec3::new(0.96, 3.84, 1.15));
}
