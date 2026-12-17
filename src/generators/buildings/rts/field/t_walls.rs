//! T-walls: five precast concrete inverted-T sections standing in a row,
//! each with a footing, lifting eyes, hazard trim and a team rectangle.

use super::super::ids;
use super::super::site::{Site, Stage};
use crate::generators::kit::ids as sid;
use bevy::math::{Vec2, Vec3};

pub fn build(s: &mut Site) {
    const SLAB_W: f32 = 1.2;
    const SLAB_D: f32 = 0.3;
    const SLAB_H: f32 = 3.6;
    const FOOT_D: f32 = 1.2;
    const FOOT_H: f32 = 0.4;
    const GAP: f32 = 0.05;
    const N: usize = 5;

    let total_w = N as f32 * SLAB_W + (N - 1) as f32 * GAP;
    let start_x = -total_w * 0.5;

    // Foundation: gravel bed under the whole row.
    let k = s.k(Stage::Foundation);
    k.mat(ids::CONCRETE).block(Vec3::new(-3.3, -0.7, 0.0), Vec3::new(3.3, 0.7, 0.05));

    // Frame: concrete footings.
    let k = s.k(Stage::Frame);
    for i in 0..N {
        let x0 = start_x + i as f32 * (SLAB_W + GAP);
        let x1 = x0 + SLAB_W;
        k.mat(ids::CONCRETE).block(Vec3::new(x0, -FOOT_D * 0.5, 0.0), Vec3::new(x1, FOOT_D * 0.5, FOOT_H));
    }

    // Walls: vertical slabs.
    let k = s.k(Stage::Walls);
    for i in 0..N {
        let x0 = start_x + i as f32 * (SLAB_W + GAP);
        let x1 = x0 + SLAB_W;
        k.mat(ids::CONCRETE).block(Vec3::new(x0, -SLAB_D * 0.5, FOOT_H), Vec3::new(x1, SLAB_D * 0.5, FOOT_H + SLAB_H - 0.1));
        // A chamfered top edge, and the cast fillet where slab meets footing.
        let cap = [Vec2::new(x0, -SLAB_D * 0.5), Vec2::new(x1, -SLAB_D * 0.5), Vec2::new(x1, -0.08), Vec2::new(x0, -0.08)];
        k.prism(&cap, FOOT_H + SLAB_H - 0.1, 0.1, true, false);
        let back = [Vec2::new(x0, -0.08), Vec2::new(x1, -0.08), Vec2::new(x1, SLAB_D * 0.5), Vec2::new(x0, SLAB_D * 0.5)];
        k.prism(&back, FOOT_H + SLAB_H - 0.1, 0.06, true, false);
        k.block(Vec3::new(x0, -SLAB_D * 0.5 - 0.12, FOOT_H), Vec3::new(x1, -SLAB_D * 0.5, FOOT_H + 0.12));
        k.block(Vec3::new(x0, SLAB_D * 0.5, FOOT_H), Vec3::new(x1, SLAB_D * 0.5 + 0.12, FOOT_H + 0.12));
    }

    // Roof: lifting eyes on top of every slab; hazard band on end slabs.
    let k = s.k(Stage::Roof);
    for i in 0..N {
        let x0 = start_x + i as f32 * (SLAB_W + GAP);
        let x1 = x0 + SLAB_W;
        for x in [x0 + 0.15, x1 - 0.15] {
            // A lifting eye: two legs and a bar across.
            let z = FOOT_H + SLAB_H - 0.04;
            k.mat(sid::IRON).block(Vec3::new(x - 0.07, -0.02, z), Vec3::new(x - 0.04, 0.02, z + 0.16));
            k.block(Vec3::new(x + 0.04, -0.02, z), Vec3::new(x + 0.07, 0.02, z + 0.16));
            k.block(Vec3::new(x - 0.07, -0.02, z + 0.13), Vec3::new(x + 0.07, 0.02, z + 0.17));
        }
        if i == 0 || i == N - 1 {
            k.mat(ids::HAZARD).block(Vec3::new(x0, -SLAB_D * 0.5 - 0.02, 0.6), Vec3::new(x1, -SLAB_D * 0.5 + 0.02, 1.0));
        }
    }

    // Team: painted rectangle on the front face of the middle slab.
    let mid = N / 2;
    let x0 = start_x + mid as f32 * (SLAB_W + GAP);
    let x1 = x0 + SLAB_W;
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(Vec3::new(x0, -SLAB_D * 0.5 - 0.03, 1.5), Vec3::new(x1, -SLAB_D * 0.5 + 0.01, 1.85));

}
