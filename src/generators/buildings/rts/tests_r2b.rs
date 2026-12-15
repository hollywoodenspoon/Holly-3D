//! R2b: Ore Refinery, Storage Silo and Radar Centre signature parts.

use super::super::{BuildingKind, BuildingParams};
use super::{ids, GroundTile};
use crate::generators::kit::ids as sid;
use crate::mesh::EditablePoly;
use std::collections::HashSet;

fn make_with(kind: BuildingKind, progress: f32, emissive: bool, fill: f32) -> EditablePoly {
    let mut p = BuildingParams::of(kind);
    p.rts.progress = progress;
    p.rts.ground = GroundTile::None;
    p.rts.pad = false;
    p.rts.fill = fill;
    p.emissive = emissive;
    let m = p.build();
    m.validate().unwrap();
    m
}

fn make(kind: BuildingKind, progress: f32, emissive: bool) -> EditablePoly {
    make_with(kind, progress, emissive, 0.6)
}

fn mats(m: &EditablePoly) -> HashSet<u16> {
    m.polygons.values().map(|q| q.material_id).collect()
}

/// Highest vertex z among polygons of material `id`.
fn top_z(m: &EditablePoly, id: u16) -> f32 {
    m.polygons
        .values()
        .filter(|q| q.material_id == id)
        .flat_map(|q| q.corners.iter().map(|c| m.vertices[c.vertex_id].position.z))
        .fold(f32::MIN, f32::max)
}

fn common(kind: BuildingKind) -> (EditablePoly, HashSet<u16>) {
    let m = make(kind, 1.0, true);
    let again = make(kind, 1.0, true);
    assert_eq!(m.counts(), again.counts(), "{kind:?} deterministic");
    let ids_ = mats(&m);
    assert!(ids_.contains(&ids::TEAM), "{kind:?} team colour");
    assert!(ids_.contains(&sid::GLASS) || ids_.contains(&sid::LIT), "{kind:?} windows");
    assert!(!mats(&make(kind, 1.0, false)).contains(&sid::LIT), "{kind:?} lights off");
    let half = make(kind, 0.5, true).counts().2;
    assert!(half < m.counts().2, "{kind:?} fewer faces half-built");
    let b = m.bounds().unwrap();
    let (hx, hy) = (BuildingParams::of(kind).width * 0.5 + 0.8, BuildingParams::of(kind).length * 0.5 + 0.8);
    assert!(b.max.x < hx && b.min.x > -hx && b.max.y < hy && b.min.y > -hy, "{kind:?} inside footprint {b:?}");
    (m, ids_)
}

#[test]
fn refinery_has_tanks_crane_and_bay() {
    let (m, ids_) = common(BuildingKind::OreRefinery);
    assert!(m.bounds().unwrap().max.z > 10.5, "tank height");
    assert!(ids_.contains(&ids::HAZARD) && ids_.contains(&sid::IRON) && ids_.contains(&ids::SCAFFOLD));
}

#[test]
fn silo_gauge_rises_with_fill() {
    let (m, _) = common(BuildingKind::StorageSilo);
    assert!(m.bounds().unwrap().max.z > 11.0, "silo height");
    let lo = top_z(&make_with(BuildingKind::StorageSilo, 1.0, true, 0.2), ids::HAZARD);
    let hi = top_z(&make_with(BuildingKind::StorageSilo, 1.0, true, 0.9), ids::HAZARD);
    assert!(hi > lo + 4.0, "gauge top {lo} -> {hi}");
}

#[test]
fn radar_has_mast_and_dish() {
    let (m, ids_) = common(BuildingKind::RadarCentre);
    assert!(m.bounds().unwrap().max.z > 14.0, "mast height");
    assert!(ids_.contains(&ids::SCAFFOLD) && ids_.contains(&ids::PAINT) && ids_.contains(&ids::HAZARD));
}
