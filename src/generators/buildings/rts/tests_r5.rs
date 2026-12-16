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
