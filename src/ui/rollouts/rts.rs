//! RTS Base rollout (Modify tab of an RTS Base prefab): Faction, Build
//! Progress (with Build Step shortcuts), Damage State, Ground Tile and Pad.

use super::spline::grid;
use super::worlds::{row, seed_row};
use crate::generators::buildings::rts::{BUILD_STEPS, Faction, GroundTile, RtsDamage, RtsParams};
use crate::generators::ruin::RuinParams;
use crate::materials::MultiPreset;
use crate::ui::properties::content_w;
use crate::ui::widgets::{Track, dim};
use bevy_egui::egui::{self, RichText};

/// Build Steps the shortcut row offers (decision 5).
const STEPS: u32 = BUILD_STEPS;

/// The rollout body. Returns the faction pack when the faction changed.
pub fn rts(ui: &mut egui::Ui, t: &mut Track, p: &mut RtsParams, ruin: &mut RuinParams, silo: bool) -> Option<MultiPreset> {
    let mut pack = None;
    ui.label(RichText::new("Faction").strong());
    ui.horizontal_wrapped(|ui| {
        for f in Faction::ALL {
            if ui.selectable_label(p.faction == f, f.label()).on_hover_text("Neutral military look; team-colour areas are Material ID 64").clicked() && p.faction != f {
                p.faction = f;
                pack = Some(f.pack());
                (t.started, t.changed) = (true, true);
            }
        }
    });
    ui.label(RichText::new("Build Progress").strong());
    let mut pct = p.progress * 100.0;
    grid(ui, "rts_build", |ui| row(ui, t, "Progress %:", &mut pct, 0.0..=100.0, 100.0, 0.25));
    p.progress = (pct / 100.0).clamp(0.0, 1.0);
    ui.horizontal_wrapped(|ui| {
        ui.label("Step:");
        for s in 0..=STEPS {
            let v = RtsParams::step_progress(s, STEPS);
            let tip = match s {
                0 => "Marked out: pad, stakes and crates",
                1 => "Foundation going in",
                2 => "Frame going up, scaffold round it",
                3 => "Walls rising behind the scaffold",
                4 => "Roof and fittings",
                _ => "Complete: scaffold gone, team trim on",
            };
            if ui.selectable_label((p.progress - v).abs() < 1e-3, s.to_string()).on_hover_text(tip).clicked() {
                p.progress = v;
                (t.started, t.changed) = (true, true);
            }
        }
    });
    if silo {
        let mut fill = p.fill * 100.0;
        grid(ui, "rts_fill", |ui| row(ui, t, "Fill Level %:", &mut fill, 0.0..=100.0, 60.0, 0.25));
        p.fill = (fill / 100.0).clamp(0.0, 1.0);
    }
    ui.label(RichText::new("Damage State").strong());
    egui::ComboBox::from_id_salt("rts_damage").width(content_w() - 30.0).selected_text(p.damage.label()).show_ui(ui, |ui| {
        for d in RtsDamage::ALL {
            t.r(ui.selectable_value(&mut p.damage, d, d.label()));
        }
    });
    if p.damage != RtsDamage::Intact {
        seed_row(ui, t, &mut ruin.seed);
        t.r(ui.checkbox(&mut ruin.embers, "Glowing Embers"));
        ui.label(dim(if p.damage.burns_trim() { "Team trim has burnt off." } else { "Team trim still shows." }));
    }
    ui.label(RichText::new("Pad & Ground").strong());
    ui.horizontal(|ui| {
        ui.label("Ground Tile:");
        egui::ComboBox::from_id_salt("rts_ground").width(content_w() - 110.0).selected_text(p.ground.label()).show_ui(ui, |ui| {
            for g in GroundTile::ALL {
                t.r(ui.selectable_value(&mut p.ground, g, g.label()));
            }
        });
    });
    ui.horizontal(|ui| {
        t.r(ui.checkbox(&mut p.pad, "Pad"));
        if p.pad {
            t.r(ui.checkbox(&mut p.bevel, "Bevelled Edge"));
        }
    });
    ui.label(dim("The pad and tile never wreck, so a destroyed building still marks its cells."));
    pack
}
