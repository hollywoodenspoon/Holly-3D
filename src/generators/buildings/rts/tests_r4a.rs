//! R4a: Airfield, Tech Lab and Repair Bay signature parts.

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
    assert_eq!(m.counts(), make(kind, 1.0, true).counts(), "{kind:?} deterministic");
    let ids_ = mats(&m);
    assert!(ids_.contains(&ids::TEAM), "{kind:?} team colour");
    assert!(ids_.contains(&sid::GLASS) || ids_.contains(&sid::LIT), "{kind:?} windows");
    assert!(!mats(&make(kind, 1.0, false)).contains(&sid::LIT), "{kind:?} lights off");
    assert!(make(kind, 0.5, true).counts().2 < m.counts().2, "{kind:?} fewer faces half-built");
    let b = m.bounds().unwrap();
    let (hx, hy) = (BuildingParams::of(kind).width * 0.5 + 0.8, BuildingParams::of(kind).length * 0.5 + 0.8);
    assert!(b.max.x < hx && b.min.x > -hx && b.max.y < hy && b.min.y > -hy, "{kind:?} inside footprint {b:?}");
    (m, ids_)
}

#[test]
fn airfield_has_a_long_asphalt_strip_hangar_and_tower() {
    let (m, ids_) = common(BuildingKind::Airfield);
    assert!(ids_.contains(&sid::ASPHALT) && ids_.contains(&sid::LANE), "strip and markings");
    let b = m.bounds().unwrap();
    assert!(b.max.x - b.min.x > (b.max.y - b.min.y) * 1.3, "wider than long {b:?}");
    assert!(b.max.z > 10.5, "tower cab {}", b.max.z);
}

#[test]
fn tech_lab_is_mostly_glass() {
    let (m, _) = common(BuildingKind::TechLab);
    let area = |glassy: bool| -> f32 {
        m.polygons.iter().filter(|(_, q)| (q.material_id == sid::GLASS || q.material_id == sid::LIT) == glassy).map(|(id, _)| m.poly_area(id)).sum()
    };
    let share = area(true) / (area(true) + area(false));
    assert!(share > 0.08, "glass area share {share}");
    let panes = m.polygons.values().filter(|q| q.material_id == sid::GLASS || q.material_id == sid::LIT).count();
    assert!(panes >= 60, "curtain wall panes {panes}");
    assert!(m.bounds().unwrap().max.z > 7.0, "two storeys and roof kit");
}

#[test]
fn repair_bay_has_hazard_bays_and_a_tall_gantry() {
    let (m, ids_) = common(BuildingKind::RepairBay);
    assert!(ids_.contains(&ids::HAZARD), "bay markings");
    assert!(m.bounds().unwrap().max.z > 6.0, "gantry height {}", m.bounds().unwrap().max.z);
}
