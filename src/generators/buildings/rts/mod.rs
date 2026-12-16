//! RTS Base prefabs (`docs/plans/rts-base-prefabs.md`): buildings on a
//! raised pad and an optional diorama ground tile, in one of three neutral
//! military faction looks with team-colour areas (Material ID 64), that
//! build up in five steps behind scaffolding and wreck through the five RTS
//! damage states. Effect points mark where a game spawns fire and smoke.

mod airfield;
mod barracks;
mod clip;
mod command;
mod effects;
mod factory;
mod field;
mod field_damage;
mod fparts;
mod ground;
mod helipad;
mod moving;
mod naval;
mod pad;
mod parts;
mod power;
mod radar;
mod refinery;
mod repair;
mod scaffold;
mod silo;
mod site;
mod techlab;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_r2a;
#[cfg(test)]
mod tests_r2b;
#[cfg(test)]
mod tests_r4a;
#[cfg(test)]
mod tests_r4h;
#[cfg(test)]
mod tests_r4n;
#[cfg(test)]
mod tests_moving;
#[cfg(test)]
mod tests_r5;
#[cfg(test)]
mod tests_r5a;
#[cfg(test)]
mod tests_r5b;
#[cfg(test)]
mod tests_r5c;

pub use effects::{EffectKind, EffectPoint};
pub use field::is_field;
pub use ground::Hole;
pub use pad::{PAD_MARGIN, TILE_MARGIN};
pub use moving::{Motion, MovingPart};
pub use site::Stage;

/// Build Steps the rollout offers and Export RTS States writes (plus step 0).
pub const BUILD_STEPS: u32 = 5;
/// Naval Yard: the quay line (fraction of the half length, from the
/// centre) and the water surface (below the tile top).
pub const QUAY_FRAC: f32 = 0.1;
pub const WATER_Z: f32 = -0.45;

use super::{BuildingKind, BuildingParams};
use crate::generators::kit::{self, Kit};
use crate::generators::ruin::{self, DestructionLevel};
use crate::mesh::EditablePoly;
use bevy::math::Vec3;

/// RTS Material IDs (after the 29 Settlement IDs) and the team colour.
pub mod ids {
    /// Main faction paint (walls, doors, crates).
    pub const PAINT: u16 = 30;
    /// Dark faction paint (frames, bands, roof kit).
    pub const PAINT_DARK: u16 = 31;
    /// Pad and bunker concrete.
    pub const CONCRETE: u16 = 32;
    /// Canvas tarps and covers.
    pub const CANVAS: u16 = 33;
    /// Hazard yellow (stripes, marker paint, stakes).
    pub const HAZARD: u16 = 34;
    /// Galvanised scaffold tube.
    pub const SCAFFOLD: u16 = 35;
    /// Scaffold boards and site timber.
    pub const PLANKS: u16 = 36;
    /// Ground tile tops: grass, sand, snow.
    pub const GRASS: u16 = 37;
    pub const SAND: u16 = 38;
    pub const SNOW: u16 = 39;
    /// Ground tile sides (cut earth).
    pub const EARTH: u16 = 40;
    /// Highest RTS ID below the team colour.
    pub const MAX: u16 = 40;
    /// Team colour: the game recolours these polygons per player.
    pub const TEAM: u16 = 64;
}

/// Faction look: which pack the prefab gets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Faction {
    #[default]
    Olive,
    Desert,
    Urban,
}

impl Faction {
    pub const ALL: [Faction; 3] = [Self::Olive, Self::Desert, Self::Urban];
    pub fn label(self) -> &'static str {
        match self {
            Self::Olive => "Olive Drab",
            Self::Desert => "Desert Tan",
            Self::Urban => "Urban Grey",
        }
    }
    pub fn pack(self) -> crate::materials::MultiPreset {
        use crate::materials::MultiPreset as M;
        match self {
            Self::Olive => M::RtsOlive,
            Self::Desert => M::RtsDesert,
            Self::Urban => M::RtsUrban,
        }
    }
}

/// The five RTS damage states.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RtsDamage {
    #[default]
    Intact,
    Damaged,
    Heavy,
    Destroyed,
    Rubble,
}

impl RtsDamage {
    pub const ALL: [RtsDamage; 5] = [Self::Intact, Self::Damaged, Self::Heavy, Self::Destroyed, Self::Rubble];
    pub fn label(self) -> &'static str {
        match self {
            Self::Intact => "Intact",
            Self::Damaged => "Damaged",
            Self::Heavy => "Heavily Damaged",
            Self::Destroyed => "Destroyed",
            Self::Rubble => "Rubble",
        }
    }
    /// The Ruin level that wrecks the body.
    pub fn level(self) -> DestructionLevel {
        match self {
            Self::Intact => DestructionLevel::Intact,
            Self::Damaged => DestructionLevel::Light,
            Self::Heavy => DestructionLevel::Heavy,
            Self::Destroyed => DestructionLevel::Ruin,
            Self::Rubble => DestructionLevel::Rubble,
        }
    }
    /// Team trim burns off from Destroyed on.
    pub fn burns_trim(self) -> bool {
        matches!(self, Self::Destroyed | Self::Rubble)
    }
}

/// Diorama ground tile under the pad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GroundTile {
    None,
    #[default]
    Grass,
    Dirt,
    Sand,
    Concrete,
    Snow,
}

