use super::super::{BuildingKind, BuildingParams, Category};
use super::*;
use crate::generators::kit::ids as sid;
use std::collections::HashSet;

fn rts(f: impl Fn(&mut RtsParams)) -> BuildingParams {
    let mut p = BuildingParams::of(BuildingKind::Barracks);
    f(&mut p.rts);
    p
}

fn mat_ids(m: &EditablePoly) -> HashSet<u16> {
    m.polygons.values().map(|p| p.material_id).collect()
}

fn check(p: &BuildingParams) -> EditablePoly {
    let m = p.build();
    m.validate().unwrap_or_else(|e| panic!("{:?}: {e}", p.rts));
    assert!(m.vertices.values().all(|v| v.position.is_finite()));
    assert_eq!(p.build().counts(), m.counts(), "{:?} deterministic", p.rts);
    m
}

#[test]
fn every_build_step_and_damage_state_is_valid() {
    for k in Category::Rts.kinds() {
        for step in 0..=5 {
            for d in RtsDamage::ALL {
                let mut p = BuildingParams::of(k);
                (p.rts.progress, p.rts.damage) = (RtsParams::step_progress(step, 5), d);
                let m = check(&p);
                let ids = mat_ids(&m);
                assert!(ids.iter().all(|&i| (1..=ids::MAX).contains(&i) || i == ids::TEAM), "{k:?} {step} {d:?}: {ids:?}");
            }
        }
    }
}

#[test]
fn building_up_adds_parts_and_cuts_the_rising_stage() {
    let faces = |t: f32| check(&rts(|r| (r.progress, r.ground) = (t, GroundTile::None))).counts().2;
    let marked = faces(0.1);
    let walls = faces(0.7);
    let done = faces(1.0);
    assert!(marked < walls && walls < done + 400, "{marked} {walls} {done}");
    // Half-way through a stage the cut leaves the part lower than its top.
    let top = |t: f32| check(&rts(|r| (r.progress, r.ground, r.pad) = (t, GroundTile::None, false))).bounds().unwrap().max.z;
    assert!(top(0.3) < 1.0, "foundation still low: {}", top(0.3));
    assert!(top(1.0) > 5.0, "finished barracks has its mast and entrance");
    // The cut is capped: some upward faces sit on the cut level.
    let half = check(&rts(|r| (r.progress, r.ground, r.pad) = (0.7, GroundTile::None, false)));
    assert!(half.polygons.keys().any(|pid| half.poly_normal_raw(pid).normalize().z > 0.99 && (half.poly_centroid(pid).z - 2.575).abs() < 0.02), "cap on the wall cut");
}

#[test]
fn scaffold_and_site_parts_are_temporary_and_trim_comes_last() {
    let at = |t: f32| mat_ids(&check(&rts(|r| r.progress = t)));
    assert!(at(0.5).contains(&ids::PLANKS) && at(0.5).contains(&ids::HAZARD), "scaffold boards and stakes while building");
    assert!(!at(0.5).contains(&ids::TEAM), "no team trim until complete");
    let done = at(1.0);
    // Boards and stakes are only on temporary parts (the mast reuses scaffold steel).
    assert!(!done.contains(&ids::PLANKS), "scaffold gone when complete");
    assert!(done.contains(&ids::TEAM), "team trim on");
    let count = |t: f32, id| check(&rts(|r| r.progress = t)).polygons.values().filter(|q| q.material_id == id).count();
    assert!(count(0.1, ids::SCAFFOLD) == 0 && count(0.5, ids::SCAFFOLD) > 50, "scaffold goes up with the frame");
    // Big footprints get a site crane: taller than the scaffold.
    let mut big = rts(|r| (r.progress, r.ground) = (0.7, GroundTile::None));
    big.width = 18.0;
    let crane = big.build().bounds().unwrap().max.z;
    assert!(crane > 10.0, "crane mast: {crane}");
}

#[test]
fn pad_and_tile_survive_damage_and_trim_burns_off() {
    for d in RtsDamage::ALL {
        let m = check(&rts(|r| r.damage = d));
        let ids = mat_ids(&m);
        assert!(ids.contains(&ids::CONCRETE) && ids.contains(&ids::GRASS) && ids.contains(&ids::EARTH), "{d:?}: pad and tile stay");
        assert_eq!(ids.contains(&ids::TEAM), !d.burns_trim(), "{d:?} team trim");
        let b = m.bounds().unwrap();
        assert!(b.min.z >= -pad::TILE_DEPTH - 1e-3, "{d:?} tile is the bottom");
    }
    assert!(mat_ids(&check(&rts(|r| r.damage = RtsDamage::Destroyed))).contains(&sid::CHARRED));
    // Tile choices and pad-only.
    for g in GroundTile::ALL {
        let m = check(&rts(|r| r.ground = g));
        let below = m.vertices.values().any(|v| v.position.z < -0.1);
        assert_eq!(below, g != GroundTile::None, "{g:?}");
    }
    let bare = check(&rts(|r| (r.ground, r.pad) = (GroundTile::None, false)));
    assert!(!mat_ids(&bare).contains(&ids::EARTH) && bare.bounds().unwrap().min.z > -0.25);
}

#[test]
fn effect_points_grow_with_damage() {
    let n = |d| effect_points(&rts(|r| r.damage = d));
    assert!(n(RtsDamage::Intact).is_empty());
    assert_eq!(n(RtsDamage::Damaged).len(), 1);
    let heavy = n(RtsDamage::Heavy);
    assert!(heavy.len() > 1 && heavy.iter().any(|e| e.kind == EffectKind::Fire));
    assert!(n(RtsDamage::Destroyed).len() >= heavy.len());
    for e in n(RtsDamage::Destroyed).into_iter().chain(n(RtsDamage::Rubble)) {
        assert!(e.pos.is_finite() && e.pos.z >= 0.0 && e.pos.x.abs() < 12.0 && e.pos.y.abs() < 10.0, "{e:?}");
    }
    assert_eq!(n(RtsDamage::Heavy), heavy, "deterministic");
}

#[test]
fn factions_pick_their_pack_with_a_team_colour() {
    let mut seen = HashSet::new();
    for f in Faction::ALL {
        let p = rts(|r| r.faction = f);
        let ms = p.pack().build();
        let team = &ms.subs[ms.index_for(ids::TEAM).unwrap()];
        assert!(team.id == ids::TEAM && team.mat.team_colour, "{f:?}");
        assert!(ms.subs.iter().any(|s| s.id == ids::MAX));
        let paint = ms.resolve(ids::PAINT).base_color;
        assert!(seen.insert(format!("{paint:?}")), "{f:?} has its own paint");
    }
    assert_eq!(BuildingParams::of(BuildingKind::OfficeBlock).pack(), crate::materials::MultiPreset::Settlement);
}

#[test]
fn clip_keeps_a_closed_box_closed() {
    let mut k = Kit::new();
    k.block(Vec3::ZERO, Vec3::splat(2.0));
    let mut m = k.finish();
    clip::below(&mut m, 0.8, true);
    m.validate().unwrap();
    assert!(m.is_closed(), "capped cut");
    assert_eq!(m.counts().2, 6);
    assert!((m.bounds().unwrap().max.z - 0.8).abs() < 1e-5);
}
