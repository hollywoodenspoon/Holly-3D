# Plan: Sprite Sheet Render (N-direction sprite sheets from a scene object)

Status: **plan, decisions answered (§10).** No code has been written for it yet.

## 1. Goal

Render a scene object, and its animation when it has one, from 4, 8, 16 or a custom number of directions. Pack the frames into a pixel-art-ready sprite sheet with a JSON file a game engine can read. This gives a third art route for game work (units, buildings and props), alongside hand-drawn sprites and live pixel-rendered 3D. The first users are the Potentiality Engine (C#) and a possible 8-direction isometric RTS.

## 2. Reference: Isometrify

**Credit:** Isometrify, a Blender addon by Jacob Stewart ("UnitOfTime"), <https://github.com/unitoftime/Isometrify>.
- **Licence:** MIT. The copyright line in the file reads `Copyright (c) 2017` with no name filled in.
- **What we take:** ideas only. It is a 113-line Python addon for a different host program, so no code carries over.
- **Where the credit goes:** Help ▸ Credits ("Sprite Sheet Render: approach inspired by Isometrify (MIT)"). No licence file is needed because nothing is copied.
- **How I read it:** I read it as untrusted data in a scratch clone and did not run it.

### How it works

| Topic | What Isometrify does |
|---|---|
| Camera | It uses the user's own camera. The user parents the camera **and the lights** to one "world" object, and the addon turns that object about Z. It never sets orthographic projection, elevation or an isometric ratio; all of that is up to the user's scene. |
| Directions | Always 4, at Z rotations 0°, 270°, 180° and 90°, in that order (clockwise seen from above). The directions have no names, only indices `0`–`3`. |
| Lighting | Lights are parented to the rotating object, so they turn with the camera. **The light comes from the same screen side in every direction.** This is the most useful idea in the addon. |
| Animation | It loops over **every action** in the file and assigns each one to the armature. The frame range is the action's range, with `Settle Frames` skipped at the start. The step is hard-coded to 10. |
| Resolution and pixels | Taken from the scene's render settings. No pixel-art handling: no downscale, no palette, no alpha threshold. |
| Transparency | Not set by the addon; it relies on the scene's "film transparent" setting. |
| Trim and pivot | None. |
| Sheet layout | It hands the rendered frames to a second addon (Spritify), which calls ImageMagick to stitch them together. Tiles per row are hard-coded to 8. |
| Naming | Frames go to `//temp\{dir}{action}####`. Sheets go to `//temp\ss{dir}_{action}.png`, one sheet per direction per action. Paths are Windows-only. |
| Metadata | None. The engine has to know the cell size and frame count. |
| UI | One button, "Generate Isometric Renders", plus two object pickers (world rig, armature) and a `Settle Frames` spinner in the Render properties. |
| Weak spots | It targets an old host version (2.66 API). It crashes if no Dope Sheet panel is open. Tiles and step are hard-coded. It logs at ERROR level for normal progress. |

**Takeaways for Ilex:**
1. Lighting should follow the sprite camera.
2. A list of animations should come out as tagged ranges of one sheet.
3. Everything Isometrify leaves to the scene (projection, pitch, pixel size, alpha, trim, pivot, metadata) has to be explicit, because a game engine depends on it.

## 3. What Ilex already has (reuse, don't duplicate)

| Piece | Where | Reuse |
|---|---|---|
| Turntable / Sprite Sheet renderer: 4 or 8 directions (N…NW), orthographic, 30° / 35.264° / 45° pitch presets, one atlas PNG plus TexturePacker-style JSON, transparency, ink outline, background job with progress and cancel | `src/render/turntable.rs` (273 lines), `src/editor/turntable.rs` (161), `src/ui/render_sheet.rs` (108) | **The base.** Sprite mode moves into its own module and grows; Turntable and Simulation stay where they are. |
| F10 renderer (Classic raytracer and Path Tracer), `FrameBuffer`, tone and grade | `render/job.rs`, `render/pathtrace`, `render/framebuffer.rs` | Renders each cell (`turntable::frame`). |
| Rendered Frame Window (F9) and Render Setup (F10) | `ui/render_window.rs`, `ui/render_setup.rs` | Entry points; the F9 toolbar already has 🎞. |
| Cameras: `ViewCamera` (ortho / perspective, `frame()`, `ortho_height`, `eye()`, `right()`), Create Camera From View | `viewport/camera.rs`, `editor/cameras.rs` | Sprite camera math; pixels-per-unit is set through `ortho_height`. |
| Cel / Toon shading model, Universal Ink Outline, NPR ink, Brush Strokes, Shadow & Reflection Catcher | `materials/`, `render/outline.rs`, `render/npr.rs` | The look of the cells. The catcher gives a separate ground-shadow layer. |
| Default Modeling Lights (headlight rig follows the camera) | `render/lighting.rs` | Already camera-relative. Scene lights and the sun need the new "follow camera" option. |
| Frame stepping | `generators/smoke_sim/sequence.rs` (`show_frame`, `longest`) | The model for stepping a scene through frames. Smoke and fire sims are already an animation source. |
| Character poses (Easy Pose, presets, pose files) | `character/rig/{pose,presets,pose_file}.rs` | A possible interim animation source (§5.4). |
| PNG output | `image 0.25` crate | Atlas and preview. |
| JSON | `serde_json` (already a dependency) | Metadata, replacing the hand-built JSON string. |
| glTF export and the headless example | `io/gltf_export.rs`, `examples/export_village.rs` | Pattern for a headless `examples/render_sprites.rs` batch tool. The `.glb` route stays the "live 3D" option. |
| **Animation timeline** | **Not built yet.** It is the ROADMAP "Animation & Timeline" T1–T6 (T3 = render the timeline to image sequences). | Phase D plugs into it once T1 lands. |

Gaps in today's sprite mode:
- Only one pose, no animation.
- 4 or 8 directions only.
- Framing is fitted to each object's bounds, so two units come out at different scales.
- Lights stay fixed in the world, so the light side changes between directions.
- No pixel-art processing, trim, pivot, padding or per-direction metadata.
- Cells are square only.

## 4. Feature summary

**Sprite Sheet Render** renders one object (or the selection, or the scene) as follows:
- **Directions:** 4, 8, 16 or custom N, with a start angle, turning order and naming scheme.
- **Camera:** orthographic at a pitch preset (2:1 game, true isometric, top-down, side) or a custom angle. Grid alignment is either screen-facing (units) or diamond 45° (buildings on an isometric tile grid).
- **Scale:** fixed **pixels per metre**, shared by every sprite made with the same profile, or fit-to-object.
- **Lighting:** follows the camera (default) or stays fixed in the world.
- **Animation:** Still, Smoke and Fire Simulation, Timeline clips (the Animation & Timeline framework is built first). Each has a frame range, a step and a per-frame duration.
- **Pixel art:**
  - supersample, then a sharp or smooth downscale;
  - an alpha threshold;
  - palette snap (built-in palettes, a loaded palette, or N colours shared across the whole sheet);
  - a 1 px pixel outline;
  - no dithering by default.
- **Output:**
  - transparent background;
  - a pivot at the feet, the same pixel in every direction and frame;
  - trim (none / shared box / per frame);
  - padding and edge extrude;
  - layout: rows = directions × columns = frames, or one sheet per direction or animation;
  - optional power-of-two sizes and a maximum width.
- **Metadata JSON:** the widely used hash format (frame rects, trim rects, source size, duration, `frameTags` per animation × direction, pivot), plus an extra `ilex` block with direction names, angles and pixels-per-metre.
- **Profiles:** saved setting sets (e.g. "RTS Unit 8-dir 2:1, 32 px/m"), so every unit and building in a game comes out matching.
- **Headless:** `cargo run --example render_sprites -- scene.mmax --profile rts_unit --out sprites/` for build pipelines.

## 5. Design

### 5.1 Settings (`render/sprites/settings.rs`)
```text
SpriteSettings {
  source: Selection | Object(id) | Scene,
  directions: DirSet { count: 4|8|16|custom(1..=64), start_deg, clockwise, naming: Compass|Index|Degrees },
  camera: { pitch_deg, preset, grid: ScreenAligned|Diamond45, projection: Ortho },
  scale: PixelsPerMetre(f32) | FitObject { margin },
  cell: { w, h },               // not square-only any more
  pivot: Feet | ObjectPivot | BoundsCentre | Custom(Vec2 in cell),
  lighting: FollowCamera | FixedWorld,
  shadow: None | BakedIn | SeparateSheet,   // via the Shadow Catcher
  anim: Vec<Clip { source, start, end, step, ms_per_frame, name }>,
  pixel: { supersample: 1|2|4, downscale: Sharp|Smooth, alpha_cut: Option<f32>,
           palette: None|Builtin(id)|File(path)|Auto(n), outline_px: Option<Color>, dither: false },
  pack: { layout: DirRowsFramesCols|PerDirection|PerClip, trim: None|Shared|PerFrame,
          padding, extrude, pow2, max_width },
  output: { folder, name, json: true },
}
```
All of it is saved in the scene (serde, `#[serde(default)]`) and in named profiles in prefs.

### 5.2 Directions and camera (`directions.rs`, `camera.rs`)
- Yaw for direction *i*: `start + 360·i/N` (negated for counter-clockwise). It builds on today's `facing_yaw`, so `S` still means "model's front faces the viewer".
- Naming:
  - Compass: 4 = N E S W; 8 = N NE E SE S SW W NW; 16 adds NNE, ENE…
  - Index: `0`–`N-1`.
  - Degrees: `045`.
  - Custom N falls back to Index.
- Pitch presets:
  - **30° (2:1 game)**: sin 30° = 0.5, so a ground square becomes a 2:1 diamond.
  - **35.264° (true isometric)**.
  - **45° (top-down)**.
  - **0° (side view)** for platformers.
  - **Custom.**
- **Diamond 45° grid:** adds 45° to the base yaw, so a building's walls line up with the tile diamond edges. Units keep screen-aligned facings.
- **Pixels per metre:** `ortho_height = cell_h / ppm`. The camera target is placed so the pivot lands on an exact pixel corner, which avoids shimmer between frames.
  - With an ortho camera turning about the vertical axis through the pivot, the pivot projects to the **same pixel in every direction**. This is a test.
- **Fit Object:** today's bounds fit, but the box comes from the union of all frames of all clips, so the scale doesn't change mid-animation.

### 5.3 Lighting
**Follow Camera** rotates every scene light, the sun direction and the HDRI yaw by the same yaw as the direction. This is done on the `RenderScene` copy, so the real scene is untouched. The light then comes from the same screen side in every direction, which is the Isometrify idea and what a game needs. **Fixed World** keeps today's behaviour, for turntables and showcases. Default lights already follow the camera.

### 5.4 Animation sources (`frames.rs`)
A `FrameSource` steps a scene copy to frame *k* and returns false on cancel, the same contract as `sequence::show_frame`.
- **Still:** one frame.
- **Simulation:** existing smoke and fire frame stepping, with start, end and step.
- **Timeline clip** (Phase D; the timeline is built first, decision 5): a named range of the timeline. Several clips (Idle, Walk, Attack) go in one sheet as tags. This is the Ilex version of Isometrify's "every action" loop.

Every frame gets `duration_ms` from the clip's frame rate × step.

### 5.5 Pixel-art pipeline (`pixel.rs`, `palette.rs`)
The steps run on each RGBA cell after rendering, in this order:
1. **Supersample.** Render at `cell × s` with AA off. Downscale with **Sharp** (pick the sample nearest the pixel centre, crisp edges) or **Smooth** (box average).
2. **Alpha cut.** Alpha at or above the threshold becomes 255, below becomes 0. No soft edges, which keeps engine blending clean.
3. **Palette snap.**
   - Nearest colour in linear RGB to a built-in palette, a `.hex`, `.gpl` or `.png` palette file, or **Auto N**.
   - Auto N runs median-cut over **all frames of the sheet at once**, so a colour never changes between frames.
4. **Pixel outline.** 1 px, 4- or 8-connected, drawn outside the alpha mask in the chosen colour. This is separate from the 3D ink outline, which stays available.

Every step is pure (image in, image out) and deterministic, so it's easy to test.

### 5.6 Trim, pivot and packing (`pack.rs`)
- **Trim:**
  - **None.**
  - **Shared:** one box that covers every frame of every direction, so all cells keep the same size and pivot. This is the default and the simplest for engines.
  - **Per Frame:** tightest box per frame; the JSON records the offset.
- **Pivot:** stored in cell pixels before trim and adjusted by each frame's trim offset in the JSON.
- **Layout:**
  - **Rows = directions, columns = frames** (clips side by side, tagged).
  - **One sheet per direction** (Isometrify's layout).
  - **One sheet per clip.**
- **Padding** in pixels between cells, plus optional **extrude** (repeat edge pixels) against texture bleeding.
- **Power of two** and **max width** wrap rows onto more lines when needed.

### 5.7 Metadata JSON (`meta.rs`)
The hash format game tools commonly read, written with `serde_json`. Example for `knight`, 8 directions, clip `walk`, frame 2, direction SE:
```json
{
  "frames": {
    "knight_walk_SE_2": {
      "frame": { "x": 96, "y": 144, "w": 48, "h": 48 },
      "rotated": false, "trimmed": true,
      "spriteSourceSize": { "x": 4, "y": 2, "w": 48, "h": 48 },
      "sourceSize": { "w": 64, "h": 64 },
      "duration": 100
    }
  },
  "meta": {
    "app": "Ilex", "image": "knight.png", "format": "RGBA8888",
    "size": { "w": 384, "h": 384 }, "scale": "1",
    "frameTags": [ { "name": "walk_SE", "from": 24, "to": 31, "direction": "forward" } ],
    "slices": [ { "name": "pivot", "keys": [ { "frame": 0, "bounds": { "x": 0, "y": 0, "w": 64, "h": 64 }, "pivot": { "x": 32, "y": 58 } } ] } ],
    "ilex": { "directions": ["N","NE","E","SE","S","SW","W","NW"], "angles": [0,45,90,135,180,225,270,315],
              "pitch": 30.0, "pixels_per_metre": 32.0, "pivot": { "x": 32, "y": 58 }, "clips": ["idle","walk"] }
  }
}
```
- Frame keys follow the pattern `{name}_{clip}_{dir}_{frame}`.
- Keys are written in a stable order, so output can be diffed.
- The old `turntable::atlas_json` is replaced. A still 4/8-direction sheet keeps the same `frames.{DIR}.frame` fields, so files written by today's sprite mode still load.
- UI text calls this "Sprite JSON (hash format)" and names no other app; the format name appears only in this plan and in Help ▸ Credits if needed.

### 5.8 Profiles and the headless tool
- **Profiles:** `SpriteSettings` without source or output, saved by name in prefs (`prefs.sprite_profiles`), with Save, Load and Delete buttons.
- **Headless tool:** `examples/render_sprites.rs` loads a `.mmax`, applies a profile, renders with the Classic renderer and writes the files. It's for batch builds of a whole unit roster.

## 6. UI

**Placement** (every feature gets a button):
- **Rendering menu:** new `Action::SpriteSheet` "Sprite Sheet Render…", next to today's `Turntable`.
- **Header `»` overflow:** `SpriteSheet`.
- **F9 toolbar:** the existing 🎞 button opens the same dialog.
- **Quad menu ▸ Display:** "Render Sprites of Selection".
- Today's "Turntable / Sprite Sheet" dialog keeps Turntable and Simulation. Its "Isometric Sprite Sheet" tab becomes a button that opens the new dialog, so there is one place for sprites.
- New actions are registered in `src/ui/actions/` and placed in `actions::layout` (`every_action_has_a_button` passes):
  - `SpriteSheet`;
  - `SpritePreviewNextDir` / `SpritePreviewPrevDir`: dialog buttons, plus `[` / `]` while the dialog has focus if those keys are free.

**Dialog** (floating window, Ilex theme, rollouts, right-click resets spinners):
```text
┌ Sprite Sheet Render ─────────────────────────────────────────┐
│ Profile [RTS Unit 8-dir ▾] [Save] [Delete]   Source [Selection ▾]
│ ┌ Preview ───────────────┐  ▸ Directions  4 | 8 | 16 | Custom [8]
│ │  (one direction, live, │     Start 0°  ◉ Clockwise  Names [Compass ▾]
│ │   nearest-neighbour    │  ▸ Camera      Pitch [30° 2:1 ▾]  Grid [Screen ▾]
│ │   zoom ×1 ×2 ×4, pivot │     Scale [32 px/m] | Fit   Cell 64 × 64
│ │   cross, cell border)  │     Pivot [Feet ▾]  Lighting [Follow Camera ▾]
│ └────────────────────────┘  ▸ Animation   [+ Clip] Idle 1–24 step 2 100 ms…
│  ◀ SE ▶   frame ◀ 3/12 ▶     ▸ Pixel Art   Supersample [4×] Sharp|Smooth
│  Zoom ×1 ×2 ×4                  Alpha cut [0.5]  Palette [Auto 32 ▾]  Outline ☐
│                              ▸ Output      Layout [Dirs × Frames ▾] Trim [Shared ▾]
│                                 Padding 2  Extrude ☐  Pow2 ☐  Folder… Name…
│ Sheet: 768 × 512, 96 cells, ~45 s                 [■ Cancel] [🎞 Render Sheet]
└──────────────────────────────────────────────────────────────┘
```
- **Preview:** renders only the chosen direction and frame, with the Classic renderer, at cell size, on a worker thread.
  - It re-renders when a setting changes (latest request wins), with the pixel-art pipeline applied.
  - Zoom is nearest-neighbour.
- **Summary line:** sheet size, cell count and a time estimate from the preview's render time.
- **Sizing:** widgets use the window's available width; there are no fixed pixel widths except the preview square.

## 7. Files (each under 350 lines)

New `src/render/sprites/`, with sprite code moved out of `turntable.rs`:

| File | Content | Est. lines |
|---|---|---|
| `render/sprites/mod.rs` | module docs, re-exports, `SpriteSettings` defaults | 120 |
| `render/sprites/settings.rs` | settings structs and enums, serde, profiles | 180 |
| `render/sprites/directions.rs` | direction sets, naming, yaw, diamond offset | 120 |
| `render/sprites/camera.rs` | ortho sprite camera, pixels-per-metre, pixel-snapped pivot, union-of-frames fit | 150 |
| `render/sprites/lighting.rs` | follow-camera light, sun and HDRI rotation on a `RenderScene` copy | 100 |
| `render/sprites/frames.rs` | `FrameSource`: Still, Simulation, Timeline clip | 160 |
| `render/sprites/pixel.rs` | supersample downscale, alpha cut, pixel outline | 200 |
| `render/sprites/palette.rs` | built-in palettes, `.hex`/`.gpl`/`.png` loading, sheet-wide median cut, nearest snap | 220 |
| `render/sprites/pack.rs` | trim modes, layouts, padding, extrude, pow2, wrapping | 240 |
| `render/sprites/meta.rs` | hash-format JSON via `serde_json`, tags, slices, `ilex` block | 160 |
| `render/sprites/job.rs` | render loop: clips × directions × frames, progress, cancel | 200 |
| `render/sprites/tests.rs`, `tests_pack.rs`, `tests_pixel.rs` | headless tests (§8) | ≤ 300 each |
| `editor/sprites.rs` | dialog state, job, preview worker, profiles | 230 |
| `ui/sprite_sheet/mod.rs` | window, layout, Render / Cancel row | 180 |
| `ui/sprite_sheet/settings_ui.rs` | Directions, Camera, Animation rollouts | 260 |
| `ui/sprite_sheet/output_ui.rs` | Pixel Art and Output rollouts, profiles row | 220 |
| `ui/sprite_sheet/preview.rs` | preview texture, zoom, pivot cross, direction and frame steppers | 160 |
| `examples/render_sprites.rs` | headless batch renderer | 80 |

Edited:
- `render/turntable.rs`: Sprites mode handed to `sprites`; it gets smaller.
- `editor/turntable.rs` and `ui/render_sheet.rs`: link to the new dialog.
- `ui/actions/{mod,layout,run,tips}.rs`: new actions.
- `prefs`: profiles.
- Help pages, `PROJECT_STATUS.md`, `ROADMAP.md`.
- Help ▸ Credits: the Isometrify credit.

## 8. Headless tests

- **Directions:**
  - 4/8/16/custom give N cameras;
  - names per scheme;
  - yaw steps of 360/N;
  - clockwise vs counter-clockwise;
  - S faces the model's front (today's test kept);
  - diamond mode adds 45°.
- **Pivot:** the feet point projects to the same pixel (±0.01 px) in every direction and every frame, and sits on a pixel corner.
- **Scale:**
  - with pixels-per-metre, a 1 m cube is `ppm` pixels tall in the side view at 0° pitch, whatever object is chosen;
  - two objects of different size give the same scale;
  - Fit uses the union of all frames.
- **Lighting:** Follow Camera turns a scene light by the direction's yaw (the light's screen-space direction is equal across directions); Fixed World leaves it alone.
- **Frame count:** `clips × directions × ceil((end-start+1)/step)`; step and settle handled; durations = step × 1000 / fps.
- **Sheet size:** for each layout, with padding, extrude, pow2 and max-width wrap, sizes match the formula, and no two cell rects overlap.
- **Trim:**
  - Shared gives one rect for all frames;
  - Per Frame gives the tight box of a known test image;
  - pivot and `spriteSourceSize` round-trip back to the untrimmed pixel.
