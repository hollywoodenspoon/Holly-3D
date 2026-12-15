//! Shared RTS parts for the building templates: framed windows, doors with
//! a hazard-striped step, roof units, a flag mast and team-colour bands.
//! All take a wall-face frame from `kit::sides` (face at y = 0, facing -Y)
//! or world coordinates, as noted.

use super::ids;
use crate::generators::kit::Kit;
use bevy::math::{Vec2, Vec3};

/// A recessed pane in a dark-painted frame with a sill (wall frame).
pub fn window(k: &mut Kit, x: f32, z: f32, w: f32, h: f32, pane: u16) {
    let (l, r, t, d) = (x - w * 0.5, x + w * 0.5, 0.08, 0.08);
    k.mat(pane).quad(Vec3::new(l, 0.0, z), Vec3::new(r, 0.0, z), Vec3::new(r, 0.0, z + h), Vec3::new(l, 0.0, z + h));
    k.mat(ids::PAINT_DARK);
    k.block(Vec3::new(l - t, -d, z + h), Vec3::new(r + t, 0.0, z + h + t));
    k.block(Vec3::new(l - t, -d, z), Vec3::new(l, 0.0, z + h));
    k.block(Vec3::new(r, -d, z), Vec3::new(r + t, 0.0, z + h));
    k.block(Vec3::new(l - t * 1.5, -d * 2.0, z - t), Vec3::new(r + t * 1.5, 0.0, z));
    // Security bars.
    for i in 1..=2 {
        let bx = l + w * i as f32 / 3.0;
        k.block(Vec3::new(bx - 0.02, -d * 0.6, z), Vec3::new(bx + 0.02, -d * 0.3, z + h));
    }
}

/// A steel door (`w` x `h`) with a frame, a step and a hazard edge (wall
/// frame). Returns the door leaf's hinge-side bottom corner for a joint.
pub fn door(k: &mut Kit, x: f32, w: f32, h: f32) -> Vec3 {
    let (l, r) = (x - w * 0.5, x + w * 0.5);
    k.mat(ids::PAINT_DARK).block(Vec3::new(l, -0.06, 0.0), Vec3::new(r, 0.0, h));
    k.mat(ids::CONCRETE);
    k.block(Vec3::new(l - 0.12, -0.12, h), Vec3::new(r + 0.12, 0.0, h + 0.14));
    k.block(Vec3::new(l - 0.12, -0.12, 0.0), Vec3::new(l, 0.0, h));
    k.block(Vec3::new(r, -0.12, 0.0), Vec3::new(r + 0.12, 0.0, h));
    k.block(Vec3::new(l - 0.3, -0.7, -0.2), Vec3::new(r + 0.3, 0.0, 0.0));
    k.mat(ids::HAZARD).block(Vec3::new(l - 0.3, -0.72, -0.05), Vec3::new(r + 0.3, -0.62, 0.01));
    Vec3::new(l, -0.06, 0.0)
}

/// A boxy roof unit (air handler) with a fan grille, in world coordinates.
pub fn roof_unit(k: &mut Kit, c: Vec2, z: f32, half: Vec2, h: f32) {
    k.mat(ids::PAINT_DARK).block((c - half).extend(z), (c + half).extend(z + h));
    let g = half.min_element() * 0.7;
    k.mat(ids::SCAFFOLD).block((c - Vec2::splat(g)).extend(z + h), (c + Vec2::splat(g)).extend(z + h + 0.06));
    k.mat(ids::PAINT_DARK).block((c - Vec2::splat(0.08)).extend(z + h), (c + Vec2::splat(0.08)).extend(z + h + 0.12));
}

/// A parapet band round a roof of half size `half` at `z` (world, centred on `c`).
pub fn parapet(k: &mut Kit, c: Vec2, half: Vec2, z: f32, h: f32, t: f32, id: u16) {
    let (hx, hy) = (half.x, half.y);
    k.mat(id);
    k.block(Vec3::new(c.x - hx, c.y - hy, z), Vec3::new(c.x + hx, c.y - hy + t, z + h));
    k.block(Vec3::new(c.x - hx, c.y + hy - t, z), Vec3::new(c.x + hx, c.y + hy, z + h));
    k.block(Vec3::new(c.x - hx, c.y - hy + t, z), Vec3::new(c.x - hx + t, c.y + hy - t, z + h));
    k.block(Vec3::new(c.x + hx - t, c.y - hy + t, z), Vec3::new(c.x + hx, c.y + hy - t, z + h));
}

/// A mast at `at` (world) `h` tall; the flag itself is returned separately
/// via `flag` so it can go into the team-trim stage.
pub fn mast(k: &mut Kit, at: Vec2, h: f32) {
    k.mat(ids::CONCRETE).block((at - Vec2::splat(0.35)).extend(0.0), (at + Vec2::splat(0.35)).extend(0.25));
    k.mat(ids::SCAFFOLD).frustum(at.extend(0.25), 0.07, 0.045, h, 6, true);
    k.frustum(at.extend(h + 0.25), 0.09, 0.09, 0.12, 6, true);
}

/// A team-colour flag on a mast from `mast` (world).
pub fn flag(k: &mut Kit, at: Vec2, h: f32) {
    let top = h + 0.1;
    k.mat(ids::TEAM).block(Vec3::new(at.x + 0.07, at.y - 0.015, top - 0.9), Vec3::new(at.x + 1.5, at.y + 0.015, top));
}
