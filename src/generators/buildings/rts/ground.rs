//! Ground for field works (foxholes, pits, bunkers): the diorama tile, or
//! without one a small earth patch, with rectangular holes cut into it.
//! Field works stand straight on the ground; there is no pad.

use super::super::BuildingParams;
use super::pad::{TILE_DEPTH, TILE_MARGIN, PAD_MARGIN};
use super::{GroundTile, ids};
use crate::generators::kit::{self, Kit};
use bevy::math::{Vec2, Vec3};

/// A hole dug into the ground: (min, max) corners in plan, and depth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub min: Vec2,
    pub max: Vec2,
    pub depth: f32,
}

/// Margin of the earth patch round the footprint when there is no tile.
pub const PATCH_MARGIN: f32 = 0.8;
const PATCH_DEPTH: f32 = 0.25;

/// Adds the ground under a field work: the tile (its usual size), or, with
/// Ground Tile None, an earth patch only when there are holes to show.
pub fn build(kit: &mut Kit, p: &BuildingParams, holes: &[Hole]) {
    let foot = Vec2::new(p.width.max(2.0), p.length.max(2.0)) * 0.5;
    let (half, depth, top) = match p.rts.ground {
        GroundTile::None if holes.is_empty() => return,
        GroundTile::None => (foot + Vec2::splat(PATCH_MARGIN), PATCH_DEPTH, kit::ids::LOT),
        g => (foot + Vec2::splat(PAD_MARGIN + TILE_MARGIN), TILE_DEPTH, super::pad::tile_top(g)),
    };
    let inset = half - Vec2::splat(0.12);
    sides(kit, half, inset, -depth);
    let holes: Vec<Hole> = holes
        .iter()
        .map(|h| Hole { min: h.min.max(-inset + 0.05), max: h.max.min(inset - 0.05), depth: h.depth.min(3.0) })
        .filter(|h| h.max.x > h.min.x + 0.05 && h.max.y > h.min.y + 0.05 && h.depth > 0.01)
        .collect();
    top_with_holes(kit, inset, &holes, top);
    for h in &holes {
        pit(kit, h);
    }
}

/// Sloped earth sides from `half` at `z0` up to `inset` at z = 0.
fn sides(kit: &mut Kit, half: Vec2, inset: Vec2, z0: f32) {
    let ring = |h: Vec2, z: f32| [Vec3::new(-h.x, -h.y, z), Vec3::new(h.x, -h.y, z), Vec3::new(h.x, h.y, z), Vec3::new(-h.x, h.y, z)];
    let (a, b) = (ring(half, z0), ring(inset, 0.0));
    kit.mat(ids::EARTH);
    for i in 0..4 {
        let j = (i + 1) % 4;
        kit.quad(a[i], a[j], b[j], b[i]);
    }
}

/// The ground top, split on every hole edge, leaving the holes open.
fn top_with_holes(kit: &mut Kit, inset: Vec2, holes: &[Hole], top: u16) {
    let mut xs = vec![-inset.x, inset.x];
    let mut ys = vec![-inset.y, inset.y];
    for h in holes {
        xs.extend([h.min.x, h.max.x]);
        ys.extend([h.min.y, h.max.y]);
    }
    for v in [&mut xs, &mut ys] {
        v.sort_by(f32::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    }
    let grid: Vec<Vec<_>> = ys.iter().map(|&y| xs.iter().map(|&x| kit.vtx(Vec3::new(x, y, 0.0))).collect()).collect();
    kit.mat(top);
    for j in 0..ys.len() - 1 {
        for i in 0..xs.len() - 1 {
            let c = Vec2::new((xs[i] + xs[i + 1]) * 0.5, (ys[j] + ys[j + 1]) * 0.5);
            if holes.iter().any(|h| c.cmpgt(h.min).all() && c.cmplt(h.max).all()) {
                continue;
            }
            kit.face(&[grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]]);
        }
    }
}

/// A hole's earth walls (facing in) and its floor.
fn pit(kit: &mut Kit, h: &Hole) {
    let (a, b, z) = (h.min, h.max, -h.depth);
    let c = [Vec2::new(a.x, a.y), Vec2::new(b.x, a.y), Vec2::new(b.x, b.y), Vec2::new(a.x, b.y)];
    kit.mat(ids::EARTH);
    for i in 0..4 {
        let j = (i + 1) % 4;
        kit.quad(c[j].extend(0.0), c[i].extend(0.0), c[i].extend(z), c[j].extend(z));
    }
    kit.mat(kit::ids::LOT).quad(c[0].extend(z), c[1].extend(z), c[2].extend(z), c[3].extend(z));
}