- **Pixel art:**
  - Sharp downscale of a checker keeps hard edges;
  - alpha cut leaves only 0 or 255;
  - Auto N gives at most N distinct colours across the whole sheet;
  - snap is nearest;
  - the outline is exactly 1 px and only outside the mask.
- **JSON:**
  - parses with `serde_json`;
  - every frame rect lies inside `meta.size`;
  - tags cover the right ranges;
  - key order is stable;
  - a still 8-direction sheet still has the `frames.SE.frame` fields.
- **Determinism:** rendering a tiny scene twice (Classic renderer, 16 px cells, fixed seed) gives byte-identical PNG and JSON.
- **End to end:** box primitive, 4 directions × 3 frames (Simulation, and a Timeline clip once it exists), written to a temp folder; the PNG size and JSON frames match. Same pattern as today's `sprite_sheet_renders_to_disk`.
- **UI:** `every_action_has_a_button`, plus an action-run test that opens the dialog.

## 9. Build phases

**Order (decision 5):** Animation & Timeline T1–T3 (ROADMAP) comes first. Sprite phases A–C don't depend on it and can follow straight after it. Phase D then adds Timeline clips.

Each phase ends with `cargo clippy --all-targets` clean, the lib tests passing, no file over 350 lines, and a commit and push.

- **Phase A, core, still sprites (≈ 1 day):**
  - `render/sprites/` with directions, camera (pixels-per-metre, pivot), follow-camera lighting, pack (layouts, trim, padding), meta (JSON);
  - today's Sprites mode moved over;
  - tests.
  - Result: correct 4/8/16/N still sheets with a pivot and full JSON.
