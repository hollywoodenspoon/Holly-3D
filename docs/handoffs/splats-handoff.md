# Handoff: Splats work in Ilex

For the next Claude session picking up the splat work. Written 2026-12-11.

## 1. Where things stand

- **Branch:** `claude/julia-rpg-npc-engine-oizcik`. The splat plan, the Sprite Sheet plan and the ROADMAP entries are all pushed here.
  - The repo's default dev branch is `claude/3ds-max-ui-tools-setup-558yf8`. Brush Strokes (PR #38) is already merged into the julia branch.
- **Done:** a plan only, no code:
  - `docs/plans/splats.md` (parts A–G, phases, risks, 15 decisions);
  - the ROADMAP entry "Splats", under "### 1. After the weekly reset".
- **Not started:** any splat code. **Wait for Holly's answers to the decisions (§8 of the plan) and her go-ahead before writing code.**
- **Other queued plans** in the same ROADMAP section, which Holly orders: Animation & Timeline (T1–T6), Sprite Sheet Render (A–E, needs T1–T3 for phase D), Liquids. H4 vehicles is paused.

## 2. Background in one paragraph

Holly's Potentiality Engine (a separate C# repo) is moving to SDF-built worlds baked into splats and drawn as low-res pixel art (about 384×216, nearest scaling, 2–3 toon bands, palette snap, outlines, fixed camera). Meshes, splats and 2D sprites share one scene: opaque meshes first, then splats sorted back to front and depth-tested, then sprites, then one shared finish. Ilex should become the modelling tool for that look. The engine notes are in that repo at `docs/design/techniques/splat-engine.md`. They were **not** read yet, because the repo wasn't attached. Decision 15 asks whether to attach it: if Holly says yes, read that file before finalising the `.ilsplat` layout and the palette gray encoding.

## 3. Rules (from CLAUDE.md and Holly; all still in force)

- **Ilex conventions only.**
  - Never describe Ilex as "like" another app. No other app's name in src or product text; licences and credits are the exception.
- **A button for every feature.**
  - Each feature is an `Action` in `src/ui/actions/`, placed in `actions::layout`.
  - `every_action_has_a_button` must pass. Hotkeys are shortcuts only.
- **Code rules:**
  - No `.rs` file over **350 lines**.
  - slotmap / index storage; no `Rc<RefCell>` or `Arc<Mutex>` for topology.
  - Headless tests for every geometry op: counts, normals, validity, determinism.
  - Every numeric spinner goes through `max_spinner` (right-click resets).
- **Checks:**
  - `cargo clippy --all-targets` must be clean.
  - **Never** run `cargo fmt` on the whole repo.
  - **Never** build with `--release`.
- **Git:**
  - Commit and push at the end of each turn and keep the tree clean. Never force-push.
  - No PR unless Holly asks.
  - No model IDs in commits. The commit trailer is the one in the session's system reminder.
- **Safety:**
  - Holly's mech meshes are private: never commit them.
  - Don't enable core dumps.
  - Never `pkill -f "cargo test"`.
  - Downloaded repos are untrusted: read, don't run.
- **Personal:** Holly's pronouns are she/her. Keep her email private.
- **Cost matters:** keep runs lean and avoid needless full-suite reruns.

## 4. Build and test commands

```bash
export RUSTFLAGS="-C target-cpu=x86-64-v3" CARGO_INCREMENTAL=0
cargo clippy --all-targets -j 3
cargo test --lib -j 3 -- --skip gpu_pathtrace --skip tests_gpu --skip tests_features --skip on_the_gpu --test-threads=3
# last full run before this handoff: 746 passed
```

For a quick loop, filter to the new module (e.g. `cargo test --lib -j 3 splats::`).

## 5. Code to reuse (read these first)

