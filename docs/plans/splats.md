# Plan: Splats in Ilex

Status: **plan only.** Nothing here is built yet. Holly reviews this plan before any code is written.

## 1. Goal

Make Ilex the modelling tool for the Potentiality Engine's look:
- worlds built mostly from code as SDF shapes;
- baked into **splats**: many small soft blobs on a surface, each with a position, size, normal and colour;
- drawn as low-resolution pixel art: about 384×216, nearest scaling, 2–3 toon light bands, palette snap, outlines, and a fixed camera in every game.

In the engine, meshes, splats and 2D sprites share one scene, drawn in this order:
1. opaque meshes, writing depth;
2. splats, sorted back to front and depth-tested;
3. sprites;
4. one shared finish (toon bands, palette snap, outlines), so everything reads as one style.

Meshes suit buildings, walls, furniture and weapons. Splats suit rocks, trees, foliage, terrain and anything that changes.

This plan covers:
- **A.** Bake to Splats
- **B.** Splat file format
- **C.** Material palette slots
- **D.** Splat viewport preview
- **E.** SDF objects
- **F.** Splat paint and edit
- **G.** Splat terrain

The engine notes (`docs/design/techniques/splat-engine.md` in the Potentiality Engine repo) were not available in this session, so this plan works from the brief. Attaching that repo before Phase A starts would let the file format be checked against the C# side.

## 2. Rules this plan keeps (CLAUDE.md)

- **Ilex conventions only.**
  - Each new feature gets an `Action` in `src/ui/actions/` and a place in `actions::layout` (a menu, ribbon, rollout or the `»` overflow), so `every_action_has_a_button` stays green.
  - Hotkeys are only shortcuts.
- **350 lines max per `.rs` file.** Every file below is sized to fit.
- **Index-based storage.** Splats are a flat `Vec<Splat>` (an index is the id). SDF trees are a `Vec<SdfNode>` whose children are referenced by index. No `Rc<RefCell>`.
- **Headless tests** for every geometry step: counts, normals, validity and determinism.
- **Spinners** go through `max_spinner`, so right-click resets them.

## 3. What Ilex already has (and what each part reuses)

| Existing code | What it gives us | Used by |
|---|---|---|
| `SceneObject::evaluate()` → `evaluated_mesh` (`src/scene/object.rs`) | base object + whole modifier stack as one `EditablePoly` | A (bake input) |
| `EditablePoly::corner_normals()` (`src/mesh/normals.rs`) | per-face-corner normals from smoothing groups and Edit Normals' explicit normals; hard edges are already split | A (splat normals) |
| `triangulate_polygon` (`src/mesh/triangulate.rs`) | N-gon → triangles | A (sampling) |
| `materials::shading::surface_at(m, uv, p, tp, tn, vcol)` | one call that evaluates base colour, maps, procedural patterns (`proc_engine`), Triplanar / World projection, **paint layers** (`PaintStack::apply`) and vertex colour | A (splat colour) |
| `Material.multi` (Multi/Sub-Object) | polygon `material_id` → sub-material | A |
| `Material.toon`, `Material.outline`, `ShadingModel` | bands, shadow tint, rim, outline width / colour / crease angle | C (look mapping), D |
| `paint::Brush`, `falloff_weight`, `VertexStroke` (`src/paint/`) | brush size, opacity, falloff, blur, fill and the selected-only mask | F |
| `GeoGenParams`, Settlement, Buildings, Terrain, `WorldGen` | procedural content with seeds | A (instant splat content) |
| `generators/terrain.rs`, `terrain_ids.rs` | height fields, auto IDs from slope and altitude | G |
| `noise` crate, `rand_chacha` | seeded noise and RNG | A, E |
| `render/outline.rs`, `render/npr.rs`, turntable Sprites mode | F9 ink outline, toon post, sprite-sheet output | D (F9 path), and later splat sprite sheets |
| `io/gltf_export.rs`, `examples/export_village.rs` | headless export pattern | B (`examples/export_splats.rs`) |
| `viewport/volume_sync.rs`, "Render As Volume" | precedent for "this object renders as something other than its mesh" | D ("Render As Splats") |

## 4. Core data (shared by A–G)

`src/splats/mod.rs`:

```rust
pub struct Splat {
    pub pos: Vec3,        // object space
    pub radius: f32,      // disc radius (scene units)
    pub normal: Vec3,     // unit; splats are oriented discs (surfels)
    pub color: [u8; 4],   // sRGB + alpha (alpha < 255 for glass / soft splats)
    pub mat_id: u16,      // the polygon's material_id
    pub slot: PaletteRef, // palette channel + step, or NONE
    pub flags: u16,       // EMISSIVE, GLINT, METAL, SELECTED, LOCKED ...
}

pub struct SplatSet {
    pub splats: Vec<Splat>,       // index = id
    pub materials: Vec<SplatMat>, // per material id: look, outline, shading class (C)
    pub bounds: Aabb,
    pub settings: SplatSettings,  // how it was baked (seed, density, ...)
}
```

