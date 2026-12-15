//! Export States: a mech (a jointed model with a flagged Turret and,
//! optionally, a Main Gun) as glTF nodes `body`, `turret` and `gun`
//! (the gun a child of the turret). Each node's origin sits on its
//! joint's pivot, and team-colour faces share one `teamcolor` material.

use super::{MatInfo, MeshItem};
use crate::assembly::{Frame, JointKind};
use crate::materials::MatId;
use crate::mesh::EditablePoly;
use crate::scene::{ObjId, Scene};
use bevy::math::{Mat4, Quat, Vec3};
use std::collections::HashMap;

/// Material ID reserved for hand-marked team-colour faces.
pub const TEAM_ID: u16 = 64;
/// Name of the shared team-colour material in exported files.
pub const TEAM_MAT: &str = "teamcolor";

/// Which parts go into which exported node.
#[derive(Clone, Debug, PartialEq)]
pub struct MechSplit {
    pub root: ObjId,
    pub turret_part: ObjId,
    pub gun_part: Option<ObjId>,
    pub body: Vec<ObjId>,
    pub turret: Vec<ObjId>,
    pub gun: Vec<ObjId>,
}

/// A joint pivot in world space: where it is and the axis it turns on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pivot {
    pub at: Vec3,
    pub axis: Vec3,
    /// Joint stops in degrees, when on.
    pub limits: Option<(f32, f32)>,
}

impl Scene {
    /// Splits the mech carrying the flagged Turret into body / turret / gun.
    pub fn mech_split(&self) -> Result<MechSplit, String> {
        let a = &self.assembly;
        let t = a.turret.filter(|t| self.objects.contains_key(*t)).ok_or("Flag a part as Turret first (Pivot tab > Pose States)")?;
        let g = a.gun.filter(|g| self.objects.contains_key(*g) && *g != t);
        if g.is_some_and(|g| !a.is_ancestor(t, g)) {
            return Err("The Main Gun must be carried by the Turret (joined to it)".into());
        }
        let root = self.joint_root(t);
        if root == t {
            return Err("The Turret needs a joint to the body".into());
        }
        let tree = |id: ObjId| std::iter::once(id).chain(a.descendants(id)).collect::<Vec<_>>();
        let gun = g.map(tree).unwrap_or_default();
        let turret: Vec<ObjId> = tree(t).into_iter().filter(|x| !gun.contains(x)).collect();
        let body = tree(root).into_iter().filter(|x| !turret.contains(x) && !gun.contains(x)).collect();
        Ok(MechSplit { root, turret_part: t, gun_part: g, body, turret, gun })
    }

    /// The pivot of the joint placing `id` (its own pivot if it has none).
    pub fn joint_pivot(&self, id: ObjId) -> Pivot {
        let own = Frame::of(&self.objects[id].transform);
        let Some(j) = self.assembly.joint_of(id).map(|i| &self.assembly.joints[i]) else {
            return Pivot { at: own.pos, axis: own.rot * Vec3::Z, limits: None };
        };
        let w = own * j.child_frame;
        let (axis, limits) = match &j.kind {
            JointKind::Revolute { axis, limits, .. } => (w.rot * axis.vec(), limits.on.then_some((limits.min, limits.max))),
            _ => (w.rot * Vec3::Z, None),
        };
        Pivot { at: w.pos, axis: axis.normalize_or(Vec3::Z), limits }
    }

    /// The mech's ground frame: under the root pivot at scene Z = 0,
    /// turned with the root about Z only.
    pub fn mech_frame(&self, split: &MechSplit) -> Mat4 {
        let r = &self.objects[split.root].transform;
        let x = r.rotation * Vec3::X;
        Mat4::from_rotation_translation(Quat::from_rotation_z(x.y.atan2(x.x)), Vec3::new(r.translation.x, r.translation.y, 0.0))
    }

    /// The `body`, `turret` and `gun` items (gun absent without a Main
    /// Gun) and each item's parent index, posed as the scene is now.
    pub fn mech_items(&self, split: &MechSplit, ground: Mat4) -> (Vec<MeshItem>, Vec<Option<usize>>) {
        let mut table = MatTable::default();
        let node = |id: ObjId| {
            let at = self.joint_pivot(id).at;
            Mat4::from_rotation_translation(self.objects[id].transform.rotation, at)
        };
        let nt = node(split.turret_part);
        let mut items = vec![
            ("body", self.group_mesh(&split.body, ground.inverse(), &mut table), Mat4::IDENTITY),
            ("turret", self.group_mesh(&split.turret, nt.inverse(), &mut table), ground.inverse() * nt),
        ];
        let mut parents = vec![None, None];
        if let Some(g) = split.gun_part {
            let ng = node(g);
            items.push(("gun", self.group_mesh(&split.gun, ng.inverse(), &mut table), nt.inverse() * ng));
            parents.push(Some(1));
        }
        let items = items
            .into_iter()
            .map(|(name, mesh, transform)| MeshItem { name: name.into(), mesh, transform, materials: table.infos.clone() })
            .collect();
        (items, parents)
    }

    /// Visible geometry of `ids` merged into the space `inv` maps world to.
    fn group_mesh(&self, ids: &[ObjId], inv: Mat4, table: &mut MatTable) -> EditablePoly {
        let mut out = EditablePoly::new();
        for &id in ids {
            let o = &self.objects[id];
            if o.is_helper() || o.hidden || o.evaluated_mesh.polygons.is_empty() {
                continue;
            }
            let mut m = (*o.evaluated_mesh).clone();
            m.transform(o.offset);
            for p in m.polygons.values_mut() {
                p.material_id = table.id_for(self, o.material, p.material_id.max(1));
            }
            out.append(&m, inv * o.transform.matrix());
        }
        out
    }
}

/// Merged material list: one entry per (material, sub-material ID) and a
/// single shared entry for every team-colour face.
#[derive(Default)]
struct MatTable {
    infos: Vec<MatInfo>,
    /// `None` = team colour.
    index: HashMap<Option<(Option<MatId>, u16)>, u16>,
}

impl MatTable {
    fn id_for(&mut self, s: &Scene, mat: Option<MatId>, raw: u16) -> u16 {
        let m = mat.and_then(|m| s.materials.mats.get(m)).map(|m| m.for_id(raw));
        let team = raw == TEAM_ID || m.is_some_and(|m| m.team_colour);
        let key = (!team).then_some((mat, raw));
        if let Some(&i) = self.index.get(&key) {
            return i;
        }
        let info = match (team, m) {
            (true, _) => MatInfo { name: TEAM_MAT.into(), base_color: [0.8, 0.1, 0.1], roughness: 0.5, ..Default::default() },
            (false, Some(m)) => MatInfo::from_material(m),
            (false, None) => MatInfo { name: format!("Material_ID{raw}"), ..Default::default() },
        };
        self.infos.push(info);
        let i = self.infos.len() as u16;
        self.index.insert(key, i);
        i
    }
}