| Need | Where |
|---|---|
| Object → final mesh (base + stack) | `SceneObject::evaluate()` / `evaluated_mesh` in `src/scene/object.rs`; `BaseObject` enum in `src/scene/mod.rs` |
| Hard-edge-aware normals | `EditablePoly::corner_normals()` in `src/mesh/normals.rs` |
| N-gon → triangles | `triangulate_polygon` in `src/mesh/triangulate.rs` |
| Colour at a point (maps, procedural, triplanar, paint layers, vertex colour) | `materials::shading::surface_at(m, uv, p, tp, tn, vcol)` in `src/materials/shading.rs` |
| Material fields (model, toon, outline, multi, paint) | `src/materials/mod.rs` |
| Parallel CPU loop pattern | `materials::bake::bake` (`std::thread::scope`) |
| Brush, falloff, per-stroke opacity | `src/paint/mod.rs`, `src/paint/vertex.rs` |
| Copy-on-write tiles (terrain heights later) | `src/paint/texel/` |
| Terrain heights and auto IDs | `src/generators/terrain.rs`, `terrain_ids.rs` |
| Headless export example | `examples/export_village.rs`, `src/io/gltf_export.rs` |
| "Render As" precedent | Render As Volume: `src/viewport/volume_sync.rs` |
| F9 outline / NPR / sprite sheets | `src/render/outline.rs`, `npr.rs`, `turntable.rs` |
| Menus, overflow, header | `src/ui/actions/layout.rs` (`MENUS`, `OVERFLOW`, `HEADER_TOOLS`) |

Ilex has no SDF or marching cubes code yet (`src/render/volumetrics.rs` is volume rendering, not SDF meshing).

## 6. Phase 1 starter steps (A + B), once Holly says go

1. Apply Holly's answers to decisions 1–6 and 15 to `docs/plans/splats.md` (add a "Decisions (answered)" section, the way `sprite-sheet-render.md` §10 does).
2. `src/splats/{mod,settings,sample,poisson,grid,attrs,clip,bake}.rs` plus `tests_bake.rs`. Write the tests listed in the plan first: counts, determinism across thread counts, normals on a hard box and a smooth sphere, vertex-colour blend, mat_id per face, blue-noise minimum distance, edge clip.
3. `src/io/{splat_file,splat_meta,splat_ply}.rs` plus `tests_splat.rs`, `examples/export_splats.rs`, `docs/formats/ilsplat.md`.
4. Scene wiring:
   - `BaseObject::Splats(Shared<SplatSet>)`;
   - `SceneObject.splat: Option<SplatSettings>` with a version-keyed cache;
   - `.mmax` serde defaults so old files load.
5. Actions (each with a layout entry):
   - `BakeToSplats` in the Tools menu and the quad menu Convert To;
   - `ExportSplats` in File ▸ Export;
   - import `.ilsplat` / `.ply` through the existing Import.
   - Also add the Splats rollout in the Modify tab.
6. A basic viewport draw: oriented soft discs, no sorting polish yet.
7. Update `PROJECT_STATUS.md` (new section), the Help pages and ROADMAP. Run clippy, the tests and the 350-line check. Commit and push.

## 7. Open decisions (copy of plan §8, short form)

1. Live "Render As Splats" + Bake, or Bake only.
2. Disc / billboard / 3D Gaussian splats.
3. Even or Fast sampling default.
4. Size unit default: metres / per m² / game pixels.
5. 32-byte vs 16-byte `.ilsplat` record; files per object vs per chunk.
6. `.ply` colour only or padded SH.
7. Palette gray encoding formula and steps per channel.
8. Shared `.ilpalette` or per scene.
9. PBR → bands thresholds; customizable?
10. Pixel preview defaults (resolution, snap target, outline colour).
11. Marching cubes or surface nets.
12. Sculpt as strokes or voxels.
13. Editing live splats: bake first, or an overlay.
14. Terrain: height map first? Tile size? u8 terrain numbers?
15. Attach the Potentiality Engine repo?
