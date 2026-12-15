//! Pose States: named snapshots of a jointed model's pose (every joint
//! value plus every part's place), and the Turret / Main Gun flags that
//! Export States uses to split a mech into body, turret and gun.

use super::JointKind;
use crate::scene::{ObjId, Scene, Xform};

/// One saved pose of every jointed part in the scene.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PoseState {
    pub name: String,
    /// Each jointed part's transform.
    pub parts: Vec<(ObjId, Xform)>,
    /// Each joint's value, keyed by (child, parent).
    pub joints: Vec<(ObjId, ObjId, JointKind)>,
}

impl Scene {
    /// Every part that takes part in a joint, in first-seen order.
    pub fn jointed_parts(&self) -> Vec<ObjId> {
        let mut v: Vec<ObjId> = vec![];
        for j in &self.assembly.joints {
            for id in [j.parent, j.child] {
                if !v.contains(&id) && self.objects.contains_key(id) {
                    v.push(id);
                }
            }
        }
        v
    }

    /// The current pose under `name`.
    pub fn capture_pose(&self, name: &str) -> PoseState {
        PoseState {
            name: name.to_string(),
            parts: self.jointed_parts().into_iter().map(|id| (id, self.objects[id].transform)).collect(),
            joints: self.assembly.joints.iter().map(|j| (j.child, j.parent, j.kind.clone())).collect(),
        }
    }

    /// Puts every part back where `p` saved it. Parts or joints deleted
    /// since are skipped; parts added since keep their place.
    pub fn apply_pose(&mut self, p: &PoseState) {
        for (id, x) in &p.parts {
            if let Some(o) = self.objects.get_mut(*id) {
                o.transform = *x;
            }
        }
        for (c, par, kind) in &p.joints {
            if let Some(j) = self.assembly.joints.iter_mut().find(|j| j.child == *c && j.parent == *par) {
                j.kind = kind.clone();
            }
        }
        // Read every joint from the restored places, not as direct edits.
        for j in &mut self.assembly.joints {
            j.posed = None;
        }
        self.solve_assembly();
    }

    /// The top of `id`'s joint chain (the mech's root part).
    pub fn joint_root(&self, id: ObjId) -> ObjId {
        let mut at = id;
        for _ in 0..=self.assembly.joints.len() {
            match self.assembly.parent_of(at) {
                Some(p) => at = p,
                None => break,
            }
        }
        at
    }

    /// A unique name such as "State 3".
    pub fn next_pose_name(&self) -> String {
        (1..).map(|n| format!("State {n}")).find(|n| !self.assembly.poses.iter().any(|p| &p.name == n)).unwrap_or_default()
    }
}
