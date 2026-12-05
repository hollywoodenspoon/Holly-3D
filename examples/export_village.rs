//! Headless export of a generated Medieval Village to a .glb file.
//! `cargo run --release --example export_village -- out.glb [seed]`
use bevy::math::Mat4;
use ilex::generators::settlement::{Era, SettlementParams};
use ilex::io::{gltf_export, MatInfo, MeshItem};

/// Flat colours for Settlement material IDs 1..=29 (medieval look).
const COLOURS: [[f32; 3]; 29] = [
    [0.55, 0.45, 0.32], [0.38, 0.52, 0.25], [0.86, 0.80, 0.66], [0.40, 0.27, 0.16],
    [0.62, 0.30, 0.20], [0.30, 0.38, 0.45], [1.00, 0.80, 0.45], [0.24, 0.42, 0.20],
    [0.10, 0.08, 0.07], [0.35, 0.35, 0.38], [0.88, 0.84, 0.72], [0.40, 0.30, 0.25],
    [0.30, 0.30, 0.30], [0.60, 0.60, 0.55], [0.62, 0.58, 0.52], [0.50, 0.48, 0.45],
    [0.56, 0.53, 0.48], [0.25, 0.42, 0.55], [0.60, 0.33, 0.25], [0.84, 0.78, 0.62],
    [0.32, 0.34, 0.40], [0.50, 0.28, 0.18], [0.40, 0.45, 0.50], [0.90, 0.30, 0.60],
    [1.00, 0.45, 0.10], [0.20, 0.18, 0.16], [0.60, 0.56, 0.50], [0.50, 0.08, 0.08],
    [0.50, 0.50, 0.50],
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args.get(1).cloned().unwrap_or_else(|| "village.glb".into());
    let seed = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(7);
    let p = SettlementParams { width: 80.0, length: 80.0, seed, ..SettlementParams::of(Era::Village) };
    let materials = COLOURS
        .iter()
        .enumerate()
        .map(|(i, c)| MatInfo { name: format!("M{}", i + 1), base_color: *c, roughness: 0.9, ..Default::default() })
        .collect();
    let item = MeshItem { name: "Village".into(), mesh: p.build(), transform: Mat4::IDENTITY, materials };
    gltf_export::export(std::path::Path::new(&out), &[item], true).expect("export");
    println!("wrote {out}");
}
