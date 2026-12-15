//! R2a: Command Centre, Base Power Plant and Vehicle Factory signature parts.

use super::super::{BuildingKind, BuildingParams};
use super::{ids, GroundTile};
use crate::generators::kit::ids as sid;
use crate::mesh::EditablePoly;
use std::collections::HashSet;

fn make(kind: BuildingKind, progress: f32, emissive: bool) -> EditablePoly {
    let mut p = BuildingParams::of(kind);
    p.rts.progress = progress;
    p.rts.ground = GroundTile::None;
    p.rts.pad = false;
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
    let ids_ = mats(&m);
    assert!(ids_.contains(&ids::TEAM), "{kind:?} team colour");
    assert!(ids_.contains(&sid::GLASS) || ids_.contains(&sid::LIT), "{kind:?} windows");
    assert!(!mats(&make(kind, 1.0, false)).contains(&sid::LIT), "{kind:?} lights off");
    let half = make(kind, 0.5, true).counts().2;
    assert!(half < m.counts().2, "{kind:?} fewer faces half-built");
    (m, ids_)
}

#[test]
fn command_centre_has_mast_dish_and_team_trim() {
    let (m, _) = common(BuildingKind::CommandCentre);
    let b = m.bounds().unwrap();
    assert!(b.max.z > 12.0, "mast height {}", b.max.z);
    assert!(b.max.x < 10.5 && b.min.x > -10.5 && b.max.y < 9.5 && b.min.y > -9.5, "inside footprint {b:?}");
}

#[test]
fn power_plant_has_a_tall_stack_and_transformers() {
    let (m, ids_) = common(BuildingKind::BasePowerPlant);
    assert!(m.bounds().unwrap().max.z > 14.0, "stack top");
    assert!(ids_.contains(&ids::HAZARD) && ids_.contains(&sid::IRON));
}

#[test]
fn vehicle_factory_is_wide_with_hazard_apron() {
    let (m, ids_) = common(BuildingKind::VehicleFactory);
    let b = m.bounds().unwrap();
    assert!(b.max.x - b.min.x > 22.0 * 0.85, "span {}", b.max.x - b.min.x);
    assert!(ids_.contains(&ids::HAZARD), "apron markings");
    assert!(b.max.z > 7.5, "barrel roof {}", b.max.z);
}
