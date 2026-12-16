//! Pillbox: a low hexagonal concrete box with a flat overhanging roof,
//! three front firing slits, a rear doorway, sandbag ring and team band.

use super::super::fparts::bag_ring;
use super::super::ids;
use super::super::site::{Site, Stage};
use crate::generators::kit::{self, ids as sid};
use bevy::math::{Mat4, Quat, Vec2, Vec3};

const R: f32 = 2.3;
const WALL_H: f32 = 2.2;
const WALL_T: f32 = 0.5;
const ROOF_H: f32 = 0.4;
const OVERHANG: f32 = 0.2;

pub fn build(s: &mut Site) {
    let mut rng = kit::rng(s.p.seed, 0x51A7);

    // Outer hexagon vertices at ground level.
    let verts: Vec<Vec2> = (0..6)
        .map(|i| {
            let a = i as f32 * 60.0_f32.to_radians();
            Vec2::new(a.cos(), a.sin()) * R
        })
        .collect();

    // Foundation: footing slab slightly larger than the walls.
    let k = s.k(Stage::Foundation);
    let foot_rad = R + 0.3;
    let foot_verts: Vec<Vec2> = verts.iter().map(|v| *v * (foot_rad / R)).collect();
    k.mat(ids::CONCRETE).prism(&foot_verts, 0.0, 0.3, true, false);

    // Frame: timber shuttering stubs at each outer vertex.
    let k = s.k(Stage::Frame);
    for v in &verts {
        k.mat(ids::PLANKS).block(Vec3::new(v.x - 0.06, v.y - 0.06, 0.0), Vec3::new(v.x + 0.06, v.y + 0.06, 0.6));
    }

    // Walls: six concrete wall segments with thickness WALL_T.
    let k = s.k(Stage::Walls);
    for i in 0..6 {
        let j = (i + 1) % 6;
        let a0 = i as f32 * 60.0_f32.to_radians();
        let a1 = j as f32 * 60.0_f32.to_radians();
        let mid = (a0 + a1) * 0.5;
        let normal = Vec2::new(mid.cos(), mid.sin());
        let inward = -normal * WALL_T;
        let v0 = verts[i];
        let v1 = verts[j];
        let poly = [v0, v1, v1 + inward, v0 + inward];
        k.mat(ids::CONCRETE).prism(&poly, 0.0, WALL_H, false, true);
    }

    // Roof: flat slab overhanging the walls, then sandbag ring and periscope.
    let k = s.k(Stage::Roof);
    let roof_rad = R + OVERHANG;
    let roof_verts: Vec<Vec2> = verts.iter().map(|v| *v * (roof_rad / R)).collect();
    k.mat(ids::CONCRETE).prism(&roof_verts, WALL_H, ROOF_H, true, false);
    bag_ring(k, Vec2::ZERO, R * 0.8, WALL_H + ROOF_H, 1, None, &mut rng);
    k.mat(sid::IRON).frustum(Vec3::new(0.0, 0.0, WALL_H + ROOF_H), 0.06, 0.06, 0.5, 6, true);

    // Firing slits on the three front-facing walls.
    for i in 0..6 {
        let j = (i + 1) % 6;
        let a0 = i as f32 * 60.0_f32.to_radians();
        let a1 = j as f32 * 60.0_f32.to_radians();
        let mid = (a0 + a1) * 0.5;
        let normal = Vec2::new(mid.cos(), mid.sin());
        if normal.y < 0.0 {
            let centre = (normal * R).extend(1.0);
            place_dark_block(k, centre, normal, Vec2::new(0.45, 0.05), Vec3::new(0.45, 0.05, 0.125));
        }
    }

    // Rear doorway on the +Y side, plus a blast wall in front of it.
    let rear_mid = 90.0_f32.to_radians();
    let rear_normal = Vec2::new(rear_mid.cos(), rear_mid.sin());
    let door_centre = (rear_normal * R).extend(0.75);
    place_dark_block(k, door_centre, rear_normal, Vec2::new(0.45, 0.05), Vec3::new(0.45, 0.05, 0.75));
    let blast_centre = (rear_normal * (R + 0.6)).extend(0.75);
    k.mat(ids::CONCRETE).cuboid(
        blast_centre,
        Vec3::new(0.9, 0.15, 0.75),
        Quat::from_rotation_arc(Vec3::Y, rear_normal.extend(0.0)),
    );

    // Team: band just under the roof edge on the central front side.
    let front_mid = 270.0_f32.to_radians();
    let front_normal = Vec2::new(front_mid.cos(), front_mid.sin());
    let team_centre = (front_normal * R).extend(1.9);
    let t = s.k(Stage::Team);
    t.mat(ids::TEAM);
    t.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, front_normal.extend(0.0)), team_centre), |k| {
        k.cuboid(Vec3::new(0.0, -0.03, 0.0), Vec3::new(0.45, 0.03, 0.15), Quat::IDENTITY);
    });
}

fn place_dark_block(k: &mut kit::Kit, centre: Vec3, normal: Vec2, _plane_half: Vec2, half: Vec3) {
    k.mat(ids::PAINT_DARK);
    k.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, normal.extend(0.0)), centre), |k| {
        k.cuboid(Vec3::new(0.0, -0.05, 0.0), half, Quat::IDENTITY);
    });
}
