//! Searchlight tower: a steel lattice mast with a railed platform,
//! a ladder, a power box and a turning searchlight on a yoke.

use super::super::ids;
use super::super::moving::Motion;
use super::super::parts::{ladder, lattice};
use super::super::site::{Site, Stage};
use crate::generators::kit::ids as sid;
use bevy::math::{Mat4, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

const TOWER_H: f32 = 7.0;
const BASE_HALF: f32 = 1.5;
const TOP_HALF: f32 = 0.7;
const PLATFORM_Z: f32 = TOWER_H;
const PLATFORM_HALF: f32 = 0.8;

pub fn build(s: &mut Site) {
    let em = s.p.emissive;

    // Foundation: concrete pad and power cable box at the base.
    {
        let k = s.k(Stage::Foundation);
        k.mat(ids::CONCRETE).block(Vec3::new(-1.7, -1.7, 0.0), Vec3::new(1.7, 1.7, 0.2));
        k.mat(ids::PAINT_DARK).block(Vec3::new(0.4, -1.7, 0.2), Vec3::new(0.8, -1.0, 0.75));
    }

    // Frame: steel lattice tower.
    lattice(s.k(Stage::Frame), Vec2::ZERO, 0.2, TOWER_H - 0.2, BASE_HALF, TOP_HALF);

    // Walls: railed platform and ladder.
    {
        let k = s.k(Stage::Walls);
        k.mat(sid::IRON).block(
            Vec3::new(-PLATFORM_HALF, -PLATFORM_HALF, PLATFORM_Z - 0.1),
            Vec3::new(PLATFORM_HALF, PLATFORM_HALF, PLATFORM_Z),
        );
        for x in [-PLATFORM_HALF, PLATFORM_HALF] {
            for y in [-PLATFORM_HALF, PLATFORM_HALF] {
                k.block(
                    Vec3::new(x - 0.04, y - 0.04, PLATFORM_Z),
                    Vec3::new(x + 0.04, y + 0.04, PLATFORM_Z + 0.55),
                );
            }
        }
        for (a, b) in [
            (Vec2::new(-PLATFORM_HALF, -PLATFORM_HALF), Vec2::new(PLATFORM_HALF, -PLATFORM_HALF)),
            (Vec2::new(PLATFORM_HALF, -PLATFORM_HALF), Vec2::new(PLATFORM_HALF, PLATFORM_HALF)),
            (Vec2::new(PLATFORM_HALF, PLATFORM_HALF), Vec2::new(-PLATFORM_HALF, PLATFORM_HALF)),
            (Vec2::new(-PLATFORM_HALF, PLATFORM_HALF), Vec2::new(-PLATFORM_HALF, -PLATFORM_HALF)),
        ] {
            k.beam(
                a.extend(PLATFORM_Z + 0.5),
                b.extend(PLATFORM_Z + 0.5),
                0.06,
                0.06,
            );
        }
        ladder(k, Vec2::new(0.0, -PLATFORM_HALF - 0.15), 0.0, PLATFORM_Z, 0.55, true);
    }

    // Roof: the moving searchlight part.
    let pivot = Vec3::new(0.0, 0.0, PLATFORM_Z + 0.1);
    s.part("light", Motion::Turn, pivot, Vec3::Z, None, move |k| {
        k.mat(ids::PAINT_DARK).frustum(
            Vec3::new(0.0, 0.0, PLATFORM_Z + 0.1),
            0.55,
            0.55,
            0.12,
            16,
            true,
        );
        k.mat(sid::IRON);
        for sx in [-0.3f32, 0.3] {
            k.beam(
                Vec3::new(sx, 0.0, PLATFORM_Z + 0.22),
                Vec3::new(sx, 0.0, PLATFORM_Z + 0.6),
                0.1,
                0.1,
            );
        }
        k.beam(
            Vec3::new(-0.3, 0.0, PLATFORM_Z + 0.6),
            Vec3::new(0.3, 0.0, PLATFORM_Z + 0.6),
            0.08,
            0.08,
        );

        let light_center = Vec3::new(0.0, 0.0, PLATFORM_Z + 0.45);
        k.at(
            Mat4::from_translation(light_center) * Mat4::from_rotation_x(-FRAC_PI_2),
            |k| {
                k.mat(ids::PAINT_DARK).frustum(Vec3::ZERO, 0.38, 0.48, 1.2, 12, true);
                k.mat(if em { sid::LIT } else { sid::GLASS })
                    .frustum(Vec3::new(0.0, 0.0, 1.2), 0.42, 0.42, 0.08, 12, true);
            },
        );
    });

    // Team: a band on the power box.
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(
        Vec3::new(0.42, -1.2, 0.3),
        Vec3::new(0.78, -1.0, 0.7),
    );
}
