# Plan: RTS Base Prefabs (build-up states and destruction)

Status: **plan, decisions open (§9).** No code has been written for it yet.

## 1. Goal

A new set of Demiurge prefabs for a classic isometric real-time-strategy base: headquarters, power, barracks, factories, refinery, radar, airfield, defences and walls. Every building can show:
- **Build-up states**, from an empty marked-out pad to the finished building;
- **Damage states**, from intact to a burnt-out shell on its pad;
- **Working parts**: a dish that turns, a turret that aims, a door that opens.

The designs are Ilex's own. Holly's reference images set the *mood* (chunky readable shapes, a raised base pad, strong silhouettes, team-colour trim, roof clutter), not the buildings. No building copies a specific game's design, name or faction look.

Every state exports as a `.glb` (through the Export States pipeline from status §82) for sprite rendering, plus a JSON file with the footprint, build steps, damage steps, effect points and team colour.

## 2. What Ilex already has (reuse, don't duplicate)

| Need | Existing piece |
|---|---|
| Procedural buildings with seed, width, length, floors, detail | `generators/buildings` (`BuildingParams`, `Ctx`, `Kit`) |
| Industrial parts | `buildings/industry.rs`: `lattice` towers, `silo`, `tank`, `stack`, `pipe`, `pipe_rack`, `ladder`, `dock_door`, `container`, `fence`, `heap` |
| Destruction | `generators/ruin`: six levels (Intact → Light → Heavy → Collapse → Ruin → Rubble), a load-path stress model, rubble mounds, embers (ID 25) |
| Placing, thumbnails, favourites | Prefab Library and place mode (`editor/place.rs`, `ui/buildings_browser.rs`) |
| Team colour | Material ID 64 / *Team Coloured* materials → the `teamcolor` material on export |
| Moving parts and per-state export | Assembly joints, Turret / Main Gun flags, Pose States and Export States |
| Sprite rendering | Sprite Sheet Render plan (`docs/plans/sprite-sheet-render.md`) |

## 3. The building set

A new Prefab Library category, **RTS Base**, with four sub-groups. Each entry lists its working parts.

### A. Core buildings (wave 1)
1. **Command Centre**: the main base building; a big footprint, a mast and a roof dish.
2. **Power Plant**: a block with a stack or cooling tower and transformers; a smoke point at the top.
3. **Advanced Power Plant**: a reactor dome or turbine hall; a glow on the roof.
4. **Barracks**: low blocks, a parade pad, a flag mast; the door opens.
5. **Vehicle Factory**: a wide arched hangar with a roller door that opens, and a gantry crane.
6. **Ore Refinery**: tanks and silos, a conveyor or unloading dock, and an arm that swings.
7. **Storage Silo**: a pair of silos; the fill level shows.
8. **Radar / Comms Centre**: a lattice mast and a dish that turns.

### B. Advanced buildings (wave 2)
9. **Airfield**: a runway pad with markings, a control tower and a hangar.
10. **Helipad**: a pad with an "H" or ring marking, landing lights and a small hut.
11. **Naval Yard**: a dock on water, a crane and a slipway.
12. **Tech Lab**: a modern block with glass, domes and antennas.
13. **Repair Bay**: an open pad with an overhead gantry and arms.
14. **Super-weapon**: an original Ilex design, for example an orbital uplink dish or a missile silo with doors that open.

### C. Defences and walls (wave 3)
15. **Wall pieces**: concrete, sandbag and chain-link, as straight, corner, T, end and gate pieces that snap on the cell grid. They can also run along a spline.
16. **Gate**: it opens.
17. **Gun Turret**: a turret and gun, using the existing Turret / Main Gun flags.
18. **Anti-Air Turret**: a twin or quad launcher.
19. **Pillbox / Bunker**: a low concrete dome with slits and sandbags.
20. **Watchtower and Searchlight Tower**: the light turns.

### D. Base props (wave 4)
Tents, fuel tanks, ammo crates, container stacks, comm towers, barrels, sandbag rings, floodlights, parked trucks and forklifts. Most of these already exist and get an RTS look.

## 4. Footprint and pad

- **Cell grid**: every RTS building has a footprint in cells (e.g. 2×2, 3×3, 4×3). *Cell Size* defaults to 1 m (decision 2).
- **Pad**: a raised foundation slab that fills the footprint, with an optional bevelled edge.
- **Ground tile** under the pad: Grass, Dirt, Sand, Concrete, Snow or None. This gives the "diorama tile" look of the references, and switching it off gives a clean game sprite.
- The ground is at Z = 0 and the front faces −Y, like every other prefab. The JSON gives the footprint and the cell the origin sits in.

## 5. Build-up states

A **Build Progress** spinner (0–100 %) on every RTS prefab, plus a **Build Steps** count (default 5) for export.

### How it builds
Every part the generator makes is tagged with a **build stage**:

