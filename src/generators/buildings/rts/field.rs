//! Field works (RTS Base wave 3): sandbags, barriers, pillboxes, pits,
//! wire, towers and gun positions. They stand straight on the ground with
//! no pad or scaffold; holes go below z = 0 (`Site::hole`, `ground.rs`).
//!
//! The build stages mean, for a field work:
//! - Marked: tape and stakes along the line (generated).
//! - Foundation: digging; holes open from 20 % to 40 % (half then full
//!   depth), with spoil heaps and berms.
//! - Frame: revetment, shuttering, pickets, steel frames.
//! - Walls: the main body (sandbag courses, concrete, wire coils).
//! - Roof: fittings (sandbag lip, nets, weapons, lights, aerials).
//! - Team: team-colour trim (complete only).

mod aa_pit;
mod base_gate;
mod blast_barriers;
mod bunker;
mod checkpoint;
mod foxhole;
mod guard_tower;
mod gun_emplacement;
mod mg_nest;
mod mortar_pit;
mod pillbox;
mod razor_wire;
mod revetment;
mod sandbags;
mod searchlight_tower;
mod t_walls;
mod tank_barriers;

use super::super::BuildingKind;
use super::ground::Hole;
use super::site::Site;
use bevy::math::Vec2;

/// Builds the field work `s.p.kind`.
pub fn build(s: &mut Site) {
    use BuildingKind as K;
    match s.p.kind {
        K::BlastBarriers => blast_barriers::build(s),
        K::TWalls => t_walls::build(s),
        K::Pillbox => pillbox::build(s),
        K::Bunker => bunker::build(s),
        K::Foxhole => foxhole::build(s),
        K::RazorWire => razor_wire::build(s),
        K::TankBarriers => tank_barriers::build(s),
        K::MgNest => mg_nest::build(s),
        K::MortarPit => mortar_pit::build(s),
        K::VehicleRevetment => revetment::build(s),
        K::Checkpoint => checkpoint::build(s),
        K::BaseGate => base_gate::build(s),
        K::GuardTower => guard_tower::build(s),
        K::SearchlightTower => searchlight_tower::build(s),
        K::GunEmplacement => gun_emplacement::build(s),
        K::AaPit => aa_pit::build(s),
        _ => sandbags::build(s),
    }
}

/// The first field-work kind; every kind from here on is a field work.
pub const FIRST: BuildingKind = BuildingKind::SandbagLine;

pub fn is_field(kind: BuildingKind) -> bool {
    kind as usize >= FIRST as usize
}

impl Site {
    /// Digs a rectangular hole `depth` metres deep (min, max in plan).
    pub fn hole(&mut self, min: Vec2, max: Vec2, depth: f32) {
        self.holes.push(Hole { min: min.min(max), max: max.max(min), depth });
    }
}

/// How far dug the holes are at Build Progress `t`: none while marked
/// out, then half depth, full depth by 40 %.
pub fn dug(t: f32) -> f32 {
    (t * 5.0 - 1.0).clamp(0.0, 1.0)
}
