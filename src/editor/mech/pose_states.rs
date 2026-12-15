//! Pose States (save / load / update / delete named poses), the Turret
//! and Main Gun flags, Mark as Team Colour, and Export States: one `.glb`
//! per state (nodes `body`, `turret`, `gun`) plus a JSON note.

use crate::editor::Editor;
use crate::io::mech_export::{MechSplit, TEAM_ID, TEAM_MAT};
use crate::io::{gltf_export, z_to_y_up};
use crate::mesh::ops::PolyOp;
use crate::scene::Scene;
use bevy::math::Vec3;
use serde_json::{Value, json};
use std::path::Path;

/// Which flag a Set as … button changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MechFlag {
    Turret,
    Gun,
}

impl Editor {
    /// Saves the current pose as a new state.
    pub fn save_pose_state(&mut self) {
        if self.scene.assembly.joints.is_empty() {
            self.status = "Pose States: no jointed parts in the scene".into();
            return;
        }
        self.checkpoint("Save Pose State");
        let name = self.scene.next_pose_name();
        let p = self.scene.capture_pose(&name);
        self.scene.assembly.poses.push(p);
        self.status = format!("Saved pose state '{name}'");
    }

    pub fn load_pose_state(&mut self, i: usize) {
        let Some(p) = self.scene.assembly.poses.get(i).cloned() else { return };
        self.checkpoint("Load Pose State");
        self.scene.apply_pose(&p);
        self.status = format!("Loaded pose state '{}'", p.name);
    }

    /// Overwrites state `i` with the current pose (keeps its name).
    pub fn update_pose_state(&mut self, i: usize) {
        let Some(name) = self.scene.assembly.poses.get(i).map(|p| p.name.clone()) else { return };
        self.checkpoint("Update Pose State");
        self.scene.assembly.poses[i] = self.scene.capture_pose(&name);
    }

    pub fn delete_pose_state(&mut self, i: usize) {
        if i < self.scene.assembly.poses.len() {
            self.checkpoint("Delete Pose State");
            self.scene.assembly.poses.remove(i);
        }
    }

    /// Flags the current part as the Turret or Main Gun (again: unflags).
    pub fn set_mech_flag(&mut self, flag: MechFlag) {
        let Some(id) = self.current() else { return };
        self.checkpoint("Mech Flag");
        let a = &mut self.scene.assembly;
        let slot = match flag {
            MechFlag::Turret => &mut a.turret,
            MechFlag::Gun => &mut a.gun,
        };
        *slot = if *slot == Some(id) { None } else { Some(id) };
        let what = if flag == MechFlag::Turret { "Turret" } else { "Main Gun" };
        let name = &self.scene.objects[id].name;
        self.status = if *slot == Some(id) { format!("{name} is the {what}") } else { format!("{name} is no longer the {what}") };
    }

    /// Puts the selected polygons on the reserved Team Colour ID.
    pub fn mark_team_colour(&mut self) {
        self.apply_op(PolyOp::SetMaterialId { id: TEAM_ID });
    }

    /// Writes `<stem>_<state>.glb` for every Pose State (or the current
    /// pose when there are none) and `<stem>.json`. Returns the file count.
    pub fn export_pose_states(&mut self, path: &Path) -> Result<usize, String> {
        let split = self.scene.mech_split()?;
        let ground = self.scene.mech_frame(&split);
        let mut states = self.scene.assembly.poses.clone();
        if states.is_empty() {
            states.push(self.scene.capture_pose("current"));
        }
        let note = rest_note(&self.scene, &split, ground);
        let (dir, stem) = (path.parent().map(Path::to_path_buf).unwrap_or_default(), file_stem(path));
        let mut scene = self.scene.clone();
        let mut rows = vec![];
        for st in &states {
            scene.apply_pose(st);
            let (items, parents) = scene.mech_items(&split, ground);
            let file = format!("{stem}_{}.glb", slug(&st.name));
            gltf_export::export_tree(&dir.join(&file), &items, &parents)?;
            let angle = |id| scene.joint_value(id).map_or(json!(null), |v| json!(v));
            let gun = split.gun_part.map_or(json!(null), angle);
            rows.push(json!({"name": st.name, "file": file, "turret_angle_deg": angle(split.turret_part), "gun_pitch_deg": gun}));
        }
        let mut note = note;
        note["states"] = json!(rows);
        let text = serde_json::to_string_pretty(&note).map_err(|e| e.to_string())?;
        std::fs::write(dir.join(format!("{stem}.json")), text).map_err(|e| e.to_string())?;
        self.status = format!("Exported {} state(s) to {}", states.len(), dir.display());
        Ok(states.len())
    }
}

/// Axes, units and pivots (at the current pose), in the files' Y-up space.
fn rest_note(s: &Scene, split: &MechSplit, ground: bevy::math::Mat4) -> Value {
    let to_file = z_to_y_up() * ground.inverse();
    let v = |p: Vec3| to_file.transform_point3(p).to_array().map(round);
    let d = |p: Vec3| to_file.transform_vector3(p).normalize_or_zero().to_array().map(round);
    let pivot = |id| {
        let p = s.joint_pivot(id);
        json!({"part": s.objects[id].name, "pivot": v(p.at), "axis": d(p.axis), "limits_deg": p.limits.map(|(a, b)| [a, b])})
    };
    json!({
        "units": "metres",
        "up": "+Y",
        "forward": "+Z",
        "left": "+X",
        "origin": "on the ground (scene Z = 0) under the root part's pivot",
        "nodes": {"body": "every other part", "turret": "child of the scene root; origin on its turning axis", "gun": "child of turret; origin on its pitch axis"},
        "team_material": TEAM_MAT,
        "turret": pivot(split.turret_part),
        "gun": split.gun_part.map_or(json!(null), pivot),
    })
}

fn round(x: f32) -> f32 {
    (x * 10000.0).round() / 10000.0
}

fn file_stem(p: &Path) -> String {
    p.file_stem().and_then(|s| s.to_str()).filter(|s| !s.is_empty()).unwrap_or("mech").to_string()
}

/// A state name as a file-name part: `Walk 01` → `walk_01`.
pub fn slug(name: &str) -> String {
    let s: String = name.trim().chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    if s.is_empty() { "state".into() } else { s }
}

