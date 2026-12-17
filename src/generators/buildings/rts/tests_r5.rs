//! R5 framework: field works stand on the ground with no pad or scaffold,
//! and their holes are cut into the tile (or an earth patch) and deepen as
//! the digging goes on.

use super::super::{BuildingKind, BuildingParams};
use super::{ids, is_field, GroundTile};
use crate::generators::kit::ids as sid;
use crate::mesh::EditablePoly;
use bevy::math::Vec3;

fn make(kind: BuildingKind, progress: f32, ground: GroundTile) -> EditablePoly {
    let mut p = BuildingParams::of(kind);
    p.rts.progress = progress;
    p.rts.ground = ground;
    let m = p.build();
    m.validate().unwrap();
    m
}

fn has(m: &EditablePoly, id: u16) -> bool {
    m.polygons.values().any(|q| q.material_id == id)
}

#[test]
fn field_kinds_start_at_the_sandbag_line() {
    assert!(is_field(BuildingKind::SandbagLine) && is_field(BuildingKind::AaPit));
    assert!(!is_field(BuildingKind::RepairBay));
}

#[test]
fn field_works_have_no_pad_or_scaffold() {
    let half = make(BuildingKind::SandbagLine, 0.5, GroundTile::None);
    assert!(!has(&half, ids::SCAFFOLD) && !has(&half, ids::CONCRETE), "no scaffold or pad");
    let done = make(BuildingKind::SandbagLine, 1.0, GroundTile::None);
    assert!(done.bounds().unwrap().min.z > -0.01, "nothing below ground without holes");
}

#[test]
fn a_hole_gets_an_earth_patch_without_a_tile() {
    let m = make(BuildingKind::Foxhole, 1.0, GroundTile::None);
    assert!(has(&m, sid::LOT), "earth patch");
    assert!((m.bounds().unwrap().min.z + 1.4).abs() < 0.01, "hole floor at -1.4");
}

#[test]
fn holes_deepen_with_the_digging() {
    let z = |t| make(BuildingKind::Foxhole, t, GroundTile::None).bounds().unwrap().min.z;
    assert!((z(0.3) + 0.7).abs() < 0.05, "half dug at 30 %: {}", z(0.3));
    assert!(z(0.3) > z(1.0));
}

#[test]
fn a_hole_cuts_the_ground_tile() {
    let m = make(BuildingKind::Foxhole, 1.0, GroundTile::Grass);
    assert!((m.bounds().unwrap().min.z + 1.4).abs() < 0.01);
    for q in m.polygons.values().filter(|q| q.material_id == ids::GRASS) {
        let c = q.corners.iter().map(|k| m.vertices[k.vertex_id].position).sum::<Vec3>() / q.corners.len() as f32;
        assert!(!(c.x.abs() < 0.65 && c.y.abs() < 0.35), "grass over the hole at {c}");
    }
}

fn damaged(kind: BuildingKind, d: super::RtsDamage) -> EditablePoly {
    let mut p = BuildingParams::of(kind);
    p.rts.ground = GroundTile::None;
    p.rts.damage = d;
    let m = p.build();
    m.validate().unwrap();
    m
}

#[test]
fn field_damage_bursts_bags_and_leaves_craters() {
    use super::RtsDamage as D;
    let bags = |m: &EditablePoly| m.polygons.values().filter(|q| q.material_id == ids::CANVAS).count();
    let (intact, heavy, rubble) = (damaged(BuildingKind::SandbagLine, D::Intact), damaged(BuildingKind::SandbagLine, D::Heavy), damaged(BuildingKind::SandbagLine, D::Rubble));
    assert!(bags(&intact) > bags(&heavy) && bags(&heavy) > bags(&rubble), "bags lost as damage grows");
    assert!(has(&heavy, ids::SAND), "spilled sand");
    assert!(has(&damaged(BuildingKind::SandbagLine, D::Damaged), sid::CHARRED), "a crater");
    assert!(!has(&heavy, sid::REBAR), "no building rubble on field works");
    assert_eq!(heavy.counts(), damaged(BuildingKind::SandbagLine, D::Heavy).counts(), "deterministic");
}

#[test]
fn big_pieces_slump_in_rubble() {
    use super::RtsDamage as D;
    let top = |d| damaged(BuildingKind::TWalls, d).bounds().unwrap().max.z;
    assert!(top(D::Rubble) < top(D::Intact) * 0.6, "T-walls slump: {} vs {}", top(D::Rubble), top(D::Intact));
}

#[test]
fn craters_keep_clear_of_dug_pits() {
    let m = damaged(BuildingKind::MortarPit, super::RtsDamage::Destroyed);
    assert!((m.bounds().unwrap().min.z + 1.0).abs() < 0.05, "pit still dug");
}
