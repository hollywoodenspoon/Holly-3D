//! Build stages: each stage of a prefab is built into its own kit, then
//! Build Progress composes them, cutting the stage being built at a rising
//! level so half-built walls read (and capping the cut).

use super::super::BuildingParams;
use super::clip;
use super::moving::MovingPart;
use crate::generators::kit::{self, Kit};
use crate::mesh::EditablePoly;
use bevy::math::Vec2;
use rand_chacha::ChaCha8Rng;

/// Build stages, in order. Marked and Scaffold are temporary (gone when
/// complete); Team trim only appears on the finished building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Pad outline, corner stakes, site crates.
    Marked = 0,
    /// Slab and footings.
    Foundation,
    /// Steel or concrete frame (scaffold goes up round it).
    Frame,
    /// Walls rise behind the scaffold.
    Walls,
    /// Roof, roof clutter, doors and windows.
    Roof,
    /// Team-colour trim (complete only).
    Team,
    /// Scaffold and site crane (temporary, generated).
    Scaffold,
}

impl Stage {
    pub const ALL: [Stage; 7] = [Self::Marked, Self::Foundation, Self::Frame, Self::Walls, Self::Roof, Self::Team, Self::Scaffold];
    /// The four permanent stages that rise in turn.
    pub const RISING: [Stage; 4] = [Self::Foundation, Self::Frame, Self::Walls, Self::Roof];
}

/// One prefab's stage kits plus its parameters and RNG.
pub(crate) struct Site {
    kits: Vec<Kit>,
    pub p: BuildingParams,
    pub r: ChaCha8Rng,
    pub hx: f32,
    pub hy: f32,
    /// Centre and half size the scaffold wraps, when the body is not the
    /// whole footprint (a naval yard's shed).
    pub scaffold_box: Option<(Vec2, Vec2)>,
    /// Moving parts (`moving.rs`), part of the Roof stage.
    pub(crate) parts: Vec<super::moving::PartKit>,
    /// A field work (no pad, no scaffold; dug, revetted, then built).
    pub field: bool,
    /// Holes dug into the ground (field works), at full depth.
    pub holes: Vec<super::ground::Hole>,
}

impl Site {
    pub fn new(p: &BuildingParams, hx: f32, hy: f32) -> Self {
        let kits = Stage::ALL
            .iter()
            .map(|_| {
                let mut k = Kit::new();
                k.mid = true;
                k
            })
            .collect();
        Self { kits, p: p.clone(), r: kit::rng(p.seed, 0x5175 + p.kind as u64), hx, hy, scaffold_box: None, parts: Vec::new(), field: super::field::is_field(p.kind), holes: Vec::new() }
    }

    /// The kit a stage's parts go into.
    pub fn k(&mut self, s: Stage) -> &mut Kit {
        &mut self.kits[s as usize]
    }

    /// Height range (min, max z) of one stage's parts, if any.
    pub fn extent(&self, s: Stage) -> Option<(f32, f32)> {
        let mut lo = f32::MAX;
        let mut hi = f32::MIN;
        {
            for v in self.kits[s as usize].m.vertices.values() {
                lo = lo.min(v.position.z);
                hi = hi.max(v.position.z);
            }
        }
        (lo <= hi).then_some((lo, hi))
    }

    /// The body at Build Progress `progress` (0..=1). With `split` on a
    /// finished building the moving parts come back on their own; else
    /// they are merged into the Roof stage.
    pub fn compose(mut self, progress: f32, split: bool) -> (EditablePoly, Vec<MovingPart>) {
        let t = progress.clamp(0.0, 1.0);
        let done = t >= 1.0 - 1e-4;
        let parts: Vec<MovingPart> = std::mem::take(&mut self.parts).into_iter().map(|p| p.finish()).collect();
        let parts = if split && done {
            parts
        } else {
            parts.iter().for_each(|p| self.kits[Stage::Roof as usize].append(&p.mesh));
            Vec::new()
        };
        // 0..20 % marked out, then each rising stage takes a fifth.
        let s = t * 5.0;
        let cur = s.floor() as usize;
        let f = s - cur as f32;
        let mut out = Kit::new();
        let mut frame_cut = None;
        for (i, k) in self.kits.into_iter().enumerate() {
            let stage = Stage::ALL[i];
            let mut m = k.finish();
            match stage {
                Stage::Marked => {
                    if done {
                        continue;
                    }
                }
                Stage::Team => {
                    if !done {
                        continue;
                    }
                }
                Stage::Scaffold => {
                    // Up from the Frame stage; climbs ahead of the frame.
                    if done || cur < Stage::Frame as usize {
                        continue;
                    }
                    if let Some(h) = frame_cut {
                        clip::below(&mut m, h + 2.0, false);
                    }
                }
                _ => {
                    let n = stage as usize;
                    if !done && n > cur {
                        continue;
                    }
                    if !done && n == cur {
                        if f <= 1e-4 {
                            continue;
                        }
                        let Some(b) = m.bounds() else { continue };
                        let h = b.min.z + (b.max.z - b.min.z) * f;
                        clip::below(&mut m, h, true);
                        if stage == Stage::Frame {
                            frame_cut = Some(h);
                        }
                    }
                }
            }
            out.append(&m);
        }
        (out.finish(), parts)
    }
}
