//! Editor action Export RTS States: writes glTF files for the selected RTS
//! Base building's build steps and damage states.

use super::Editor;
use crate::editor::mech::pose_states::slug;
use crate::generators::WorldGen;
use crate::generators::buildings::rts;
use crate::generators::buildings::{BuildingParams, Category};
use crate::materials::{MatId, Material};
use crate::scene::BaseObject;
use std::path::Path;

impl Editor {
    /// The selected object's RTS building params, if exactly one RTS
    /// building is selected.
    pub fn selected_rts(&self) -> Option<(BuildingParams, Option<MatId>)> {
        let ids = self.scene.selected();
        if ids.len() != 1 {
            return None;
        }
        let id = ids[0];
        let obj = self.scene.objects.get(id)?;
        match &obj.base {
            BaseObject::World(WorldGen::Building(p)) if p.kind.category() == Category::Rts => Some((p.as_ref().clone(), obj.material)),
            _ => None,
        }
    }

    /// Exports every state of the selected RTS Base building as glb files
    /// plus a JSON manifest. Returns the number of glb files written.
    pub fn export_rts_states(&mut self, path: &Path) -> Result<usize, String> {
        let Some((p, mat_id)) = self.selected_rts() else {
            return Err("Select one RTS Base building".into());
        };

        let material = mat_id.and_then(|id| self.scene.materials.mats.get(id).cloned()).unwrap_or_else(|| {
            let mut m = Material::default();
            p.pack().apply(&mut m);
            m
        });

        let steps = rts::BUILD_STEPS;
        let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
        let stem = path.file_stem().and_then(|s| s.to_str()).filter(|s| !s.is_empty()).map_or_else(|| slug(p.kind.label()), str::to_string);

        let files = crate::io::rts_export::export(&dir, &stem, &p, &material, steps)?;
        let glb_count = files.iter().filter(|f| f.ends_with(".glb")).count();
        self.status = format!("Exported {} RTS state file(s) to {}", glb_count, dir.display());
        Ok(glb_count)
    }
}