impl GroundTile {
    pub const ALL: [GroundTile; 6] = [Self::None, Self::Grass, Self::Dirt, Self::Sand, Self::Concrete, Self::Snow];
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None (pad only)",
            Self::Grass => "Grass",
            Self::Dirt => "Dirt",
            Self::Sand => "Sand",
            Self::Concrete => "Concrete",
            Self::Snow => "Snow",
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct RtsParams {
    pub faction: Faction,
    /// Build Progress 0..=1 (the UI shows 0..100 %); 1 is complete.
    pub progress: f32,
    pub damage: RtsDamage,
    pub ground: GroundTile,
    /// `[✓] Pad`: the raised foundation slab.
    pub pad: bool,
    /// `[✓] Bevelled Pad Edge`.
    pub bevel: bool,
    /// Storage Silo fill level 0..=1 (the sight gauge and open hatch show it).
    pub fill: f32,
}

impl Default for RtsParams {
    fn default() -> Self {
        Self { faction: Faction::Olive, progress: 1.0, damage: RtsDamage::Intact, ground: GroundTile::Grass, pad: true, bevel: true, fill: 0.6 }
    }
}

impl RtsParams {
    /// Build Progress for Build Step `step` of `steps` (step `steps` is complete).
    pub fn step_progress(step: u32, steps: u32) -> f32 {
        (step as f32 / steps.max(1) as f32).clamp(0.0, 1.0)
    }
}

/// Pad slab height; the body stands on it.
pub const PAD_H: f32 = 0.35;

/// The prefab: ground tile, pad and the staged, damaged body.
pub fn build(p: &BuildingParams) -> EditablePoly {
    build_split(p, false).0
}

/// The prefab, and with `split` on a finished, intact building its moving
/// parts on their own (left out of the mesh). Otherwise the list is empty
/// and the parts stay in the mesh.
pub fn build_split(p: &BuildingParams, split: bool) -> (EditablePoly, Vec<MovingPart>) {
    let split = split && p.rts.damage == RtsDamage::Intact;
    let (body, _, parts, holes) = body(p, split);
    let mut kit = Kit::new();
    kit.append(&body);
    if field::is_field(p.kind) {
        ground::build(&mut kit, p, &holes);
    } else {
        pad::build(&mut kit, p);
    }
    (kit.finish(), parts)
}

/// Effect points for the current damage state (on the wrecked body).
pub fn effect_points(p: &BuildingParams) -> Vec<EffectPoint> {
    let (body, foot, _, _) = body(p, false);
    effects::points(&body, foot, p)
}

/// The staged body, lifted onto the pad and wrecked, its footprint half
/// size, and (with `split`) its moving parts.
fn body(p: &BuildingParams, split: bool) -> (EditablePoly, bevy::math::Vec2, Vec<MovingPart>, Vec<Hole>) {
    let hx = p.width.max(2.0) * 0.5;
    let hy = p.length.max(2.0) * 0.5;
    let mut s = site::Site::new(p, hx, hy);
    use BuildingKind as K;
    match p.kind {
        K::CommandCentre => command::build(&mut s),
        K::BasePowerPlant => power::build(&mut s),
        K::VehicleFactory => factory::build(&mut s),
        K::OreRefinery => refinery::build(&mut s),
        K::StorageSilo => silo::build(&mut s),
        K::RadarCentre => radar::build(&mut s),
        K::Airfield => airfield::build(&mut s),
        K::Helipad => helipad::build(&mut s),
        K::NavalYard => naval::build(&mut s),
        K::TechLab => techlab::build(&mut s),
        K::RepairBay => repair::build(&mut s),
        k if field::is_field(k) => field::build(&mut s),
        _ => barracks::build(&mut s),
    }
    scaffold::build(&mut s);
    let dug = field::dug(p.rts.progress);
    let holes: Vec<Hole> = std::mem::take(&mut s.holes).into_iter().map(|h| Hole { depth: h.depth * dug, ..h }).collect();
    let (mut m, mut parts) = s.compose(p.rts.progress, split);
    if p.rts.pad && !field::is_field(p.kind) {
        let lift = bevy::math::Mat4::from_translation(Vec3::Z * PAD_H);
        m.vertices.values_mut().for_each(|v| v.position = lift.transform_point3(v.position));
        parts.iter_mut().for_each(|q| q.transform(lift));
    }
    let r = &p.rts;
    if r.damage.burns_trim() {
        m.polygons.values_mut().filter(|q| q.material_id == ids::TEAM).for_each(|q| q.material_id = kit::ids::CHARRED);
    }
    if field::is_field(p.kind) {
        field_damage::apply(&mut m, r.damage, p.seed, bevy::math::Vec2::new(hx, hy), &holes);
    } else {
        let rp = ruin::RuinParams { level: r.damage.level(), ..p.ruin.clone() };
        ruin::apply(&mut m, &rp, false);
    }
    if r.damage != RtsDamage::Intact {
        // Debris thrown past the tile (or the pad) would float: drop it.
        let lim = pad::reach(p) + bevy::math::Vec2::splat(0.2);
        let out: Vec<_> = m.polygons.keys().filter(|&q| {
            let c = m.poly_centroid(q);
            c.x.abs() > lim.x || c.y.abs() > lim.y
        }).collect();
        out.into_iter().for_each(|q| _ = m.polygons.remove(q));
        m.remove_isolated_vertices();
        m.finalize();
    }
    (m, bevy::math::Vec2::new(hx, hy), parts, holes)
}

impl BuildingParams {
    /// The material pack this prefab wants: the faction pack for RTS Base
    /// prefabs, else the Settlement pack in the chosen style.
    pub fn pack(&self) -> crate::materials::MultiPreset {
        if self.kind.category() == super::Category::Rts { self.rts.faction.pack() } else { self.style.pack() }
    }
}