There are two ways a splat set lives in a scene. Recommended: both, see Decision 1.
1. **Live:** a `splat: Option<SplatSettings>` on `SceneObject` ("Render As: Mesh / Splats / Both").
   - The set is cached next to `evaluated_mesh` and rebuilt only when `version` changes (the same rule as the mesh cache).
   - Fully non-destructive.
2. **Baked:** `BaseObject::Splats(Shared<SplatSet>)`, made by **Bake to Splats**.
   - A snapshot that can be painted and edited (F) and saved in `.mmax`.
   - It remembers its source object's name and settings, so **Re-bake from Source** is one click.

## 5. Features

### A. Bake to Splats (Phase 1)

**What it does.** Any object (base plus modifier stack) becomes a splat set.

**Settings (`SplatSettings`):**
- `Spacing`: average distance between splat centres, or `Density` (splats per m²). These are two linked spinners.
- `Size`: splat radius as a multiple of the spacing. The default 0.75 overlaps neighbours, so there are no holes.
- `Size Jitter` and `Position Jitter`.
- `Sampling`: Even (Poisson disk) or Fast (random).
- `Seed`.
- `Colour From`: Material (default; this includes maps, procedural patterns and paint layers), Vertex Paint only, or Flat material colour.
- `Hard Edges`: Keep (default) or Soften.
- `Clip at Hard Edges` checkbox: shrinks splats that would hang over a crease.
- `Max Splats` safety cap, with a warning.

**Algorithm, in plain words:**
1. Take `evaluated_mesh`. Triangulate each polygon. Keep the polygon id and the three face corners for every triangle.
2. Area-weighted sampling.
   - Work out the target count from area × density.
   - Each triangle gets `floor(area × density)` samples, plus one more with probability equal to the remainder. Its own RNG stream is seeded from `seed` and the triangle's stable index (the order of `polygons` in the arena, then the triangle index within the polygon). That makes the output **deterministic** and independent of thread scheduling, so triangles can be sampled in parallel and the results concatenated in index order.
   - Inside a triangle, a uniform barycentric sample: `sqrt` trick plus jitter.
3. **Even** mode: generate about 3× candidates, then run weighted sample elimination: drop the candidate with the most close neighbours until the target is reached, using a spatial hash grid. This gives a blue-noise look without the slow dart throwing.
4. Attributes per sample, using barycentric weights `(a, b, c)`:
   - **Normal:** blend the triangle's three **corner** normals from `corner_normals()`. Corners are per polygon, so two faces that meet at a hard edge give different normals on each side. Hard edges stay hard; smooth groups blend.
   - **UV:** blend the corner UVs.
   - **Vertex colour:** blend `Vertex.color` of the three corners. This is the "blended from surrounding vertices" vertex paint.
   - **Colour:**
     - pick the material from `material_id`, going through Multi/Sub-Object if it is set;
     - call `surface_at(mat, uv, p, tp, tn, vcol)`. That single call covers base colour, the six map slots, procedural `proc_engine` patterns evaluated at the splat's position, Triplanar projection and projection-painted layers sampled at the splat's UV;
     - convert to sRGB u8. Alpha comes from `opacity` / `transmission` (see C).
   - `mat_id` comes from the polygon. `slot` comes from the material's palette slot (C).
5. **Clip at Hard Edges:**
   - for each splat, measure the distance to the nearest edge of its own polygon whose dihedral angle is above the crease angle;
   - cap the radius at that distance (never below 0.4 × radius; an extra splat is added inside instead).
   - This stops soft splats leaking around sharp corners.
6. Compute bounds. Store the settings.

**Performance target:** 1 M splats in under 2 s on CPU (parallel per triangle chunk, the same `std::thread::scope` pattern as `materials::bake`). `surface_at` is the expensive part, so plain-colour materials take a fast path.

**UI:**
- **Modify tab ▸ new "Splats" rollout** on every geometry object: the settings above, plus `Render As: Mesh | Splats | Both` and `[ Bake to Splats ]`.
- **Tools menu ▸ Bake to Splats…** (`Action::BakeToSplats`). The `[□]` caddy beside the rollout button holds the same settings with a live splat-count readout and `OK / Apply & Continue / Cancel`.
- **Right-click quad menu ▸ Convert To ▸ Convert to Splats** (bakes and replaces).
- The status bar shows the splat count for splat objects.

