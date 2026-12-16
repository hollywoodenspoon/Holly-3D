//! Moving parts: each building's named parts, split only when finished and
//! intact, and merged back into the plain build without losing anything.

use super::super::{BuildingKind, BuildingParams};
use super::{build_split, GroundTile, Motion, RtsDamage};

fn params(kind: BuildingKind, progress: f32, damage: RtsDamage) -> BuildingParams {
    let mut p = BuildingParams::of(kind);
    p.rts.progress = progress;
    p.rts.damage = damage;
    p.rts.ground = GroundTile::None;
    p
}

const EXPECT: [(BuildingKind, &[&str]); 11] = [
    (BuildingKind::RadarCentre, &["dish"]),
    (BuildingKind::VehicleFactory, &["door"]),
    (BuildingKind::NavalYard, &["crane_top"]),
    (BuildingKind::RepairBay, &["arm_left", "arm_right"]),
    (BuildingKind::Airfield, &["door_left", "door_right"]),
    (BuildingKind::MgNest, &["gun"]),
    (BuildingKind::Checkpoint, &["boom"]),
    (BuildingKind::BaseGate, &["gate"]),
    (BuildingKind::SearchlightTower, &["light"]),
    (BuildingKind::GunEmplacement, &["turret"]),
    (BuildingKind::AaPit, &["gun"]),
];

#[test]
fn finished_buildings_split_their_named_parts() {
    for (kind, names) in EXPECT {
        let p = params(kind, 1.0, RtsDamage::Intact);
        let (body, parts) = build_split(&p, true);
        body.validate().unwrap();
        let got: Vec<_> = parts.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(got, names, "{kind:?}");
        let whole = p.build();
        let sum = body.polygons.len() + parts.iter().map(|m| m.mesh.polygons.len()).sum::<usize>();
        assert_eq!(sum, whole.polygons.len(), "{kind:?}: split keeps every polygon");
        let half = bevy::math::Vec2::new(p.width, p.length) * 0.5;
        for m in &parts {
            m.mesh.validate().unwrap();
            assert!(!m.mesh.polygons.is_empty(), "{kind:?} {}", m.name);
            assert!(m.pivot.x.abs() <= half.x && m.pivot.y.abs() <= half.y, "{kind:?} {} pivot {} inside the footprint", m.name, m.pivot);
            assert!((m.axis.length() - 1.0).abs() < 1e-4);
            if m.motion == Motion::Slide {
                assert!(m.limits.is_some_and(|(a, b)| b > a), "{kind:?} {} slide has stops", m.name);
            }
        }
    }
}

#[test]
fn parts_stay_merged_while_building_or_damaged() {
    for (kind, _) in EXPECT {
        assert!(build_split(&params(kind, 0.9, RtsDamage::Intact), true).1.is_empty(), "{kind:?} at 90 %");
        assert!(build_split(&params(kind, 1.0, RtsDamage::Damaged), true).1.is_empty(), "{kind:?} damaged");
        assert!(build_split(&params(kind, 1.0, RtsDamage::Intact), false).1.is_empty());
    }
}

#[test]
fn naval_crane_pivot_follows_the_turned_yard() {
    // The yard is modelled turned half round: the crane stands on the land
    // side (+y in the prefab) after the turn.
    let p = params(BuildingKind::NavalYard, 1.0, RtsDamage::Intact);
    let (_, parts) = build_split(&p, true);
    assert!(parts[0].pivot.y > 0.0, "crane on the quay, behind the water: {}", parts[0].pivot);
}
