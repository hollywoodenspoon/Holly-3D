//! Anti-aircraft gun pit: a sandbagged pit with timber revetment, a
//! twin-barrelled AA gun on a pivot, and ammo boxes on the floor.

use super::super::fparts::{bag_ring, berm_ring};
use super::super::ids;
use super::super::moving::Motion;
use super::super::site::{Site, Stage};
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

const DEPTH: f32 = 1.2;
const GAP: (f32, f32) = (FRAC_PI_2, 1.0);
const PIT_HALF: f32 = 2.0;

pub fn build(s: &mut Site) {
    let mut rng = kit::rng(s.p.seed, 0xAA11);
    let (min, max) = (Vec2::new(-PIT_HALF, -PIT_HALF), Vec2::new(PIT_HALF, PIT_HALF));
    s.hole(min, max, DEPTH);

    // Foundation: earth berm ring around the rim.
    berm_ring(s.k(Stage::Foundation), Vec2::ZERO, 2.5, 3.3, 0.8, Some(GAP));

    // Frame: timber revetment on the pit walls.
    {
        let k = s.k(Stage::Frame);
        k.mat(ids::PLANKS);
        // front wall
        k.block(
            Vec3::new(-PIT_HALF, -PIT_HALF, -DEPTH),
            Vec3::new(PIT_HALF, -PIT_HALF + 0.1, 0.0),
        );
        // back wall
        k.block(
            Vec3::new(-PIT_HALF, PIT_HALF - 0.1, -DEPTH),
            Vec3::new(PIT_HALF, PIT_HALF, 0.0),
        );
        // left wall
        k.block(
            Vec3::new(-PIT_HALF, -PIT_HALF, -DEPTH),
            Vec3::new(-PIT_HALF + 0.1, PIT_HALF, 0.0),
        );
        // right wall
        k.block(
            Vec3::new(PIT_HALF - 0.1, -PIT_HALF, -DEPTH),
            Vec3::new(PIT_HALF, PIT_HALF, 0.0),
        );
    }

    // Walls: sandbag ring around the rim, three courses high.
    {
        let k = s.k(Stage::Walls);
        bag_ring(k, Vec2::ZERO, 2.4, 0.0, 3, Some(GAP), &mut rng);
    }

    // Roof: ammo boxes and the moving AA gun.
    {
        let k = s.k(Stage::Roof);
        for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (0.5, -1.2)] {
            k.mat(ids::PAINT_DARK).block(
                Vec3::new(x - 0.4, y - 0.3, -DEPTH),
                Vec3::new(x + 0.4, y + 0.3, -DEPTH + 0.5),
            );
        }
    }

    let pivot = Vec3::new(0.0, 0.0, -DEPTH + 0.3);
    s.part("gun", Motion::Turn, pivot, Vec3::Z, None, |k| {
        let base_z = -DEPTH;
        let top_z = -DEPTH + 0.3;

        // Round base.
        k.mat(sid::IRON).frustum(Vec3::new(0.0, 0.0, base_z), 0.7, 0.7, 0.3, 14, true);

        // Seat and sight frame.
        k.mat(sid::IRON);
        k.beam(
            Vec3::new(-0.3, 0.1, top_z),
            Vec3::new(-0.5, 0.3, top_z + 0.6),
            0.08,
            0.08,
        );
        k.beam(
            Vec3::new(0.3, 0.1, top_z),
            Vec3::new(0.5, 0.3, top_z + 0.6),
            0.08,
            0.08,
        );
        k.beam(
            Vec3::new(-0.5, 0.3, top_z + 0.6),
            Vec3::new(0.5, 0.3, top_z + 0.6),
            0.06,
            0.06,
        );

        // Central cradle.
        k.mat(ids::PAINT).block(
            Vec3::new(-0.25, -0.15, top_z + 0.25),
            Vec3::new(0.25, 0.15, top_z + 0.65),
        );

        // Twin barrels, elevated 55° toward -Y.
        let elev = 55.0_f32.to_radians();
        let dir = Vec3::new(0.0, -elev.cos(), elev.sin());
        let barrel_len = 2.5;
        for sx in [-0.15f32, 0.15] {
            let start = Vec3::new(sx, 0.0, top_z + 0.35);
            k.mat(sid::IRON).tube(start, start + dir * barrel_len, 0.08, 8);
        }
    });

    // Team: pennant on a pole at the rear gap.
    let t = s.k(Stage::Team);
    t.mat(ids::PLANKS).block(
        Vec3::new(0.0, 2.9, 0.0),
        Vec3::new(0.08, 3.0, 1.4),
    );
    t.mat(ids::TEAM).block(
        Vec3::new(0.08, 2.88, 1.05),
        Vec3::new(0.35, 2.92, 1.35),
    );
}