**Files:**
- `src/splats/mod.rs`: types
- `src/splats/settings.rs`
- `src/splats/sample.rs`: triangles, area weights, per-triangle RNG
- `src/splats/poisson.rs`: elimination with a hash grid
- `src/splats/grid.rs`: spatial hash, shared with F
- `src/splats/attrs.rs`: normal, UV, vcol, colour per sample
- `src/splats/clip.rs`
- `src/splats/bake.rs`: object → `SplatSet`
- `src/editor/splats.rs`: actions, undo
- `src/ui/splats/rollout.rs`
- `src/ui/splats/caddy.rs`

**Headless tests (`src/splats/tests_bake.rs`):**
- The splat count on a 1×1 plane at density D is within ±2 % of D. On a box it scales with surface area.
- Same seed gives byte-identical output. A different seed gives different output. Output is identical with 1 thread and with N threads.
- Normals:
  - every normal has unit length;
  - on a box with one smoothing group per face, every splat normal equals its face normal (hard edges kept);
  - on a sphere with one group, the normal is close to `(p − c).normalize()`.
- Colour:
  - vertex colour red at one corner and blue at the others gives a blended splat colour that matches the barycentric weights;
  - a Checker map gives two colours in the right places;
  - a painted layer shows up at the painted UV.
- `mat_id`: a two-material box gives splats with the right ID on each face.
- **Even** mode: the minimum neighbour distance is at least 0.5 × spacing (proves the blue noise works).
- Clip: no splat disc on a box crosses its face's edge by more than 1 %.
- GeoGen rock, Settlement and Terrain each bake to a non-empty set with no NaNs (smoke tests for "every generator becomes splat content").

### B. Splat file format (Phase 1)

**`.ilsplat`: Ilex's own small format,** documented in `docs/formats/ilsplat.md` with a C# reading sketch for the engine.
- Little-endian.
- Header, a JSON metadata block, then fixed 32-byte records.

```
magic    "ILSPLAT\0"   8 bytes
version  u16 = 1
flags    u16           bit0 = positions quantized (reserved, v1 writes f32)
count    u32
meta_len u32           then meta_len bytes of UTF-8 JSON:
                       { "bounds", "materials": [{id, name, shading_class,
                         bands, outline:{on,width,color,crease_deg}, glint,
                         emissive, light_radius}], "palette": {channels...},
                         "source": {object, seed, settings}, "units": "m" }
records  count × 32 bytes:
  pos      f32 × 3    12
  radius   f32         4
  normal   i16 × 2     4  (octahedral encoding)
  rgba     u8 × 4      4  (sRGB)
  mat_id   u16         2
  slot     u16         2  (channel u8 << 8 | step u8; 0xFFFF = none)
  flags    u16         2
  reserved u16         2
```

- **32 bytes a splat**, so 1 M splats is 32 MB. A quantized v2 (16 bytes) is reserved via `flags` if size becomes a problem.
- Splats that make up a chunk of a world can be written as one file per chunk (see G).
- **Export to standard Gaussian splat `.ply`**, so other splat viewers can open the result:
  - `x y z`, `nx ny nz`;
  - `f_dc_0..2` = (linear colour − 0.5) / 0.28209479;
  - `opacity` = logit(alpha);
  - `scale_0..2` = log(radius, radius, radius × 0.1): a flat disc;
  - `rot_0..3` = the quaternion turning +Z onto the normal.
- **Import** of both formats (`.ilsplat` fully; `.ply` reads position, colour, scale and rotation into discs), so splat sets round-trip.

**UI:**
- **File ▸ Export ▸ Splats (.ilsplat / .ply)…** (`Action::ExportSplats`): selected or all, with a Live/Baked option. Live objects are baked on export.
- **File ▸ Import** accepts `.ilsplat` and `.ply`.
- The export dialog has `Include palette`, `One file per object / per chunk`, `Gaussian .ply: include higher-order SH zeros` (see Decision 6).

**Headless tool:** `examples/export_splats.rs`, written the same way as `export_village.rs`:
- `cargo run --example export_splats -- village.ilsplat [seed] [spacing]`;
- bakes a Settlement or GeoGen object with no window.

**Files:**
- `src/io/splat_file.rs`: write/read
- `src/io/splat_meta.rs`: JSON block
- `src/io/splat_ply.rs`: write/read
- `src/io/tests_splat.rs`
- `examples/export_splats.rs`
- `docs/formats/ilsplat.md`

