//! Razor wire: a triple concertina coil obstacle with screw pickets,
//! a trampled earth strip, hanging warning plates and a team sign.

use super::super::fparts::{berm, coil, picket};
use super::super::ids;
use super::super::site::{Site, Stage};
use bevy::math::{Vec2, Vec3};

pub fn build(s: &mut Site) {
    let (hx, _hy) = (s.hx, s.hy);
    let a = Vec2::new(-hx + 0.5, 0.0);
    let b = Vec2::new(hx - 0.5, 0.0);

    // Foundation: trampled earth strip under the coils.
    let k = s.k(Stage::Foundation);
    berm(k, a + Vec2::new(0.0, 0.0), b + Vec2::new(0.0, 0.0), 1.0, 0.08);

    // Frame: screw pickets on both sides every ~2 m.
    let k = s.k(Stage::Frame);
    for x in [-3.0_f32, -1.0, 1.0, 3.0] {
        picket(k, Vec2::new(x, -0.7), 1.2);
        picket(k, Vec2::new(x, 0.7), 1.2);
    }

    // Walls: two bottom coils side by side.
    let k = s.k(Stage::Walls);
    coil(k, a + Vec2::new(0.0, -0.4), b + Vec2::new(0.0, -0.4), 0.45, 0.45);
    coil(k, a + Vec2::new(0.0, 0.4), b + Vec2::new(0.0, 0.4), 0.45, 0.45);

    // Roof: top coil and hanging hazard warning plates.
    let k = s.k(Stage::Roof);
    coil(k, a, b, 0.45, 0.9);
    for x in [-2.0_f32, -1.0, 0.0, 1.0, 2.0] {
        k.mat(ids::HAZARD).block(Vec3::new(x - 0.1, -0.04, 0.85), Vec3::new(x + 0.1, 0.04, 1.1));
    }

    // Team: small warning sign on a post at the end.
    let t = s.k(Stage::Team);
    t.mat(ids::PLANKS).block(Vec3::new(b.x + 0.05, -0.05, 0.0), Vec3::new(b.x + 0.11, 0.05, 1.0));
    t.mat(ids::TEAM).block(Vec3::new(b.x + 0.11, -0.25, 0.7), Vec3::new(b.x + 0.15, 0.25, 0.95));
}
