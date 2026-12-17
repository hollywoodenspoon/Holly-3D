//! Guard tower: a four-legged timber watch tower with cross-bracing, a
//! sandbag parapet platform and a sloped corrugated roof.

use super::super::fparts::bag_line;
use super::super::ids;
use super::super::parts::ladder;
use super::super::site::{Site, Stage};
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Vec2, Vec3};

const PLATFORM_Z: f32 = 6.0;
const BASE_HALF: f32 = 1.8;
const TOP_HALF: f32 = 1.3;
const ROOF_EAVE_Z: f32 = 7.6;
const ROOF_PEAK_Z: f32 = 8.6;

pub fn build(s: &mut Site) {
    let mut rng = kit::rng(s.p.seed, 0x6A11);

    // Foundation: four concrete footing blocks under the legs.
    {
        let k = s.k(Stage::Foundation);
        k.mat(ids::CONCRETE);
        for x in [-BASE_HALF, BASE_HALF] {
            for y in [-BASE_HALF, BASE_HALF] {
                k.block(Vec3::new(x - 0.35, y - 0.35, 0.0), Vec3::new(x + 0.35, y + 0.35, 0.25));
            }
        }
    }

    // Frame: splayed timber legs and diagonal cross-bracing on each side.
    {
        let k = s.k(Stage::Frame);
        k.mat(ids::PLANKS);
        let legs = [
            Vec2::new(-BASE_HALF, -BASE_HALF),
            Vec2::new(BASE_HALF, -BASE_HALF),
            Vec2::new(BASE_HALF, BASE_HALF),
            Vec2::new(-BASE_HALF, BASE_HALF),
        ];
        let tops = [
            Vec2::new(-TOP_HALF, -TOP_HALF),
            Vec2::new(TOP_HALF, -TOP_HALF),
            Vec2::new(TOP_HALF, TOP_HALF),
            Vec2::new(-TOP_HALF, TOP_HALF),
        ];

        for (i, &base_i) in legs.iter().enumerate() {
            let top_i = tops[i];
            k.beam(base_i.extend(0.0), top_i.extend(PLATFORM_Z), 0.28, 0.28);
            let j = (i + 1) % 4;
            let base_j = legs[j];
            let top_j = tops[j];
            for z0 in [1.5f32, 4.2] {
                let z1 = z0 + 1.8;
                let a = leg_point(base_i, top_i, z0);
                let b = leg_point(base_j, top_j, z1);
                let c = leg_point(base_j, top_j, z0);
                let d = leg_point(base_i, top_i, z1);
                k.beam(a, b, 0.14, 0.14);
                k.beam(c, d, 0.14, 0.14);
            }
        }
    }

    // Walls: planked platform floor and a ladder up the front side.
    {
        let k = s.k(Stage::Walls);
        k.mat(ids::PLANKS).block(
            Vec3::new(-1.4, -1.4, PLATFORM_Z - 0.15),
            Vec3::new(1.4, 1.4, PLATFORM_Z),
        );
        ladder(k, Vec2::new(-0.5, -1.4), 0.0, PLATFORM_Z, 0.55, true);
    }

    // Roof: sandbag parapet, corner posts, sloped roof and a lamp.
    {
        let lamp = if s.p.emissive { sid::LIT } else { sid::GLASS };
        let k = s.k(Stage::Roof);
        for (a, b) in [
            (Vec2::new(-1.4, -1.4), Vec2::new(1.4, -1.4)),
            (Vec2::new(1.4, -1.4), Vec2::new(1.4, 1.4)),
            (Vec2::new(1.4, 1.4), Vec2::new(-1.4, 1.4)),
            (Vec2::new(-1.4, 1.4), Vec2::new(-1.4, -1.4)),
        ] {
            bag_line(k, a, b, PLATFORM_Z, 2, false, &mut rng);
        }

        k.mat(ids::PLANKS);
        let half = 0.08;
        for corner in [
            Vec2::new(-TOP_HALF, -TOP_HALF),
            Vec2::new(TOP_HALF, -TOP_HALF),
            Vec2::new(TOP_HALF, TOP_HALF),
            Vec2::new(-TOP_HALF, TOP_HALF),
        ] {
            k.block(
                corner.extend(PLATFORM_Z) - Vec3::new(half, half, 0.0),
                corner.extend(ROOF_EAVE_Z) + Vec3::new(half, half, 0.0),
            );
        }

        k.mat(ids::PAINT_DARK);
        let roof_base = [
            Vec3::new(-1.5, -1.5, ROOF_EAVE_Z),
            Vec3::new(1.5, -1.5, ROOF_EAVE_Z),
            Vec3::new(1.5, 1.5, ROOF_EAVE_Z),
            Vec3::new(-1.5, 1.5, ROOF_EAVE_Z),
        ];
        let peak = Vec3::new(0.0, 0.0, ROOF_PEAK_Z);
        for i in 0..4 {
            let j = (i + 1) % 4;
            k.poly(&[roof_base[i], roof_base[j], peak]);
        }

        let lamp_z = ROOF_EAVE_Z - 0.8;
        k.mat(lamp)
            .block(Vec3::new(-0.2, -0.2, lamp_z), Vec3::new(0.2, 0.2, lamp_z + 0.2));
    }

    // Team: a painted board on the front parapet.
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM).block(
        Vec3::new(-0.5, -1.4, PLATFORM_Z + 0.15),
        Vec3::new(0.5, -1.25, PLATFORM_Z + 0.5),
    );
}

fn leg_point(base: Vec2, top: Vec2, z: f32) -> Vec3 {
    let t = z / PLATFORM_Z;
    base.lerp(top, t).extend(z)
}