**Tests:**
- Write → read round-trip is bit-exact for all fields.
- The octahedral normal error is under 0.5°.
- The header count matches the records.
- A truncated file gives an `Err`, not a panic.
- Bad magic gives an `Err`.
- `.ply` header lists the 14+ properties in the expected order; writing `.ply` and reading it back gives colour within 1/255 and a radius within 0.1 %.
- The JSON block parses and holds every material id used.

### C. Material palette slots (Phase 2)

**What it does.** Any material can say "my colour is palette slot *channel / step*" instead of a fixed colour. In the engine, rolled palettes recolour the slot, so one asset becomes many variants: skin tones, team colours, cloth.

**Data:**
- `src/materials/palette.rs`
  - `Palette { channels: Vec<Channel> }`
  - `Channel { name: String, ramp: Vec<[f32; 3]> }`, ordered dark → light. Default channels: skin, hair, cloth, shirt, metal, team, wood, stone, foliage.
  - `PaletteRef { channel: u8, step: u8 }`
- `Material.palette_slot: Option<PaletteRef>` (serde default `None`, so old files load unchanged).
- The scene owns one **preview palette** (`Scene.palette`). It can be loaded and saved as a `.ilpalette` JSON file that the engine reads too (Decision 8).
- **Gray encoding for engine textures and glTF:** a slot also has a gray value, so mesh exports carry it in vertex colour or texture. For example `gray = (channel × steps_per_channel + step + 1) / 255` with 0 meaning "not a slot". The exact formula is Decision 7. One function, `palette::gray_of(PaletteRef)`, plus its inverse, used by both export and import.

**Material Editor UI:**
- A new **"Palette Slot" rollout** on every material:
  - `[ ] Colour from Palette Slot` checkbox;
  - `Channel` dropdown;
  - `Step` spinner (`0..n−1`);
  - a strip that previews the channel's ramp, with the chosen step outlined in the accent colour.
- While the slot is on, `Base Color` is shown read-only with the preview colour.
- **Rendering menu ▸ Palette Editor…** (`Action::PaletteEditor`):
  - add, rename and delete channels;
  - edit ramp colours;
  - `[ Load .ilpalette ]` / `[ Save .ilpalette ]`;
  - `[ Roll Preview ]` (random palette per channel, to see variants);
  - `[ Reset ]`.

**Shading model → pixel-art splat look:** one pure function, `splats::look::SplatMat::from_material(&Material) -> SplatMat`, saved in the `.ilsplat` material table and used by the viewport preview (D).

| Model | Look |
|---|---|
| **Physical PBR** | Base colour (or slot). Bands: roughness ≥ 0.5 → 2 bands; < 0.5 → 3 bands. Metallic ≥ 0.5 → `METAL` flag: a narrow bright highlight band and a darker shadow band. |
| **Cel / Toon** | Direct: `toon.steps`, `shadow_tint`, `rim`. |
| **Crystal / Glass** | Alpha = 1 − transmission × 0.7 (clamped 0.25..1), attenuation colour tint, `GLINT` flag (a 1-band specular glint). |
| **Unlit / Emissive** | `EMISSIVE` flag, no shading bands, `light_radius` from emission strength, so the engine may add a small point light. |
| **Volume** | Not supported for splats; skipped, with a note in the rollout. |
| **Ink outline (every material)** | `outline.enabled`, `width`, `color` copied per material id; the outline pass looks it up by `mat_id`. Creases come from normal changes between neighbouring splats beyond `crease_angle`. |

**Files:**
- `src/materials/palette.rs`
- `src/materials/palette_io.rs`
- `src/splats/look.rs`
- `src/ui/material_editor/palette_rollout.rs`
- `src/ui/palette_editor.rs`
- `src/editor/palette.rs`

**Tests:**
- `gray_of` → `ref_of` round-trips for every channel and step.
- 0 means "none".
- Old `.mmax` loads with `palette_slot = None`.
- Bake: a slotted material gives splats with `slot` set and the preview colour as rgba.
- `from_material` for each model gives the expected bands and flags (a table test).
- `.ilpalette` round-trip.

### D. Splat viewport preview (Phase 3)

**What it does.** Shows any object or the whole scene as splats, with meshes and splats in one view, plus an optional **Pixel Art Preview** that matches the game.

**Drawing splats in the viewport:**
- `src/viewport/splat_sync.rs` builds one GPU mesh per splat set: 4 vertices per splat, an oriented quad on the splat's disc.
- A custom Bevy material (`splat.wgsl`):
  - discards outside the unit circle;
  - soft alpha falloff at the edge (off in pixel mode);
  - shades with the existing headlight or scene lights.
