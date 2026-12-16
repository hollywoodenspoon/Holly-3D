//! R5a: Field fortifications – blast barriers, T-walls, pillbox, bunker,
//! razor wire and tank barriers.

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
    let again = make(kind, 1.0, true);
    assert_eq!(m.counts(), again.counts(), "{kind:?} deterministic");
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
fn blast_barriers_have_canvas_and_earth() {
    let (_m, ids_) = common(BuildingKind::BlastBarriers);
    assert!(ids_.contains(&ids::CANVAS) && ids_.contains(&ids::EARTH), "blast barriers materials");
}

#[test]
fn t_walls_have_concrete_and_height() {
    let (m, ids_) = common(BuildingKind::TWalls);
    assert!(ids_.contains(&ids::CONCRETE), "t-walls concrete");
    let z = m.bounds().unwrap().max.z;
    assert!(z > 3.4 && z < 4.4, "t-walls max z {z}");
}

#[test]
fn pillbox_has_concrete_and_height() {
    let (m, ids_) = common(BuildingKind::Pillbox);
    assert!(ids_.contains(&ids::CONCRETE), "pillbox concrete");
    let z = m.bounds().unwrap().max.z;
    assert!(z > 2.2 && z < 3.6, "pillbox max z {z}");
}

#[test]
fn bunker_has_pit_and_low_antennas() {
    let (m, _ids) = common(BuildingKind::Bunker);
    let b = m.bounds().unwrap();
    assert!(b.min.z < -1.4, "bunker pit floor");
    assert!(b.max.z < 4.5, "bunker max z {}", b.max.z);
}

#[test]
fn razor_wire_has_scaffold_and_low_height() {
    let (m, ids_) = common(BuildingKind::RazorWire);
    assert!(ids_.contains(&ids::SCAFFOLD), "razor wire scaffold");
    assert!(m.bounds().unwrap().max.z < 1.8, "razor wire max z");
}

#[test]
fn tank_barriers_have_concrete_and_iron() {
    let (_m, ids_) = common(BuildingKind::TankBarriers);
    assert!(ids_.contains(&ids::CONCRETE), "tank barriers concrete");
    assert!(ids_.contains(&sid::IRON), "tank barriers iron");
}
