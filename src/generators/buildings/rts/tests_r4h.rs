//! R4h: Helipad signature parts and low profile.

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
    assert!(ids_.contains(&sid::GLASS) || ids_.contains(&sid::LIT), "{kind:?} windows");
    assert!(!mats(&make(kind, 1.0, false)).contains(&sid::LIT), "{kind:?} lights off");
    let half = make(kind, 0.5, true).counts().2;
    assert!(half < m.counts().2, "{kind:?} fewer faces half-built");
    let b = m.bounds().unwrap();
    let params = BuildingParams::of(kind);
    let (hx, hy) = (params.width * 0.5 + 0.8, params.length * 0.5 + 0.8);
    assert!(b.max.x < hx && b.min.x > -hx && b.max.y < hy && b.min.y > -hy, "{kind:?} inside footprint {b:?}");
    (m, ids_)
}

#[test]
fn helipad_has_signature_and_low_profile() {
    let (m, ids_) = common(BuildingKind::Helipad);
    assert!(ids_.contains(&sid::LANE) && ids_.contains(&ids::HAZARD), "helipad marking ids");
    let z = m.bounds().unwrap().max.z;
    assert!(z < 7.0 && z > 3.0, "helipad max z {z}");
}