- Depth test on, depth write off, alpha blend on. Opaque meshes draw first, so splats sit correctly against them.
- **Sorting back to front:**
  - a CPU radix sort of splat depths rewrites the index buffer, only when the camera has moved more than a small threshold;
  - with the **fixed game camera** the order is computed once.
  - Large sets sort on a worker thread and the previous order is shown until it is ready.
- **LOD:** past `Max Viewport Splats` (default 2 M), every k-th splat is drawn with a larger radius, and the pill label shows "LOD".

**Pixel Art Preview (`Views ▸ Pixel Art Preview`, `Action::PixelArtPreview`):**
- The active viewport renders to a low-resolution target (default 384×216, presets 320×180 / 384×216 / 480×270 / 640×360), and nearest-scales it to the viewport.
- Post passes, in order, the same order as the engine:
  1. **toon bands**: quantise lighting per material using its `SplatMat`;
  2. **palette snap**: nearest colour in the preview palette, or in a fixed colour list (Decision 10);
  3. **outlines**: a one-pixel line where depth jumps or `mat_id` changes, using each material's outline colour and an on/off from the material table.
- Applies to meshes and splats alike, so they read as one style.
- **Splats render with a hard alpha cut** in this mode (no soft fringe), which also removes the "soft splat edge against hard mesh edge" halo.
- **Fixed Game Camera** (`Action::GameCamera`):
  - a camera preset (angle, height, pixels-per-metre) that the viewport locks to;
  - **Pixel Snap** keeps the camera on whole low-res pixels while panning, so nothing shimmers.
- F9 gets the same look as a renderer option, **Render Setup ▸ Renderer ▸ Pixel Art (Splats + Meshes)**. It is a CPU rasteriser that draws splats as discs into the frame buffer and reuses `render/outline.rs` and `npr.rs`.
  - This lets the existing turntable Sprites mode output pixel-art sprite sheets of splat objects with no extra work.

**UI:**
- Views menu: `Show Splats` (scene-wide on/off), `Pixel Art Preview`, `Game Camera`.
- The viewport shading pill dropdown gains `Splats` and `Pixel Art` entries.
- Per object: `Render As` in the Splats rollout (A).
- Preferences ▸ Viewport: `Max Viewport Splats`, `Pixel Preview Resolution`.

**Files:**
- `src/viewport/splat_sync.rs`
- `src/viewport/splat_material.rs`
- `assets/shaders/splat.wgsl`
- `src/viewport/splat_sort.rs`
- `src/viewport/pixel_preview.rs`: low-res target + upscale
- `src/viewport/pixel_post.rs` + `assets/shaders/pixel_post.wgsl`
- `src/viewport/game_camera.rs`
- `src/render/splat_raster.rs`: F9 CPU path
- `src/render/pixel_art.rs`: bands, snap, outline on the CPU frame
- `src/render/tests_pixel.rs`

**Tests (headless, CPU):**
- The sort gives non-increasing view depth.
- LOD keeps total disc area within 10 %.
- The CPU splat raster of one splat covers about π r² pixels.
- Palette snap maps every pixel into the palette.
- The outline pass marks exactly the `mat_id` boundary on a two-colour test image.
- Bands: a lit sphere gives exactly N distinct shades per material.
- Pixel snap: a camera pan of 0.3 px leaves the image unchanged.
- The GPU side is checked visually with the existing help-shot capture: screenshots go to Holly.

### E. SDF objects (Phase 4)

**What it does.** A new base object, built from primitives and operations. Editable, non-destructive, previewed as splats, with **Convert to Editable Poly** still available. Its seeds and parameters are data, so the engine can re-bake it and make variants.

**Data:** `BaseObject::Sdf(SdfParams)`. `SdfParams` holds:
- `nodes: Vec<SdfNode>`: a flat arena; `root: u32`.
- `SdfNode`:
  - `Prim { kind: Sphere|Box|Capsule|Cylinder|Cone|Torus|Plane, xform: Transform, size: Vec3, round: f32, mat_id: u16 }`
  - `Op { kind: Union|SmoothUnion{k}|Subtract{k}|Intersect{k}, a: u32, b: u32 }`
  - `Displace { input: u32, noise: Perlin|Worley|Fbm, scale, strength, seed }`
  - `Repeat { input: u32, spacing: Vec3, count: UVec3, jitter, seed }`
  - `Sculpt { input: u32, strokes: Vec<SculptStroke> }`. A stroke is `{ pos, radius, strength, kind: Add|Carve|Smooth|Flatten }` and is applied as a smooth blob add or subtract. Strokes stay as data, so sculpting is non-destructive and re-bakeable.
- `bounds_pad`, `mesh_resolution`.

