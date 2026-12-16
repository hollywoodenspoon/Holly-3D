//! Export RTS States: each RTS Base prefab's build steps and damage states
//! as glTF files (one with a diorama ground tile, one pad-only) plus a JSON
//! state manifest.

use super::mech_export::TEAM_MAT;
use super::{MatInfo, MeshItem, gltf_export, z_to_y_up};
use crate::editor::mech::pose_states::slug;
use crate::generators::buildings::rts::{self, GroundTile, PAD_MARGIN, RtsDamage, TILE_MARGIN};
use crate::generators::buildings::{BuildingParams, Category};
use crate::materials::Material;
use bevy::math::Mat4;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;

/// One exported state: a build step or a damage state.
pub struct RtsState {
    pub name: String,
    pub stem: String,
    pub progress: f32,
    pub damage: RtsDamage,
}

/// Build steps `s = 0..=steps` followed by every damage state.
pub fn states(steps: u32) -> Vec<RtsState> {
    let mut out = Vec::new();
    for s in 0..=steps {
        out.push(RtsState {
            name: format!("Build {s}"),
            stem: format!("build_{s}"),
            progress: rts::RtsParams::step_progress(s, steps),
            damage: RtsDamage::Intact,
        });
    }
    for damage in RtsDamage::ALL {
        out.push(RtsState { name: damage.label().to_owned(), stem: slug(damage.label()), progress: 1.0, damage });
    }
    out
}

/// Material list for the exported body: index `i` describes material ID
/// `i + 1`. Team-colour faces (ID 64 or any `team_colour` material) share
/// the single `teamcolor` material.
fn state_materials(mat: &Material) -> Vec<MatInfo> {
    (0..64)
        .map(|i| {
            let id = i as u16 + 1;
            let m = mat.for_id(id);
            if id == rts::ids::TEAM || m.team_colour {
                MatInfo { name: TEAM_MAT.into(), base_color: [0.8, 0.1, 0.1], roughness: 0.5, ..Default::default() }
            } else {
                MatInfo::from_material(m)
            }
        })
        .collect()
}

#[derive(Clone)]
struct EffectNode {
    name: String,
    kind: String,
    pos: [f32; 3],
}

fn effect_nodes_for(p: &BuildingParams) -> Vec<EffectNode> {
    let mut counts = HashMap::<&str, u32>::new();
    rts::effect_points(p)
        .into_iter()
        .map(|pt| {
            let kind = pt.kind.label();
            let n = counts.entry(kind).or_insert(0);
            let name = format!("fx_{kind}_{n}");
            *n += 1;
            let pos = z_to_y_up().transform_point3(pt.pos).to_array().map(round);
            EffectNode { name, kind: kind.to_owned(), pos }
        })
        .collect()
}

fn effect_json(nodes: &[EffectNode]) -> Value {
    json!(
        nodes
            .iter()
            .map(|n| json!({
                "node": n.name.as_str(),
                "kind": n.kind.as_str(),
                "pos": n.pos,
            }))
            .collect::<Vec<_>>()
    )
}

fn round(x: f32) -> f32 {
    (x * 10000.0).round() / 10000.0
}

/// Writes one state's `.glb`: the body, each moving part as its own node
/// at its pivot (finished, intact states only), and the effect nodes.
/// Returns whether the moving parts are separate nodes.
fn export_variant(path: &Path, p: &BuildingParams, materials: &[MatInfo], effect_nodes: &[EffectNode]) -> Result<bool, String> {
    let (mesh, parts) = rts::build_split(p, true);
    let mut items = vec![MeshItem { name: "body".into(), mesh, transform: Mat4::IDENTITY, materials: materials.to_vec() }];
    for part in &parts {
        let transform = Mat4::from_translation(part.pivot);
        items.push(MeshItem { name: part.name.clone(), mesh: part.local_mesh(), transform, materials: materials.to_vec() });
    }
    let (mut doc, bin) = gltf_export::build(&items, None);

    // Plain material names, matching `export_tree`.
    for (i, item) in items.iter().enumerate() {
        for prim in doc["meshes"][i]["primitives"].as_array().cloned().unwrap_or_default() {
            let (Some(mi), Some(id)) = (prim["material"].as_u64(), prim["extras"]["ilex"]["mat_id"].as_u64()) else {
                continue;
            };
            doc["materials"][mi as usize]["name"] = json!(item.material_for(id as u16).name);
        }
    }

    // Append EMPTY effect nodes (no "mesh" key) and add them to scene 0.
    let mut nodes = doc["nodes"].take();
    let mut scene_nodes = doc["scenes"][0]["nodes"].take();
    let nodes_arr = nodes.as_array_mut().unwrap();
    let scene_arr = scene_nodes.as_array_mut().unwrap();
    let start = nodes_arr.len();
    for (i, node) in effect_nodes.iter().enumerate() {
        nodes_arr.push(json!({
            "name": node.name.as_str(),
            "translation": node.pos,
        }));
        scene_arr.push(json!(start + i));
    }
    doc["nodes"] = nodes;
    doc["scenes"][0]["nodes"] = scene_nodes;

    let bytes = gltf_export::glb_bytes(&doc, &bin);
    std::fs::write(path, bytes).map_err(|e| e.to_string())?;
    Ok(!parts.is_empty())
}

