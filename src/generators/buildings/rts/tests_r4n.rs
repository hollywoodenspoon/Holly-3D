//! R4n: Naval Yard water basin, quay, boat and shed scaffold.

use super::super::{BuildingKind, BuildingParams};
use super::{GroundTile, ids, WATER_Z};
use crate::generators::kit::ids as sid;
use crate::mesh::EditablePoly;

fn make(progress: f32, ground: GroundTile) -> EditablePoly {
    let mut p = BuildingParams::of(BuildingKind::NavalYard);
    p.rts.progress = progress;
    p.rts.ground = ground;
    let m = p.build();
    m.validate().unwrap();
    m
}

fn has(m: &EditablePoly, id: u16) -> bool {
    m.polygons.values().any(|p| p.material_id == id)
}

/// Lowest and highest z of the polygons in material `id`.
fn z_range(m: &EditablePoly, id: u16) -> (f32, f32) {
    let mut r = (f32::MAX, f32::MIN);
    for p in m.polygons.values().filter(|p| p.material_id == id) {
        for c in &p.corners {
            let z = m.vertices[c.vertex_id].position.z;
            r = (r.0.min(z), r.1.max(z));
        }
    }
    r
}

#[test]
fn naval_yard_has_water_below_the_quay() {
    for ground in [GroundTile::Grass, GroundTile::None] {
        let m = make(1.0, ground);
        assert!(has(&m, sid::WATER), "water with {ground:?}");
        let (lo, hi) = z_range(&m, sid::WATER);
        assert!((lo - WATER_Z).abs() < 1e-3 && (hi - WATER_Z).abs() < 1e-3, "flat water at {WATER_Z}: {lo}..{hi}");
    }
}

#[test]
fn naval_yard_boat_and_team_only_when_complete() {
    let done = make(1.0, GroundTile::Grass);
    let part = make(0.7, GroundTile::Grass);
    assert!(has(&done, ids::TEAM));
    assert!(!has(&part, ids::TEAM));
    assert!(has(&done, sid::IRON), "rails");
    // The hull sits in the water: dark paint below the tile top.
    assert!(z_range(&done, ids::PAINT_DARK).0 < 0.0);
    assert!(done.polygons.len() > part.polygons.len());
}

#[test]
fn naval_yard_scaffold_wraps_the_shed_only() {
    let m = make(0.7, GroundTile::None);
    let p = BuildingParams::of(BuildingKind::NavalYard);
    let quay = p.length * 0.5 * super::QUAY_FRAC;
    for poly in m.polygons.values().filter(|p| p.material_id == ids::SCAFFOLD) {
        for c in &poly.corners {
            let v = m.vertices[c.vertex_id].position;
            // Nothing of the scaffold stands out over the water.
            assert!(v.y > -quay - 0.5 || v.z > 3.0, "scaffold over water at {v}");
        }
    }
}

#[test]
fn naval_yard_is_deterministic() {
    let a = make(1.0, GroundTile::Grass);
    let b = make(1.0, GroundTile::Grass);
    assert_eq!(a.polygons.len(), b.polygons.len());
    assert_eq!(a.vertices.len(), b.vertices.len());
}
