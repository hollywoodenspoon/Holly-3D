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
fn mg_nest_signature() {
    let (m, ids_) = common(BuildingKind::MgNest);
    assert!(ids_.contains(&ids::CANVAS), "mg nest canvas");
    assert!(m.bounds().unwrap().min.z < -0.5, "mg nest pit depth");
}

#[test]
fn mortar_pit_signature() {
    let (m, ids_) = common(BuildingKind::MortarPit);
    assert!(ids_.contains(&sid::IRON), "mortar pit iron");
    assert!(m.bounds().unwrap().min.z < -0.9, "mortar pit depth");
}

#[test]
fn vehicle_revetment_signature() {
    let (m, ids_) = common(BuildingKind::VehicleRevetment);
    assert!(ids_.contains(&ids::EARTH), "vehicle revetment earth");
    let z = m.bounds().unwrap().max.z;
    assert!(z > 1.9 && z < 3.2, "vehicle revetment net height {z}");
}

#[test]
fn checkpoint_signature() {
    let (_, ids_) = common(BuildingKind::Checkpoint);
    assert!(ids_.contains(&ids::HAZARD), "checkpoint hazard");
    assert!(ids_.contains(&sid::LIT) || ids_.contains(&sid::GLASS), "checkpoint lamp");
}

#[test]
fn base_gate_signature() {
    let (m, ids_) = common(BuildingKind::BaseGate);
    assert!(ids_.contains(&sid::IRON) && ids_.contains(&ids::CONCRETE), "base gate iron/concrete");
    let z = m.bounds().unwrap().max.z;
    assert!(z > 2.7 && z < 4.0, "base gate wall/coil height {z}");
}
