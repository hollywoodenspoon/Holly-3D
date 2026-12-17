//! Vehicle revetment: a U-shaped earth bay with sandbag-faced inner walls,
//! a gravel floor, timber kerbs, and a camouflage net roof on poles.

use super::super::fparts::{bag_line, berm, net};
use super::super::ids;
use super::super::site::{Site, Stage};
use crate::generators::kit;
use bevy::math::{Vec2, Vec3};

pub fn build(s: &mut Site) {
    let side_x = 3.0;
    let w = 1.8;
    let y0 = -4.0;
    let y1 = 4.2;
    let back_w = 1.5;
    let berm_h = 2.0;
    let inner = side_x - w * 0.5;

    // Foundation: earth berms: left, right, back.
    let k = s.k(Stage::Foundation);
    berm(k, Vec2::new(-side_x, y0), Vec2::new(-side_x, y1), w, berm_h);
    berm(k, Vec2::new(side_x, y0), Vec2::new(side_x, y1), w, berm_h);
    berm(k, Vec2::new(-side_x, y1), Vec2::new(side_x, y1), back_w, berm_h);

    // Frame: sandbag-faced inner walls along each side.
    let mut r = kit::rng(s.p.seed, 0x2E98);
    let k = s.k(Stage::Frame);
    bag_line(k, Vec2::new(-inner, y0), Vec2::new(-inner, y1), 0.0, 4, false, &mut r);
    bag_line(k, Vec2::new(inner, y0), Vec2::new(inner, y1), 0.0, 4, false, &mut r);

    // Walls: gravel floor slab and timber kerbs.
    let k = s.k(Stage::Walls);
    k.mat(ids::CONCRETE).block(Vec3::new(-inner, y0, 0.0), Vec3::new(inner, y1, 0.05));
    k.mat(ids::PLANKS).block(Vec3::new(-inner, y0, 0.0), Vec3::new(-inner + 0.15, y1, 0.2));
    k.mat(ids::PLANKS).block(Vec3::new(inner - 0.15, y0, 0.0), Vec3::new(inner, y1, 0.15));

    // Roof: camouflage net over the bay on poles.
    let k = s.k(Stage::Roof);
    net(k, Vec2::new(-inner, y0 + 0.3), Vec2::new(inner, y1 - 0.3), 2.4, &mut r);

    // Team: marker board on the front of the left berm.
    let t = s.k(Stage::Team);
    t.mat(ids::PLANKS).block(Vec3::new(-side_x - 0.9, y0 - 0.5, 0.0), Vec3::new(-side_x - 0.8, y0 - 0.4, 1.5));
    t.mat(ids::TEAM).block(Vec3::new(-side_x - 0.82, y0 - 0.45, 0.8), Vec3::new(-side_x - 0.68, y0 - 0.38, 1.3));
}