- **Phase B, pixel art (≈ 0.5–1 day):** supersample downscale, alpha cut, palettes (built-in, file, Auto N), pixel outline, tests. Check renders sent to Holly.
- **Phase C, UI and preview (≈ 1 day):**
  - the Sprite Sheet Render dialog with live one-direction preview;
  - profiles;
  - actions and layout;
  - Turntable dialog link;
  - help and screenshots.
- **Phase D, animation (≈ 0.5 day, after Timeline T1–T3):**
  - `FrameSource` with Still, Simulation and **Timeline clip** sources;
  - named clips (Idle, Walk, Attack…) from timeline ranges, with durations and tags;
  - no interim Pose Cycle (decision 5).
- **Phase E, pipeline (≈ 0.5 day):**
  - `examples/render_sprites.rs`;
  - Shadow as a separate sheet (via the Shadow Catcher);
  - a short "importing into a C# engine" note in Help with the JSON fields.

## 10. Decisions (answered by Holly)

Everything below is a **setting in the dialog and in saved profiles**. The defaults are what a new profile starts with.

| # | Topic | Holly's answer | Plan |
|---|---|---|---|
| 1 | Directions | Customizable | 4 / 8 / 16 / custom N (1–64), start angle, clockwise or counter-clockwise, names Compass / Index / Degrees, plus a **Custom Names** list (one name per direction) to match any engine's order. Default: 8, clockwise from N, Compass. |
| 2 | Elevation | Customizable | Presets 30° (2:1), 35.264° (true isometric), 45°, 0° (side), plus a free **Custom** spinner (0–90°) and the Screen / Diamond 45° grid choice. Default: 30°. |
| 3 | Size | Options for different sizes | **Cell size presets:** 16, 24, 32, 48, 64, 96, 128, 192, 256, 512 px, square or **W × H custom**. **Pixels-per-metre presets:** 8, 16, 24, 32, 48, 64, plus custom, or **Fit Object**. Profiles carry both, e.g. "Unit 64 px @ 32 px/m", "Building 256 px @ 32 px/m", "Icon 32 px Fit". Default: 64 × 64 @ 32 px/m. |
| 4 | Lighting | Customizable | Follow Camera / Fixed World, plus a **Light Angle** spinner that turns the followed rig, so the light side is a choice. Default: Follow Camera. |
| 5 | Animation | Build the animation framework first | **Animation & Timeline T1–T3** (keys, time slider and playback, render to image sequences) is built **before** this feature's animation phase. Sprite phases A–C can run before or after it; Phase D uses Timeline clips directly, so the interim Pose Cycle is dropped. |
| 6 | Pixel look | Customizable | Every step is optional and set per profile: supersample 1/2/4×, Sharp / Smooth downscale, alpha cut on/off + threshold, palette None / built-in / file / Auto N, outline on/off + colour + 4/8-connected, the 3D ink outline on/off. Default: 4× Sharp, alpha cut 0.5, no palette, no outline. |
| 7 | Trim | "Which is the best?" | **Shared trim is the default; Per Frame stays an option.** Shared: every frame keeps one cell size and the pivot stays the same pixel in every direction and frame, so the engine draws each sprite at a fixed offset with no per-frame maths. This suits RTS units, which are drawn many times a frame. It still crops the empty margin around the whole animation, which is most of the waste. Per Frame packs tighter (often 20–40 % smaller sheets for long, wide animations) but needs the per-frame offset from the JSON at draw time. Use it for big effects or very large sheets. **None** is also kept. |
| 8 | Layout | Separate or with a layout | **Layout** choice: Single sheet (rows = directions, columns = frames), One sheet per direction, One sheet per clip, One sheet per clip × direction. Each has its own JSON, or one combined JSON for all sheets (a toggle). Plus padding, extrude, power of two and max width. Default: Single sheet. |
| 9 | Shadows | Customizable | None / Baked In / Separate Sheet (same layout and rects, from the Shadow Catcher), plus Shadow Opacity and a Flatten-to-Colour option for a plain pixel-art drop shadow. Default: None. |

## 11. Out of scope and risks

- **Out of scope:**
  - Perspective sprites (ortho only).
  - GIF or video previews.
  - Normal-map sprite sheets for 2D lighting. Possible later as an extra AOV sheet from the existing AOV support.
- **Render time:** 8 directions × 3 clips × 12 frames = 288 renders. At 64 px with the Classic renderer this takes seconds; the Path Tracer at 256 px can take minutes. The summary line shows the estimate, and Cancel works per frame.
- **Animation depends on Timeline T1.** Phase D splits so Still and Simulation ship first.
