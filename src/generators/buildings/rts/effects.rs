//! Effect points: where a game spawns its own fire, smoke and sparks on a
//! damaged RTS prefab. Sampled from the upward-facing surfaces of the
//! wrecked body (deterministic per seed); none on an intact building.

use super::super::BuildingParams;
use super::{PAD_H, RtsDamage};
use crate::generators::kit;
use crate::mesh::EditablePoly;
use bevy::math::{Vec2, Vec3};
use rand::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EffectKind {
    Fire,
    Smoke,
    Sparks,
}

impl EffectKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fire => "fire",
            Self::Smoke => "smoke",
            Self::Sparks => "sparks",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EffectPoint {
    pub kind: EffectKind,
    pub pos: Vec3,
}

/// (fire, smoke, sparks) counts per damage state.
fn counts(d: RtsDamage) -> (usize, usize, usize) {
    match d {
        RtsDamage::Intact => (0, 0, 0),
        RtsDamage::Damaged => (0, 1, 0),
        RtsDamage::Heavy => (2, 2, 1),
        RtsDamage::Destroyed => (3, 3, 1),
        RtsDamage::Rubble => (1, 2, 0),
    }
}

pub fn points(body: &EditablePoly, foot: Vec2, p: &BuildingParams) -> Vec<EffectPoint> {
    let (fire, smoke, sparks) = counts(p.rts.damage);
    if fire + smoke + sparks == 0 {
        return vec![];
    }
    // Upward faces of the body, highest first so smoke rises off the top.
    let mut tops: Vec<Vec3> = body
        .polygons
        .keys()
        .filter(|&pid| {
            let n = body.poly_normal_raw(pid);
            n.length_squared() > 1e-6 && n.normalize().z > 0.7
        })
        .map(|pid| body.poly_centroid(pid))
        .filter(|c| c.x.abs() <= foot.x + 1.0 && c.y.abs() <= foot.y + 1.0)
        .collect();
    tops.sort_by(|a, b| b.z.total_cmp(&a.z).then(a.x.total_cmp(&b.x)).then(a.y.total_cmp(&b.y)));
    let base = if p.rts.pad { PAD_H } else { 0.0 };
    if tops.is_empty() {
        tops.push(Vec3::new(0.0, 0.0, base));
    }
    let mut r = kit::rng(p.ruin.seed ^ p.seed, 0xEFF3);
    let mut out = Vec::with_capacity(fire + smoke + sparks);
    let high = tops.len().div_ceil(3).max(1);
    for (kind, n) in [(EffectKind::Smoke, smoke), (EffectKind::Fire, fire), (EffectKind::Sparks, sparks)] {
        for _ in 0..n {
            // Smoke from the high third, fire and sparks from anywhere.
            let pool = if kind == EffectKind::Smoke { high } else { tops.len() };
            let mut at = tops[r.gen_range(0..pool)];
            // Keep points apart so effects do not stack.
            for _ in 0..6 {
                if out.iter().all(|e: &EffectPoint| e.pos.distance(at) > 1.2) {
                    break;
                }
                at = tops[r.gen_range(0..tops.len())];
            }
            out.push(EffectPoint { kind, pos: at + Vec3::Z * 0.05 });
        }
    }
    out
}
