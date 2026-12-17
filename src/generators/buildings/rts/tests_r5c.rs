use super::super::{BuildingKind, BuildingParams};
use super::{ids, GroundTile};
use crate::generators::kit::ids as sid;
use crate::mesh::EditablePoly;
use std::collections::HashSet;

fn make(kind: BuildingKind, progress: f32, emissive: bool) -> EditablePoly {
    let mut p = BuildingParams::of(kind);
    p.rts.progress = progress;
    p.rts.ground = GroundTile::None;
    p.emissive = emissive;
    let m = p.build();
    m.validate().unwrap();
    m
}

fn mats(m: &EditablePoly) -> HashSet<u16> {
    m.polygons.values().map(|q| q.material_id).collect()
}

fn common(kind: BuildingKind) -> (EditablePoly, HashSet<u16>) {
    let m = make(kind, 1.0, true);
    assert_eq!(m.counts(), make(kind, 1.0, true).counts(), "{kind:?} deterministic");
    let ids_ = mats(&m);
    assert!(ids_.contains(&ids::TEAM), "{kind:?} team colour");
    assert!(!mats(&make(kind, 1.0, false)).contains(&sid::LIT), "{kind:?} lights off");
    assert!(make(kind, 0.5, true).counts().2 < m.counts().2, "{kind:?} fewer faces half-built");
    let b = m.bounds().unwrap();
    let p = BuildingParams::of(kind);
    let (hx, hy) = (p.width * 0.5 + 0.9, p.length * 0.5 + 0.9);
    assert!(b.max.x < hx && b.min.x > -hx && b.max.y < hy && b.min.y > -hy, "{kind:?} inside footprint {b:?}");
    (m, ids_)
}

#[test]
fn guard_tower_has_timber_and_canvas_and_height() {
    let (m, ids_) = common(BuildingKind::GuardTower);
    assert!(ids_.contains(&ids::PLANKS), "guard tower timber");
    assert!(ids_.contains(&ids::CANVAS), "guard tower sandbags");
    let z = m.bounds().unwrap().max.z;
    assert!(z > 7.5 && z < 11.0, "guard tower max z {z}");
}

#[test]
fn searchlight_tower_has_steel_and_lamp() {
    let (m, ids_) = common(BuildingKind::SearchlightTower);
    assert!(ids_.contains(&sid::IRON), "searchlight tower steel");
    assert!(ids_.contains(&sid::LIT), "searchlight lit when emissive");
    let z = m.bounds().unwrap().max.z;
    assert!(z > 6.5 && z < 11.0, "searchlight tower max z {z}");
}

#[test]
fn gun_emplacement_has_earth_and_steel_and_low_profile() {
    let (m, ids_) = common(BuildingKind::GunEmplacement);
    assert!(ids_.contains(&ids::EARTH), "gun emplacement earth");
    assert!(ids_.contains(&sid::IRON), "gun emplacement steel");
    let z = m.bounds().unwrap().max.z;
    assert!(z < 3.5, "gun emplacement max z {z}");
}

#[test]
fn aa_pit_digs_down_and_fires_up() {
    let (m, _ids_) = common(BuildingKind::AaPit);
    let b = m.bounds().unwrap();
    assert!(b.min.z < -1.1, "aa pit min z {}", b.min.z);
    assert!(b.max.z > 0.8, "aa pit max z {}", b.max.z);
}
