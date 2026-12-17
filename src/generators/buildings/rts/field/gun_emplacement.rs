//! Field-gun emplacement: an earth and sandbag parapet round a concrete
//! gun pad, with a limited-traverse towed gun and ammo racks.

use super::super::fparts::{bag_ring, berm_ring};
use super::super::ids;
use super::super::moving::Motion;
use super::super::site::{Site, Stage};
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Mat4, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

const GAP: (f32, f32) = (FRAC_PI_2, 1.2);
const PAD_R: f32 = 2.6;
const PAD_H: f32 = 0.2;

pub fn build(s: &mut Site) {
    let mut rng = kit::rng(s.p.seed, 0x6A13);

    // Foundation: the earth berm ring.
    berm_ring(s.k(Stage::Foundation), Vec2::ZERO, 2.8, 3.8, 1.0, Some(GAP));

    // Frame: the concrete gun pad.
    {
        let k = s.k(Stage::Frame);
        k.mat(ids::CONCRETE).frustum(
            Vec3::new(0.0, 0.0, 0.0),
            PAD_R,
            PAD_R,
            PAD_H,
            24,
            true,
        );
    }

    // Walls: the inner sandbag ring on top of the berm's inner edge.
    {
        let k = s.k(Stage::Walls);
        bag_ring(k, Vec2::ZERO, 2.7, 1.0, 2, Some(GAP), &mut rng);
    }

    // Roof: the moving gun part and ammo racks inside the parapet.
    let pivot = Vec3::new(0.0, 0.0, PAD_H);
    s.part("turret", Motion::Turn, pivot, Vec3::Z, Some((-90.0, 90.0)), |k| {
        k.mat(sid::IRON).frustum(Vec3::new(0.0, 0.0, PAD_H), 0.7, 0.7, 0.15, 16, true);

        // Gun shield: central plate plus two angled side plates.
        k.mat(ids::PAINT);
        k.block(
            Vec3::new(-0.7, -0.2, PAD_H + 0.15),
            Vec3::new(0.7, 0.2, PAD_H + 1.1),
        );
        for sx in [-0.7f32, 0.7] {
            k.at(
                Mat4::from_translation(Vec3::new(sx, 0.0, PAD_H + 0.15))
                    * Mat4::from_rotation_z(sx.signum() * 0.4),
                |k| {
                    k.block(Vec3::new(-0.1, 0.0, 0.0), Vec3::new(0.1, 0.35, 0.9));
                },
            );
        }

        // Cradle.
        k.mat(ids::PAINT).block(
            Vec3::new(-0.25, -0.25, PAD_H + 0.7),
            Vec3::new(0.25, 0.25, PAD_H + 1.0),
        );

        // Barrel pointing -Y with slight elevation.
        let elev = 0.17_f32;
        let dir = Vec3::new(0.0, -elev.cos(), elev.sin());
        let start = Vec3::new(0.0, 0.0, PAD_H + 0.85);
        let end = start + dir * 4.5;
        k.mat(sid::IRON).tube(start, end, 0.16, 8);
        k.mat(sid::IRON).tube(end, end + dir * 0.4, 0.24, 8);

        // Trails/spades behind (+Y).
        let trail_dir = Vec3::new(0.0, 1.0, -0.2);
        let trail_start1 = Vec3::new(-0.35, 0.0, PAD_H + 0.15);
        let trail_start2 = Vec3::new(0.35, 0.0, PAD_H + 0.15);
        k.mat(ids::PAINT_DARK)
            .beam(trail_start1, trail_start1 + trail_dir * 2.0, 0.12, 0.12);
        k.beam(trail_start2, trail_start2 + trail_dir * 2.0, 0.12, 0.12);
    });

    // Ammo racks with shells along the inside of the parapet.
    {
        let k = s.k(Stage::Roof);
        for (x, y) in [
            (0.8, 1.8),
            (-0.8, 1.8),
            (1.8, 0.5),
            (-1.8, 0.5),
        ] {
            let centre = Vec3::new(x, y, 0.5);
            k.mat(ids::PAINT_DARK).block(
                centre - Vec3::new(0.5, 0.3, 0.0),
                centre + Vec3::new(0.5, 0.3, 0.4),
            );
            for i in 0..3 {
                let sx = x + (i as f32 - 1.0) * 0.28;
                k.mat(sid::IRON).frustum(Vec3::new(sx, y, 0.7), 0.08, 0.05, 0.5, 6, true);
            }
        }
    }

    // Team: a marker post at the parapet entrance (rear gap).
    let t = s.k(Stage::Team);
    t.mat(ids::PLANKS).block(
        Vec3::new(0.0, 2.9, 0.0),
        Vec3::new(0.08, 3.0, 1.6),
    );
    t.mat(ids::TEAM).block(
        Vec3::new(0.08, 2.9, 1.2),
        Vec3::new(0.3, 2.95, 1.5),
    );
}
