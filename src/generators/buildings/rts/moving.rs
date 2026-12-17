//! Moving parts: a radar dish, a roller door, a crane's turning top. Each
//! is built into its own kit with a pivot, an axis and stops, so Export RTS
//! States can write it as its own node and the game can turn or slide it.
//! A plain build merges them back into the body (Roof stage).

use super::site::{Site, Stage};
use crate::generators::kit::Kit;
use crate::mesh::EditablePoly;
use bevy::math::{Mat4, Vec3};

/// How a moving part moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// Turns about its axis (dish, crane top, arm turntable).
    Turn,
    /// Slides along its axis (roller door, hangar door leaf).
    Slide,
}

impl Motion {
    pub fn label(self) -> &'static str {
        match self {
            Motion::Turn => "turn",
            Motion::Slide => "slide",
        }
    }
}

/// One moving part of a finished building. Positions are in body space
/// (the mesh is not moved to its pivot); `limits` are degrees for Turn
/// and metres for Slide, from the pose it was built in. None turns freely.
#[derive(Clone, Debug)]
pub struct MovingPart {
    pub name: String,
    pub motion: Motion,
    pub pivot: Vec3,
    pub axis: Vec3,
    pub limits: Option<(f32, f32)>,
    pub mesh: EditablePoly,
}

impl MovingPart {
    /// Moves the part (mesh and pivot) by `m`.
    pub fn transform(&mut self, m: Mat4) {
        self.mesh.vertices.values_mut().for_each(|v| v.position = m.transform_point3(v.position));
        self.pivot = m.transform_point3(self.pivot);
        self.axis = m.transform_vector3(self.axis).normalize_or_zero();
    }

    /// The mesh with its pivot at the origin (for a node placed at `pivot`).
    pub fn local_mesh(&self) -> EditablePoly {
        let mut m = self.mesh.clone();
        m.vertices.values_mut().for_each(|v| v.position -= self.pivot);
        m
    }
}

/// A part under construction (its kit is still open).
pub(crate) struct PartKit {
    pub name: String,
    pub motion: Motion,
    pub pivot: Vec3,
    pub axis: Vec3,
    pub limits: Option<(f32, f32)>,
    pub kit: Kit,
}

impl PartKit {
    pub fn finish(self) -> MovingPart {
        let PartKit { name, motion, pivot, axis, limits, kit } = self;
        MovingPart { name, motion, pivot, axis, limits, mesh: kit.finish() }
    }
}

impl Site {
    /// Builds a moving part with `f`, in the same frame as the Roof stage
    /// (`pivot` and `axis` are in that frame too).
    pub fn part(&mut self, name: &str, motion: Motion, pivot: Vec3, axis: Vec3, limits: Option<(f32, f32)>, f: impl FnOnce(&mut Kit)) {
        let xf = self.k(Stage::Roof).xf;
        let mut kit = Kit::new();
        kit.mid = true;
        kit.xf = xf;
        f(&mut kit);
        let (pivot, axis) = (xf.transform_point3(pivot), xf.transform_vector3(axis).normalize_or_zero());
        self.parts.push(PartKit { name: name.into(), motion, pivot, axis, limits, kit });
    }
}
