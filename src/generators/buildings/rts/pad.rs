//! The pad (raised concrete foundation slab) and the diorama ground tile.
//! The tile top is z = 0; the pad stands on it, and the body on the pad.
//! Neither is ever wrecked, so a destroyed building still marks its cells.

use super::super::{BuildingKind, BuildingParams};
use super::{GroundTile, PAD_H, QUAY_FRAC, WATER_Z, ids};
use crate::generators::kit::{self, Kit};
use bevy::math::{Vec2, Vec3};

/// Margin of pad around the footprint, and of tile around the pad.
/// The pad apron is wide enough for the scaffold and site crates.
pub const PAD_MARGIN: f32 = 1.8;
pub const TILE_MARGIN: f32 = 2.0;
/// Tile thickness (its earth sides show below z = 0).
pub const TILE_DEPTH: f32 = 0.6;

/// Half size of what may stand on the prefab: the tile, else the pad.
pub fn reach(p: &BuildingParams) -> Vec2 {
    let foot = Vec2::new(p.width.max(2.0), p.length.max(2.0)) * 0.5;
    foot + Vec2::splat(PAD_MARGIN + if p.rts.ground == GroundTile::None { 0.0 } else { TILE_MARGIN })
}

/// Adds the tile and the pad for `p`'s footprint.
pub fn build(kit: &mut Kit, p: &BuildingParams) {
    let r = &p.rts;
    let foot = Vec2::new(p.width.max(2.0), p.length.max(2.0)) * 0.5;
    let pad = foot + Vec2::splat(PAD_MARGIN);
    // A naval yard's front is water: the pad and tile stop at the quay.
    let quay = (p.kind == BuildingKind::NavalYard).then_some(foot.y * QUAY_FRAC);
    if r.ground != GroundTile::None {
        let tile = pad + Vec2::splat(TILE_MARGIN);
        let top = tile_top(r.ground);
        match quay {
            None => slab(kit, tile, tile - Vec2::splat(0.12), -TILE_DEPTH, 0.0, ids::EARTH, top),
            Some(q) => {
                let e = 0.12;
                slab_at(kit, (Vec2::new(-tile.x, -q), tile), (Vec2::new(-tile.x + e, -q), tile - Vec2::splat(e)), -TILE_DEPTH, 0.0, ids::EARTH, top);
                basin(kit, -tile, Vec2::new(tile.x, -q));
            }
        }
    } else if let Some(q) = quay {
        basin(kit, -pad, Vec2::new(pad.x, -q));
    }
    if r.pad {
        let inset = if r.bevel { 0.18 } else { 0.0 };
        let front = quay.map_or(-pad.y, |q| -q);
        let hi_front = if quay.is_some() { front } else { front + inset };
        slab_at(kit, (Vec2::new(-pad.x, front), pad), (Vec2::new(-pad.x + inset, hi_front), pad - Vec2::splat(inset)), 0.0, PAD_H, ids::CONCRETE, ids::CONCRETE);
        // Hazard-striped corner marks on the pad top.
        let z = PAD_H + 0.01;
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let y = if sy < 0.0 { front + inset + 0.4 } else { pad.y - inset - 0.4 };
            let c = Vec2::new(sx * (pad.x - inset - 0.4), y);
            kit.mat(ids::HAZARD).block((c - Vec2::splat(0.2)).extend(PAD_H), (c + Vec2::splat(0.2)).extend(z));
        }
    }
}

/// The tile's top material for a ground choice (not None).
pub fn tile_top(g: GroundTile) -> u16 {
    match g {
        GroundTile::Grass => ids::GRASS,
        GroundTile::Dirt => kit::ids::LOT,
        GroundTile::Sand => ids::SAND,
        GroundTile::Concrete => ids::CONCRETE,
        GroundTile::Snow => ids::SNOW,
        GroundTile::None => unreachable!("no tile"),
    }
}

/// A slab from `z0` (half size `lo`) to `z1` (half size `hi`): sides in
/// `side`, top in `top`, no bottom.
pub fn slab(kit: &mut Kit, lo: Vec2, hi: Vec2, z0: f32, z1: f32, side: u16, top: u16) {
    slab_at(kit, (-lo, lo), (-hi, hi), z0, z1, side, top);
}

/// A slab between two (min, max) rectangles at `z0` and `z1`.
pub fn slab_at(kit: &mut Kit, lo: (Vec2, Vec2), hi: (Vec2, Vec2), z0: f32, z1: f32, side: u16, top: u16) {
    let ring = |(a, b): (Vec2, Vec2), z: f32| [Vec3::new(a.x, a.y, z), Vec3::new(b.x, a.y, z), Vec3::new(b.x, b.y, z), Vec3::new(a.x, b.y, z)];
    let (a, b) = (ring(lo, z0), ring(hi, z1));
    let va = a.map(|p| kit.vtx(p));
    let vb = b.map(|p| kit.vtx(p));
    kit.mat(side);
    for i in 0..4 {
        let j = (i + 1) % 4;
        kit.face(&[va[i], va[j], vb[j], vb[i]]);
    }
    kit.mat(top).face(&vb);
}

/// The water in front of a quay: earth sides up to the surface at
/// `WATER_Z`, and a concrete quay wall (at `max.y`) up to the tile top.
fn basin(kit: &mut Kit, min: Vec2, max: Vec2) {
    slab_at(kit, (min, max), (min, max), -TILE_DEPTH, WATER_Z, ids::EARTH, kit::ids::WATER);
    kit.mat(ids::CONCRETE).block(Vec3::new(min.x, max.y - 0.02, WATER_Z - 0.2), Vec3::new(max.x, max.y + 0.25, 0.0));
}
