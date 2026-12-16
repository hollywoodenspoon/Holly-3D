//! Export RTS States: file set, shared team-colour material, effect nodes,
//! ground-tile strip and editor integration.

use super::mech_export::TEAM_MAT;
use super::rts_export;
use crate::editor::Editor;
use crate::generators::WorldKind;
use crate::generators::buildings::rts::ids;
use crate::generators::buildings::{BuildingKind, BuildingParams};
use crate::materials::Material;
use bevy::math::Vec3;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn tmp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ilex_rts_{}_{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn read_glb(path: &Path) -> Value {
    let b = std::fs::read(path).unwrap();
    assert_eq!(&b[0..4], b"glTF");
    let len = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    serde_json::from_slice(&b[20..20 + len]).unwrap()
}

#[test]
fn export_writes_every_state_with_tile_and_pad() {
    let p = BuildingParams::of(BuildingKind::Barracks);
    let mut mat = Material::default();
    p.pack().apply(&mut mat);
    let dir = tmp("every_state");
    let files = rts_export::export(&dir, "rts", &p, &mat, 5).unwrap();
    assert_eq!(files.len(), 23);
    for f in &files {
        if f.ends_with(".glb") {
            assert!(dir.join(f.as_str()).exists(), "{f}");
        }
    }
    assert!(dir.join("rts.json").exists());
    let json: Value = serde_json::from_slice(&std::fs::read(dir.join("rts.json")).unwrap()).unwrap();
    let states = json["states"].as_array().unwrap();
    assert_eq!(states.len(), 11);
    let builds = states.iter().filter(|s| s["kind"] == "build").count();
    assert_eq!(builds, 6, "build steps 0..=5; the five damage states are kind damage");
    for st in states {
        let tile = st["tile"].as_str().unwrap();
        let pad = st["pad"].as_str().unwrap();
        assert!(dir.join(tile).exists());
        assert!(dir.join(pad).exists());
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn glbs_are_valid_and_share_teamcolor() {
    let p = BuildingParams::of(BuildingKind::Barracks);
    let mut mat = Material::default();
    p.pack().apply(&mut mat);
    let dir = tmp("teamcolor");
    rts_export::export(&dir, "rts", &p, &mat, 5).unwrap();
    let doc = read_glb(&dir.join("rts_build_5_tile.glb"));
    let meshes = doc["meshes"].as_array().unwrap();
    assert!(meshes.iter().any(|m| m["name"].as_str() == Some("body")));
    let names: Vec<&str> = doc["materials"].as_array().unwrap().iter().filter_map(|m| m["name"].as_str()).collect();
    assert!(names.contains(&TEAM_MAT), "{names:?}");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn destroyed_state_has_effect_nodes() {
    let p = BuildingParams::of(BuildingKind::Barracks);
    let mut mat = Material::default();
    p.pack().apply(&mut mat);
    let dir = tmp("effects");
    rts_export::export(&dir, "rts", &p, &mat, 5).unwrap();
    let doc = read_glb(&dir.join("rts_destroyed_tile.glb"));
    let effect_names: Vec<&str> = doc["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["name"].as_str().is_some_and(|s| s.starts_with("fx_")))
        .map(|n| n["name"].as_str().unwrap())
        .collect();
    assert!(!effect_names.is_empty());
    for n in doc["nodes"].as_array().unwrap() {
        if n["name"].as_str().is_some_and(|s| s.starts_with("fx_")) {
            assert!(n.get("mesh").is_none(), "fx node {n:?} has a mesh");
        }
    }
    let json: Value = serde_json::from_slice(&std::fs::read(dir.join("rts.json")).unwrap()).unwrap();
    let destroyed = json["states"].as_array().unwrap().iter().find(|st| st["name"] == "Destroyed").unwrap();
    let effects = destroyed["effects"].as_array().unwrap();
    assert!(!effects.is_empty());
    for e in effects {
        let node = e["node"].as_str().unwrap();
        assert!(effect_names.contains(&node), "{node} missing from glb");
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn pad_version_has_no_ground_tile() {
    let p = BuildingParams::of(BuildingKind::Barracks);
    let mut mat = Material::default();
    p.pack().apply(&mut mat);
    let dir = tmp("pad_no_ground");
    rts_export::export(&dir, "rts", &p, &mat, 5).unwrap();
    let tile_path = dir.join("rts_build_5_tile.glb");
    let pad_path = dir.join("rts_build_5_pad.glb");
    let tile_size = std::fs::metadata(&tile_path).unwrap().len();
    let pad_size = std::fs::metadata(&pad_path).unwrap().len();
    assert!(pad_size < tile_size, "pad {pad_size} >= tile {tile_size}");
    let doc = read_glb(&pad_path);
    let has_grass = doc["meshes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["primitives"].as_array().unwrap())
        .any(|p| p["extras"]["ilex"]["mat_id"].as_u64() == Some(ids::GRASS as u64));
    assert!(!has_grass, "pad glb contains a GRASS primitive");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn non_rts_kind_is_refused() {
    let p = BuildingParams::of(BuildingKind::Tavern);
    let mat = Material::default();
    let dir = tmp("non_rts");
    let result = rts_export::export(&dir, "rts", &p, &mat, 5);
    assert!(result.is_err());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn editor_exports_selected_rts_building() {
    let mut ed = Editor::default();
    ed.create_world(WorldKind::Building(BuildingKind::StorageSilo), Vec3::ZERO);
    let dir = tmp("editor");
    let n = ed.export_rts_states(&dir.join("silo.glb")).unwrap();
    assert_eq!(n, 22);
    assert!(dir.join("silo.json").exists());
    ed.scene.select_only(None);
    assert!(ed.export_rts_states(&dir.join("none.glb")).is_err());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn moving_parts_are_their_own_nodes_when_intact() {
    let p = BuildingParams::of(BuildingKind::RadarCentre);
    let mut mat = Material::default();
    p.pack().apply(&mut mat);
    let dir = tmp("moving");
    rts_export::export(&dir, "radar", &p, &mat, 5).unwrap();
    let json: Value = serde_json::from_slice(&std::fs::read(dir.join("radar.json")).unwrap()).unwrap();
    let moving = json["moving_nodes"].as_array().unwrap();
    assert_eq!(moving.len(), 1);
    assert_eq!(moving[0]["node"], "dish");
    assert_eq!(moving[0]["motion"], "turn");
    // The turn axis is world up (+Y in the file).
    assert_eq!(moving[0]["axis"], serde_json::json!([0.0, 1.0, 0.0]));
    let names = |f: &str| -> Vec<String> {
        read_glb(&dir.join(f))["nodes"].as_array().unwrap().iter().filter_map(|n| n["name"].as_str().map(str::to_owned)).collect()
    };
    assert!(names("radar_intact_tile.glb").contains(&"dish".to_owned()));
    assert!(names("radar_build_5_pad.glb").contains(&"dish".to_owned()));
    assert!(!names("radar_destroyed_tile.glb").contains(&"dish".to_owned()), "wrecked: one body");
    let states = json["states"].as_array().unwrap();
    assert!(states.iter().any(|s| s["moving_nodes_separate"] == true));
    std::fs::remove_dir_all(&dir).ok();
}
