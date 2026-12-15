//! RTS Base faction packs: the Settlement IDs 1..=29, the RTS IDs 30..=40
//! (`generators::buildings::rts::ids`) in one of three neutral military
//! looks, and ID 64, the Team Coloured sub-material a game recolours.

use super::multi::{MultiSub, SubMaterial};
use super::{Material, library};

/// (label, library item, colour, metallic, roughness) for IDs 30..=40;
/// `None` colours take the faction's paint.
type Row = (&'static str, &'static str, Option<[f32; 3]>, f32, f32);

const ROWS: [Row; 11] = [
    ("Faction Paint", "", None, 0.1, 0.62),
    ("Faction Paint Dark", "", None, 0.15, 0.55),
    ("Pad Concrete", "Weathered Concrete Wall", Some([0.56, 0.55, 0.52]), 0.0, 0.9),
    ("Canvas / Tarp", "Canvas", None, 0.0, 0.95),
    ("Hazard Yellow", "", Some([0.9, 0.7, 0.1]), 0.0, 0.55),
    ("Scaffold Tube", "Galvanised Steel", Some([0.66, 0.68, 0.68]), 0.9, 0.45),
    ("Scaffold Boards / Timber", "Weathered Wood", Some([0.5, 0.38, 0.24]), 0.0, 0.85),
    ("Ground Grass", "Patchy Grass", Some([0.3, 0.42, 0.15]), 0.0, 0.9),
    ("Ground Sand", "Desert Sand", Some([0.84, 0.64, 0.4]), 0.0, 0.9),
    ("Ground Snow", "Packed Snow", Some([0.85, 0.87, 0.9]), 0.0, 0.5),
    ("Tile Earth Sides", "Clay Soil", Some([0.42, 0.32, 0.24]), 0.0, 0.95),
];

/// (name, paint, dark paint, canvas, default team colour).
type Look = (&'static str, [f32; 3], [f32; 3], [f32; 3], [f32; 3]);

/// The three faction looks.
const LOOKS: [Look; 3] = [
    ("Olive Drab", [0.33, 0.36, 0.22], [0.19, 0.21, 0.14], [0.42, 0.4, 0.28], [0.72, 0.1, 0.08]),
    ("Desert Tan", [0.68, 0.57, 0.4], [0.44, 0.36, 0.25], [0.74, 0.66, 0.5], [0.12, 0.32, 0.72]),
    ("Urban Grey", [0.46, 0.47, 0.49], [0.25, 0.26, 0.28], [0.52, 0.52, 0.5], [0.86, 0.6, 0.08]),
];

/// The Team Coloured material ID.
pub const TEAM_ID: u16 = 64;

/// Flat preview colour of an RTS ID in look 0 (browser thumbnails).
pub fn swatch(id: u16) -> Option<[f32; 3]> {
    let (_, paint, dark, canvas, team) = LOOKS[0];
    match id {
        30 => Some(paint),
        31 => Some(dark),
        33 => Some(canvas),
        TEAM_ID => Some(team),
        _ => ROWS.get((id as usize).checked_sub(30)?).and_then(|r| r.2),
    }
}

/// The pack for faction look `look` (0 Olive, 1 Desert, 2 Urban).
pub fn build(look: usize) -> MultiSub {
    let (name, paint, dark, canvas, team) = LOOKS[look.min(2)];
    let mut mats = super::ghost_pack::materials(false);
    for (i, &(label, item, rgb, metallic, roughness)) in ROWS.iter().enumerate() {
        let rgb = rgb.unwrap_or(match i {
            0 => paint,
            1 => dark,
            _ => canvas,
        });
        let lib = (!item.is_empty()).then(|| library::find(item).map(|it| it.material())).flatten();
        let mut m = match lib {
            Some(m) if i > 2 => m,
            _ => Material { base_color: rgb, metallic, roughness, ..Material::named(label) },
        };
        if i == 3 {
            m.base_color = rgb;
        }
        m.name = format!("{label} ({name})");
        mats.push(m);
    }
    let place = |mut m: Material| {
        m.projection = super::Projection::triplanar(2.0);
        m
    };
    let mut subs: Vec<SubMaterial> = mats.into_iter().enumerate().map(|(i, m)| SubMaterial::of(i as u16 + 1, place(m))).collect();
    let mut t = Material { base_color: team, metallic: 0.1, roughness: 0.5, ..Material::named("Team Colour") };
    t.team_colour = true;
    subs.push(SubMaterial::of(TEAM_ID, t));
    MultiSub { subs }
}
