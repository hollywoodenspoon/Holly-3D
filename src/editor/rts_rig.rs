//! Rig RTS Moving Parts: turns the selected RTS Base building into an
//! Editable Poly body plus one object per moving part (dish, door, crane
//! top...), each joined to the body by a hinge or a slider with its stops,
//! so the parts can be posed and saved as Pose States.

use super::Editor;
use crate::assembly::mount::{Mount, joint_at};
use crate::assembly::{Axis, Frame, JointKind, Limits};
use crate::generators::buildings::rts::{self, Motion, RtsDamage};
use crate::scene::{BaseObject, ObjId, Shared};

impl Editor {
    /// True when the selection is one RTS building with moving parts.
    pub fn can_rig_rts(&self) -> bool {
        self.selected_rts().is_some_and(|(p, _)| !rts::build_split(&finished(&p), true).1.is_empty())
    }

    /// Rigs the selected RTS building (finished and intact). Returns the
    /// new part objects.
    pub fn rig_rts_parts(&mut self) -> Result<Vec<ObjId>, String> {
        let Some((p, mat)) = self.selected_rts() else {
            return Err("Select one RTS Base building".into());
        };
        let p = finished(&p);
        let (body, parts) = rts::build_split(&p, true);
        if parts.is_empty() {
            return Err(format!("{} has no moving parts", p.kind.label()));
        }
        self.checkpoint("Rig RTS Moving Parts");
        let body_id = self.scene.selected()[0];
        let o = &mut self.scene.objects[body_id];
        let (w, xf, label) = (o.world_matrix(), o.transform, o.name.clone());
        o.base = BaseObject::EditablePoly(Shared::new(body));
        o.evaluate();
        let mut ids = Vec::new();
        for part in &parts {
            let id = self.scene.add(BaseObject::EditablePoly(Shared::new(part.local_mesh())), w.transform_point3(part.pivot));
            let c = &mut self.scene.objects[id];
            c.name = format!("{label}_{}", part.name);
            c.transform.rotation = xf.rotation;
            c.transform.scale = xf.scale;
            c.material = mat;
            c.evaluate();
            let on = part.limits.is_some();
            let (min, max) = part.limits.unwrap_or((-180.0, 180.0));
            let limits = Limits { on, min, max };
            let kind = match part.motion {
                Motion::Turn => JointKind::Revolute { axis: Axis::Z, angle: 0.0, limits },
                Motion::Slide => JointKind::Slider { axis: Axis::Z, travel: 0.0, limits },
            };
            let at = Mount { obj: body_id, point: w.transform_point3(part.pivot), normal: w.transform_vector3(part.axis) };
            let f = |id| Frame::of(&self.scene.objects[id].transform);
            let j = joint_at(kind, (id, f(id)), (body_id, f(body_id)), &at);
            self.scene.add_joint(j)?;
            ids.push(id);
        }
        if !self.scene.assembly.grounded.contains(&body_id) {
            self.scene.assembly.grounded.push(body_id);
        }
        self.scene.solve_assembly();
        self.scene.select_only(Some(ids[0]));
        let names: Vec<_> = parts.iter().map(|m| m.name.as_str()).collect();
        self.status = format!("Rigged {} moving part(s): {}. Pose them, then Save Pose State", ids.len(), names.join(", "));
        Ok(ids)
    }
}

/// The building finished and intact (the only state with loose parts).
fn finished(p: &crate::generators::buildings::BuildingParams) -> crate::generators::buildings::BuildingParams {
    let mut p = p.clone();
    p.rts.progress = 1.0;
    p.rts.damage = RtsDamage::Intact;
    p
}

#[cfg(test)]
#[path = "tests_rts_rig.rs"]
mod tests;