/// The moving nodes of the finished building, for the JSON manifest.
fn moving_json(p: &BuildingParams) -> Value {
    let mut done = p.clone();
    done.rts.progress = 1.0;
    done.rts.damage = RtsDamage::Intact;
    done.rts.pad = true;
    let yup = z_to_y_up();
    let parts = rts::build_split(&done, true).1;
    json!(
        parts
            .iter()
            .map(|m| json!({
                "node": m.name.as_str(),
                "motion": m.motion.label(),
                "pivot": yup.transform_point3(m.pivot).to_array().map(round),
                "axis": yup.transform_vector3(m.axis).to_array().map(round),
                "units": if m.motion == rts::Motion::Turn { "degrees" } else { "metres" },
                "limits": m.limits.map(|(a, b)| [round(a), round(b)]),
            }))
            .collect::<Vec<_>>()
    )
}

/// Writes one `.glb` per state and ground variant, then a JSON manifest.
/// Returns the list of file names written: all glb files, then the json.
pub fn export(dir: &Path, stem: &str, p: &BuildingParams, mat: &Material, steps: u32) -> Result<Vec<String>, String> {
    if p.kind.category() != Category::Rts {
        return Err("Not an RTS building".into());
    }

    let materials = state_materials(mat);
    let mut files = Vec::new();
    let mut rows = Vec::new();

    for state in states(steps) {
        let mut tile = p.clone();
        tile.rts.progress = state.progress;
        tile.rts.damage = state.damage;
        tile.rts.pad = true;
        tile.rts.ground = if p.rts.ground == GroundTile::None { GroundTile::Grass } else { p.rts.ground };

        let mut pad = p.clone();
        pad.rts.progress = state.progress;
        pad.rts.damage = state.damage;
        pad.rts.pad = true;
        pad.rts.ground = GroundTile::None;

        let effects = if state.damage == RtsDamage::Intact { Vec::new() } else { effect_nodes_for(&pad) };

        let tile_file = format!("{stem}_{}_tile.glb", state.stem);
        let split = export_variant(&dir.join(tile_file.as_str()), &tile, &materials, &effects)?;
        files.push(tile_file.clone());

        let pad_file = format!("{stem}_{}_pad.glb", state.stem);
        export_variant(&dir.join(pad_file.as_str()), &pad, &materials, &effects)?;
        files.push(pad_file.clone());

        rows.push(json!({
            "name": state.name,
            "kind": if state.stem.starts_with("build_") { "build" } else { "damage" },
            "progress": state.progress,
            "damage": state.damage.label(),
            "tile": tile_file,
            "pad": pad_file,
            "effects": effect_json(&effects),
            "moving_nodes_separate": split,
        }));
    }

    let cell_x = (p.width + 2.0 * PAD_MARGIN).ceil() as i64;
    let cell_y = (p.length + 2.0 * PAD_MARGIN).ceil() as i64;
    let json = json!({
        "kind": p.kind.label(),
        "faction": p.rts.faction.label(),
        "units": "metres",
        "up": "+Y",
        "forward": "+Z",
        "left": "+X",
        "origin": "centre of the pad on the ground; the ground tile top is at y = 0",
        "footprint": {
            "width_m": p.width,
            "length_m": p.length,
            "pad_margin_m": PAD_MARGIN,
            "tile_margin_m": TILE_MARGIN,
            "cell_size_m": 1.0,
            "cells": [cell_x, cell_y],
        },
        "team_material": TEAM_MAT,
        "build_steps": steps,
        "states": rows,
        "moving_nodes": moving_json(p)
    });

    let json_file = format!("{stem}.json");
    std::fs::write(dir.join(json_file.as_str()), serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    files.push(json_file);
    Ok(files)
}