**Algorithm:**
- **Evaluate:** a recursive distance function over the arena. It returns the distance and the nearest `mat_id` (for unions, the material of the closer side; for smooth unions, the closer side by blend weight).
- **Normal:** the gradient by central differences (4-tap tetrahedron).
- **Splats directly from the SDF:** no mesh in between, so it is fast and the results stay clean.
  1. Walk a coarse grid over the bounds, and keep the cells whose |d| < cell diagonal.
  2. Place jittered candidates (seeded) in those cells.
  3. Project each candidate onto the surface with 2–3 Newton steps (`p −= d × ∇d`).
  4. Run the same Poisson elimination as A.
  5. Colour comes from `mat_id`'s material via `surface_at`, using triplanar UVs.
- **Convert to Editable Poly:** marching cubes at `mesh_resolution` (Decision 11) with shared vertices welded and vertex normals from the gradient. `mat_id` is set per polygon from the SDF at the face centre. Smoothing group 1.
- **Engine data:** **File ▸ Export ▸ SDF Recipe (.ilsdf JSON)** writes the node arena as is, so the engine evaluates the same function.

**UI:**
- **Create tab ▸ Geometry ▸ SDF** sub-category: `Sphere`, `Box`, `Capsule`, `Cylinder`, `Cone`, `Torus`, `Plane`. Each makes an SDF object with one primitive, using click-and-drag creation like other primitives.
- **Modify tab ▸ "SDF Shapes" rollout:**
  - a node list (indented tree) with `[👁]` per node;
  - `[ + Primitive ⏷ ]`, `[ + Operation ⏷ ]`, `[ Delete ]`;
  - per-node parameters with `max_spinner`s.
  - Selecting a primitive enables sub-object mode **`1: Shapes`**, which moves, rotates and scales it with the W/E/R gizmo.
- **"SDF Modifiers" rollout:** Displace, Repeat.
- **"SDF Sculpt" rollout:** brushes (Add / Carve / Smooth / Flatten), with size, strength and falloff reusing `paint::Brush`. The brush hit point comes from sphere-tracing the SDF. `[ Clear Strokes ]`.
- Quad menu and Convert To: `Convert to Editable Poly`, `Convert to Splats`.
- The default preview is **Render As: Splats** while editing. Mesh is available.

**Files:**
- `src/sdf/mod.rs`
- `src/sdf/tree.rs`: arena + edits
- `src/sdf/prims.rs`
- `src/sdf/ops.rs`
- `src/sdf/eval.rs`
- `src/sdf/displace.rs`
- `src/sdf/sculpt.rs`
- `src/sdf/splat_bake.rs`
- `src/sdf/mc.rs`: marching cubes
- `src/sdf/mc_tables.rs`
- `src/sdf/raymarch.rs`: picking
- `src/sdf/recipe.rs`: JSON
- `src/sdf/tests.rs`
- `src/sdf/tests_mesh.rs`
- `src/ui/sdf/{shapes_rollout,sculpt_rollout}.rs`
- `src/editor/sdf.rs`

**Tests:**
- Distance values of each primitive at known points, accurate to 1e-4. A sphere SDF gradient matches the analytic normal.
- Union is the min of its inputs. Subtract removes the volume. Smooth union is ≤ the min and is continuous.
- Marching cubes:
  - a unit sphere at resolution 32 gives a closed, manifold mesh (every edge has exactly 2 polygons);
  - its area is within 3 % of 4π;
  - all normals point outward;
  - vertex, edge and polygon counts satisfy Euler χ = 2.
- Splats sampled from a box SDF lie within 1 % of the spacing from the surface.
- Same recipe + seed gives the same splats; `.ilsdf` round-trips.
- A sculpt stroke changes d only inside its radius.
- Repeat gives `count` copies, and a Displace seed changes the surface deterministically.

### F. Splat paint and edit mode (Phase 5)

**What it does.** Edit baked splat objects (`BaseObject::Splats`) directly.

**Sub-object mode `1: Splats`** on a splat object, with the usual Q selection regions:
- click, box, lasso;
- Shrink / Grow by distance;
- `Select by Material ID`, `Select by Palette Slot`.

**Edit Splats rollout:**
- `Delete` (or `Delete` key);
- move, rotate or scale the selection with W/E/R;
- `Recolour` (swatch or palette slot);
- `Set Material ID`;
- `Resize` spinner;
- `Re-orient to Neighbours`;
- `Relax` (evens out spacing).

