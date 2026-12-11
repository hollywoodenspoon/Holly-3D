//! Export States: body / turret / gun split, node tree, pivots and the
//! shared team-colour material.

use super::gltf_export;
use super::mech_export::{TEAM_ID, TEAM_MAT};
use crate::editor::Editor;
use crate::mech::spider::spawn_railgun;
use crate::scene::Scene;
use bevy::math::Vec3;
use serde_json::Value;

fn read_glb(path: &std::path::Path) -> Value {
    let b = std::fs::read(path).unwrap();
    assert_eq!(&b[0..4], b"glTF");
    let len = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    serde_json::from_slice(&b[20..20 + len]).unwrap()
}

#[test]
fn split_keeps_turret_and_gun_out_of_the_body() {
    let mut s = Scene::default();
    let rig = spawn_railgun(&mut s, Vec3::ZERO);
    let sp = s.mech_split().unwrap();
    assert_eq!(sp.root, rig.hull);
    assert_eq!(sp.turret, vec![rig.turret]);
    assert_eq!(sp.gun, vec![rig.gun]);
    assert_eq!(sp.body.len(), rig.parts().len() - 2);
    assert!(!sp.body.contains(&rig.turret) && !sp.body.contains(&rig.gun));
    s.assembly.turret = None;
    assert!(s.mech_split().is_err());
}

#[test]
fn nodes_sit_on_their_pivots() {
    let mut s = Scene::default();
    let rig = spawn_railgun(&mut s, Vec3::ZERO);
    let sp = s.mech_split().unwrap();
    let t = s.joint_pivot(rig.turret);
    let g = s.joint_pivot(rig.gun);
    assert!(t.at.distance(Vec3::new(0.0, 0.0, 3.35)) < 0.05, "turret pivot {:?}", t.at);
    assert!(t.axis.abs().z > 0.99);
    assert!(g.axis.abs().x > 0.99 && g.limits.is_some());
    let ground = s.mech_frame(&sp);
    let (items, parents) = s.mech_items(&sp, ground);
    assert_eq!(items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["body", "turret", "gun"]);
    assert_eq!(parents, [None, None, Some(1)]);
    let world_gun = ground * items[1].transform.matrix() * items[2].transform.matrix();
    assert!(world_gun.transform_point3(Vec3::ZERO).distance(g.at) < 1e-3);
    assert!(items.iter().all(|i| !i.mesh.polygons.is_empty()));
}

#[test]
fn team_faces_share_the_teamcolor_material() {
    let mut s = Scene::default();
    let rig = spawn_railgun(&mut s, Vec3::ZERO);
    let o = &mut s.objects[rig.turret];
    let mut m = (*o.evaluated_mesh).clone();
    m.polygons.values_mut().next().unwrap().material_id = TEAM_ID;
    o.evaluated_mesh = m.into();
    let sp = s.mech_split().unwrap();
    let (items, parents) = s.mech_items(&sp, s.mech_frame(&sp));
    let dir = std::env::temp_dir().join(format!("ilex_mech_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("tree.glb");
    gltf_export::export_tree(&f, &items, &parents).unwrap();
    let doc = read_glb(&f);
    let names: Vec<&str> = doc["materials"].as_array().unwrap().iter().filter_map(|m| m["name"].as_str()).collect();
    assert!(names.contains(&TEAM_MAT), "{names:?}");
    let nodes = doc["nodes"].as_array().unwrap();
    assert_eq!(nodes[1]["children"], serde_json::json!([2]));
    assert_eq!(doc["scenes"][0]["nodes"], serde_json::json!([0, 1]));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn export_states_writes_one_glb_per_state_and_a_note() {
    let mut ed = Editor::default();
    spawn_railgun(&mut ed.scene, Vec3::ZERO);
    ed.save_pose_state();
    ed.save_pose_state();
    ed.scene.assembly.poses[1].name = "Fire Left".into();
    let dir = std::env::temp_dir().join(format!("ilex_states_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let n = ed.export_pose_states(&dir.join("spider.glb")).unwrap();
    assert_eq!(n, 2);
    assert!(dir.join("spider_state_1.glb").exists());
    assert!(dir.join("spider_fire_left.glb").exists());
    let note: Value = serde_json::from_slice(&std::fs::read(dir.join("spider.json")).unwrap()).unwrap();
    assert_eq!(note["states"].as_array().unwrap().len(), 2);
    assert_eq!(note["team_material"], TEAM_MAT);
    std::fs::remove_dir_all(&dir).ok();
}
