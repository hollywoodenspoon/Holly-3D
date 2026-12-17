//! Base gate: a concrete perimeter wall with a sliding steel gate, razor
//! wire on outriggers, and concrete pillars flanking the opening.

use super::super::fparts::coil;
use super::super::ids;
use super::super::moving::Motion;
use super::super::site::{Site, Stage};
use crate::generators::kit::ids as sid;
use bevy::math::{Vec2, Vec3};

const WALL_H: f32 = 2.8;
const GATE_H: f32 = 2.6;
const GATE_W: f32 = 4.4;
const GAP: f32 = 2.2;
const END: f32 = 6.0;

pub fn build(s: &mut Site) {
    let wall_thick = 0.3;

    // Foundation: strip footing along the wall line and an IRON rail
    // track across the gate opening.
    let k = s.k(Stage::Foundation);
    k.mat(ids::CONCRETE).block(Vec3::new(-END, -wall_thick / 2.0 - 0.2, 0.0), Vec3::new(END, wall_thick / 2.0 + 0.2, 0.2));
    k.mat(sid::IRON).block(Vec3::new(-GAP, -0.4, 0.0), Vec3::new(GAP, -0.3, 0.05));

    // Frame: concrete pillars at the gate opening.
    let k = s.k(Stage::Frame);
    for x in [-GAP, GAP] {
        k.mat(ids::CONCRETE).block(Vec3::new(x - 0.3, -0.3, 0.0), Vec3::new(x + 0.3, 0.3, WALL_H));
    }

    // Walls: concrete panels from ends to pillars.
    let k = s.k(Stage::Walls);
    k.mat(ids::CONCRETE);
    k.block(Vec3::new(-END, -wall_thick / 2.0, 0.0), Vec3::new(-GAP, wall_thick / 2.0, WALL_H));
    k.block(Vec3::new(GAP, -wall_thick / 2.0, 0.0), Vec3::new(END, wall_thick / 2.0, WALL_H));

    // Roof: outrigger brackets, coils, sliding gate, lamps.
    let em = s.p.emissive;
    let k = s.k(Stage::Roof);
    for x in [-5.0, -4.0, -3.0, 3.0, 4.0, 5.0] {
        let side = if x < 0.0 { -0.2 } else { 0.2 };
        k.mat(sid::IRON).block(Vec3::new(x - 0.05, side - 0.05, WALL_H - 0.1), Vec3::new(x + 0.05, side + 0.05, WALL_H + 0.2));
    }
    coil(k, Vec2::new(-END, 0.0), Vec2::new(-GAP, 0.0), 0.25, WALL_H + 0.1);
    coil(k, Vec2::new(GAP, 0.0), Vec2::new(END, 0.0), 0.25, WALL_H + 0.1);

    s.part("gate", Motion::Slide, Vec3::new(0.0, -0.3, 0.0), Vec3::X, Some((0.0, 4.2)), |k| {
        k.mat(sid::IRON);
        k.beam(Vec3::new(-GATE_W / 2.0, -0.3, 0.0), Vec3::new(GATE_W / 2.0, -0.3, 0.0), 0.08, 0.08);
        k.beam(Vec3::new(-GATE_W / 2.0, -0.3, GATE_H), Vec3::new(GATE_W / 2.0, -0.3, GATE_H), 0.08, 0.08);
        for sx in [-GATE_W / 2.0, GATE_W / 2.0] {
            k.beam(Vec3::new(sx, -0.3, 0.0), Vec3::new(sx, -0.3, GATE_H), 0.08, 0.08);
        }
        for i in 1..=3 {
            let x = -GATE_W / 2.0 + GATE_W * i as f32 / 4.0;
            k.beam(Vec3::new(x, -0.3, 0.2), Vec3::new(x, -0.3, GATE_H - 0.2), 0.05, 0.05);
        }
        k.mat(ids::PAINT_DARK).block(Vec3::new(-GATE_W / 2.0 + 0.15, -0.32, 0.0), Vec3::new(GATE_W / 2.0 - 0.15, -0.28, 0.8));
    });

    let k = s.k(Stage::Roof);
    for x in [-GAP, GAP] {
        k.mat(if em { sid::LIT } else { sid::GLASS }).block(Vec3::new(x - 0.12, -0.12, WALL_H), Vec3::new(x + 0.12, 0.12, WALL_H + 0.25));
    }

    // Team: plates on both pillars.
    let t = s.k(Stage::Team);
    for x in [-GAP, GAP] {
        t.mat(ids::TEAM).block(Vec3::new(x - 0.2, -0.05, 1.0), Vec3::new(x + 0.2, 0.05, 1.4));
    }
}