**Splat Paint:** the existing **PaintBox Palette** floater, reused, with a new target `Splats`.
- Brush `Size`, `Opacity`, `Falloff`, `Color Swatch`, `[ All / Selected Only ]`, `[ Fill Object ]` and `[ Blur ]` work as they do for VertexPaint: same `Brush`, `falloff_weight` and per-stroke opacity rule.
- New tools: `Erase` (removes splats under the brush, weighted by falloff, with a seeded coin flip so erasing is deterministic for a given stroke) and `Palette Slot` (paints a slot rather than a colour).
- Brush queries use the `splats::grid` spatial hash. The brush hit point comes from a ray against splat discs.
- Undo uses the existing undo system with `Shared` (copy-on-write) snapshots of the splat vector.

**Live (unbaked) objects:** painting a Live splat set asks to **Bake to Splats first**, so edits are never lost to a re-bake (Decision 13).

**Files:**
- `src/splats/edit.rs`: delete, recolour, transform, relax
- `src/splats/select.rs`
- `src/paint/splat.rs`: SplatStroke
- `src/viewport/splat_pick.rs`
- `src/ui/splats/edit_rollout.rs`
- `src/editor/splat_edit.rs`
- `src/splats/tests_edit.rs`

**Tests:**
- Delete reduces the count by the selection size.
- A Paint stroke at opacity 0.5 never builds past 0.5 when the brush is dragged back and forth.
- Fill colours every splat.
- Blur moves a hard colour edge toward the mean.
- Erase with the same seed removes the same splats.
- `Selected Only` leaves unselected splats untouched.
- Move by a vector shifts only selected positions.
- Undo restores the vector exactly.

### G. Splat terrain (Phase 6, later)

**What it does.** Ground for games: a height map or SDF ground, sculpted, baked per chunk, with a painted **terrain-number grid** that the engine also uses for its 2D and mesh terrain.

**Data:** `BaseObject::SplatTerrain(TerrainParams)`:
- `tile_size` (metres) and `tiles: UVec2`;
- `heights`: a grid of f32 at a per-cell resolution, stored with `paint::texel::Tiles` for copy-on-write undo;
- `types`: a u8 grid with **8×8 cells per tile**, holding terrain numbers 0..255;
- `type_table: Vec<TerrainType { number, name, material_id, palette_slot }>`;
- `chunk_tiles` (for example 16×16 tiles per chunk);
- `ground: Height | Sdf(SdfParams)`.

**Sculpt tools** (Splat Terrain rollout and brush floater): Raise, Lower, Flatten (to the height under the first click), Smooth, Carve (an SDF subtract along the stroke, for overhangs and caves in SDF ground mode). They reuse `paint::Brush`.

**Terrain-type paint:**
- Paint terrain numbers onto the 8×8-per-tile grid. Each cell snaps whole; there is no blending.
- Show the grid as a viewport overlay.
- `[ Auto Types from Slope & Altitude ]` reuses `terrain_ids.rs`.
- Splat colour and `mat_id` come from each cell's terrain type, with optional dithering at type borders (seeded).

**Chunked bake:** each chunk bakes to its own splat set. Only dirty chunks rebake after a stroke.

**Export:** **File ▸ Export ▸ Splat Terrain…** writes:
- `terrain.json`: tile size, tiles, chunk size, the type table;
- `heights.bin` (f32);
- `types.bin` (u8, row-major, 8×8 per tile);
- `chunk_x_y.ilsplat` per chunk.

**Files:**
- `src/generators/splat_terrain/{mod,heights,types,sculpt,chunks,export,tests}.rs`
- `src/ui/splat_terrain/{rollout,type_paint}.rs`
- `src/editor/splat_terrain.rs`

**Tests:**
- A raise stroke changes only heights within the radius.
- Flatten makes the brush area equal to the target height.
- The types grid size is tiles × 8 in each axis.
- Painting one cell changes exactly one byte.
- A chunk bake depends only on its chunk's data (editing chunk A leaves chunk B's file byte-identical).
- The export round-trip reads back the same heights and types.
- Auto types put a cliff number on a 60° slope.

## 6. Phased build order

Each phase is one or two commits, followed by `cargo check`, `cargo clippy --all-targets`, the full test suite, a check that no file exceeds 350 lines, and `every_action_has_a_button`.

1. **Phase 1: A + B.** The splat core, Bake to Splats (Live and Baked), `.ilsplat` and `.ply` export and import, `examples/export_splats.rs` and a basic viewport draw (plain soft discs, no sorting polish) so results can be seen. Smallest step, and it turns every existing generator (GeoGen, Settlement, Buildings, Terrain, Characters) into splat content straight away.
2. **Phase 2: C.** Palette slots, the Palette Editor, `.ilpalette`, gray encoding, `SplatMat` look mapping written into the `.ilsplat` material table.
3. **Phase 3: D.** Proper sorting, LOD, Pixel Art Preview, Game Camera, F9 Pixel Art renderer.
4. **Phase 4: E.** SDF objects, sculpt strokes, marching cubes, `.ilsdf` recipe.
5. **Phase 5: F.** Splat select, edit and paint.
6. **Phase 6: G.** Splat terrain with chunked bake and the terrain-number grid.

