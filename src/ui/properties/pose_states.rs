//! Pivot tab -> Pose States & Mech Export rollout: Turret / Main Gun flags,
//! the list of saved poses (rename, Load, Update, Delete), Save State and
//! Export States.

use super::content_w;
use crate::editor::Editor;
use crate::editor::mech::pose_states::MechFlag;
use crate::ui::file_menu;
use crate::ui::widgets::{action, dim, rollout, toggle_button};
use bevy_egui::egui;

fn flag_row(ui: &mut egui::Ui, ed: &mut Editor, flag: MechFlag) {
    let (label, slot) = match flag {
        MechFlag::Turret => ("Set as Turret", ed.scene.assembly.turret),
        MechFlag::Gun => ("Set as Main Gun", ed.scene.assembly.gun),
    };
    let cur = ed.current();
    ui.horizontal(|ui| {
        let on = cur.is_some() && slot == cur;
        if ui.add_enabled(cur.is_some(), |ui: &mut egui::Ui| toggle_button(ui, on, label)).clicked() {
            ed.set_mech_flag(flag);
        }
        let who = slot.and_then(|id| ed.scene.objects.get(id)).map(|o| o.name.as_str()).unwrap_or("none");
        ui.label(dim(who));
    });
}

enum Do {
    Load(usize),
    Update(usize),
    Delete(usize),
}

pub fn show(ui: &mut egui::Ui, ed: &mut Editor) {
    rollout(ui, "Pose States & Mech Export", false, |ui| {
        flag_row(ui, ed, MechFlag::Turret);
        flag_row(ui, ed, MechFlag::Gun);
        ui.separator();
        let mut todo = None;
        let name_w = (content_w() - 150.0).max(80.0);
        for (i, p) in ed.scene.assembly.poses.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut p.name).desired_width(name_w));
                if ui.small_button("Load").clicked() {
                    todo = Some(Do::Load(i));
                }
                if ui.small_button("Update").on_hover_text("Overwrite with the current pose").clicked() {
                    todo = Some(Do::Update(i));
                }
                if ui.small_button("🗑").on_hover_text("Delete this state").clicked() {
                    todo = Some(Do::Delete(i));
                }
            });
        }
        match todo {
            Some(Do::Load(i)) => ed.load_pose_state(i),
            Some(Do::Update(i)) => ed.update_pose_state(i),
            Some(Do::Delete(i)) => ed.delete_pose_state(i),
            None => {}
        }
        if ed.scene.assembly.poses.is_empty() {
            ui.label(dim("No states yet: pose the mech, then Save State."));
        }
        let w = content_w() * 0.5 - 6.0;
        ui.horizontal(|ui| {
            if action(ui, "Save State", !ed.scene.assembly.joints.is_empty(), w) {
                ed.save_pose_state();
            }
            if action(ui, "Export States…", ed.scene.assembly.turret.is_some(), w) {
                file_menu::export_states(ed);
            }
        });
    });
}