| Stage | What shows |
|---|---|
| 0. Marked out | The pad outline, corner stakes, a few crates |
| 1. Foundation | The slab and the footings |
| 2. Frame | The steel or concrete frame, with scaffolding round it |
| 3. Walls | The walls rise behind the scaffold, cut off by a rising level |
| 4. Roof and fittings | The roof, roof clutter, doors and windows go in |
| 5. Complete | The scaffold is gone and the team trim is on |

Within a stage, parts appear in order from the ground up. The part being built is cut by a horizontal plane at its progress height, so the walls look half built. This uses the existing slice code: the cut closes the part, so it is never hollow.

### Build styles (decision 4)
- **Construction**: the stages above (scaffold, cranes, crates).
- **Rise**: the finished building rises out of the ground through a glowing slab, the classic "deploy" look. This is cheaper to render and reads well at sprite size.
- **Assemble**: the parts drop into place from above in stage order.

## 6. Damage states

Reuse `generators/ruin` and add RTS-specific touches:

| RTS state | From Ruin | Added for RTS |
|---|---|---|
| Intact | Intact | None |
| Damaged | Light | Scorch marks, broken windows, a smoke point |
| Heavily Damaged | Heavy | Holes, a bent mast, fire points, a stopped dish |
| Destroyed | Ruin | A burnt shell on the pad, wreck clutter, embers |
| Rubble | Rubble | A rubble mound; the pad stays, so the footprint still reads |

- The pad and the ground tile never collapse, so a destroyed building still marks its cells.
- **Effect points** (fire, smoke, sparks) are exported as named empty nodes and listed in the JSON. The game spawns its own effects there, and nothing animated has to be baked into the sprite.
- Team trim stays visible on damaged states and burns off on Destroyed (decision 6).

## 7. Working parts

Every moving part is a separate jointed part. This reuses the Assembly, so Pose States work on RTS buildings with no new system:
- **Turn**: radar dish, searchlight, turret (Revolute joint about Z).
- **Pitch**: gun barrel, launcher (Revolute about X, with limits).
- **Slide or Swing**: factory roller door, gate, silo doors, refinery arm.

Export States grows from three fixed nodes (`body`, `turret`, `gun`) to **any number of named moving nodes**, each with its pivot and axis in the JSON. The current three-node mech export stays as it is.

## 8. Export

**Export RTS States…** writes one `.glb` per state the user ticks:
- `<name>_build_<n>.glb` for each Build Step;
- `<name>_<damage>.glb` for each damage state;
- `<name>_<pose>.glb` for each saved Pose State (e.g. door open);

plus `<name>.json` with:
- footprint (cells and cell size) and origin cell;
- the list of states and files;
- moving nodes with pivots, axes and limits;
- effect points per damage state;
- team material name;
- units and axes: metres, +Y up, +Z forward, as in Export States.

Rendering to sprites is the job of the Sprite Sheet Render plan. It gains a batch mode: render every state from the JSON in one go.

## 9. Decisions for Holly

1. **Building list:** is §3 right? What should be added, cut or renamed? Are there faction-specific buildings?
2. **Cell size:** what is one cell in metres in your game? (default 1 m)
3. **Faction looks:** how many, and what feel? For example clean steel with blue trim, red brick and tiled roofs, olive desert camouflage. They would be original Ilex style presets (materials and roof forms), with team colour on top.
4. **Build style:** Construction, Rise, Assemble, or all three as a choice?
5. **Build Steps:** how many frames for building up? (5 by default; 8–16 for a smooth build animation)
6. **Damage states:** are the five in §6 right? Does team trim burn off when Destroyed?
7. **Ground tile:** should exported states include the ground tile, or just the pad?
8. **Detail level:** low-poly flat-shaded like the first two reference images, or detailed like the others? This decides how much roof clutter, pipes and panel lines each building gets.
9. **Order:** core buildings first (wave 1), or defences and walls first?

## 10. Build order and size

| Step | Work | Rough size |
|---|---|---|
| R1 | RTS Base category, footprint and pad, ground tile, build-stage tags, Build Progress spinner with the slice cut, the RTS damage mapping, effect points | 1 day |
| R2 | Wave 1: eight core buildings with their working parts | 1.5–2 days |
| R3 | Export RTS States (multi-node export, JSON) and help pages | 0.5 day |
| R4 | Wave 2: six advanced buildings | 1–1.5 days |
| R5 | Wave 3: walls, gate, turrets, bunker, towers | 1 day |
| R6 | Wave 4: props, faction style presets | 0.5–1 day |

That is about 5–7 days in total. The first buildable, destroyable, exportable building is ready after R1 + R3 plus one building from R2, about 2 days in.

**Tests (headless, as for every generator):**
- every RTS prefab at every build step and damage state is a valid mesh with UVs and material IDs;
- polygon count rises with build progress;
- the pad stays at every damage state;
- moving parts have joints with pivots inside the footprint;
- the export writes the listed files and a JSON that matches them.