Rough size: Phase 1 is about the size of the Brush Strokes work; Phase 3 and Phase 4 are each roughly twice that (Phase 3 has new GPU shaders). Phases 2 and 5 are small to medium; Phase 6 is medium.

## 7. Risks and open questions

- **Splat counts and memory.**
  - A whole village at fine spacing could reach 5–20 M splats (160–640 MB in `.ilsplat` v1).
  - Mitigations:
    - the `Max Splats` cap with a warning;
    - the viewport LOD;
    - per-chunk files;
    - the reserved quantized v2 record (16 bytes);
    - **spacing chosen in game pixels**: at 384×216 one splat per one or two screen pixels needs far fewer splats than a photoreal scan (Decision 4).
- **Sorting.**
  - A CPU sort of millions of splats every frame is too slow for free orbiting. It is sorted only when the camera moves, on a worker thread, with LOD.
  - With the fixed game camera the problem disappears.
  - A GPU sort can come later if needed.
- **Soft splat edges against hard mesh edges.**
  - The halo where a soft splat edge meets an opaque wall is handled by depth testing against mesh depth, the hard alpha cut in pixel mode, and `Clip at Hard Edges` for creases inside one object.
  - Remaining risk: splats poking through thin mesh walls. There is a "depth bias" spinner per object.
- **Orientation-dependent holes.** Disc splats seen edge-on leave gaps. A minimum on-screen size in the shader helps; the low resolution hides most of it.
- **Bevy custom material plumbing.** Splats need a custom vertex layout and a sorted index buffer. Bevy upgrades can break this; the shader code is kept in one place.
- **Determinism across platforms.** Float maths in `surface_at` and noise is deterministic on one build, but not promised bit-for-bit across CPUs or compilers. Tests check determinism on the same machine. The engine should treat `.ilsplat` as the source of truth, not re-run Ilex's sampling.
- **Marching cubes quality.** Marching cubes makes thin triangles and a lot of them. ProOptimizer can follow it in the stack. Surface nets is the alternative (Decision 11).
- **Volume materials** (clouds, smoke) do not map to splats. They are skipped with a clear note.
- **Engine notes not read.** The record layout and gray encoding should be checked against `splat-engine.md` before Phase 1 is final.

## 8. Decisions for Holly

1. **Where splats live:** Live per-object "Render As Splats" plus Bake to a splat object (recommended), or Bake only?
2. **Splat shape:** oriented discs (recommended: matches the "small soft blobs on a surface" description, cheap and simple), camera-facing round billboards, or full stretched 3D Gaussians?
3. **Sampling default:** Even (blue noise, recommended) or Fast (random)?
4. **How splat size is set:** spacing in metres, splats per m², or **pixels at the game camera** (recommended, using pixels-per-metre the same way as the Sprite Sheet plan)? All three can be shown as linked spinners. Which should be the default?
5. **`.ilsplat` record:** the 32-byte f32 layout above for v1 (recommended), or start with the 16-byte quantized form? Is one file per object fine, with one file per chunk only for terrain?
6. **Gaussian `.ply`:** colour only (degree 0) or padded with zero higher-order SH coefficients for viewers that expect all 48? The second is more compatible but about 3× larger.
7. **Palette gray encoding:** what formula does the engine use (channel × steps + step + 1, or a lookup table)? How many steps per channel (fixed, such as 8, or per channel)?
8. **Palette home:** a shared `.ilpalette` JSON that both Ilex and the engine read (recommended), or one per scene only?
9. **PBR → bands thresholds:** roughness ≥ 0.5 → 2 bands, otherwise 3, with metal adding a highlight band. Customizable per material?
10. **Pixel Art Preview defaults:** 384×216; palette snap to the preview palette (recommended) or to a fixed colour list; outline colour per material (recommended) or one global colour?
11. **SDF meshing:** marching cubes (as asked) or surface nets (fewer thin triangles, smoother)?
12. **SDF sculpt storage:** strokes as data (recommended: non-destructive, small and re-bakeable by the engine) or a voxel grid (faster for heavy sculpting)?
13. **Editing Live splats:** must bake first (recommended), or keep edits as an overlay that tries to survive re-bakes?
14. **Terrain:** height map first with SDF ground later (recommended), or both at once? What tile size in metres? Is u8 (0..255) enough for terrain numbers?
15. **Engine repo:** attach the Potentiality Engine repo to this session before Phase 1, so I can read `splat-engine.md` and check the format against the C# side?
