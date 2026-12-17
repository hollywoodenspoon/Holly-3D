# Plan: RTS Base Prefabs (build-up states and destruction)

Status: **plan, decisions answered (§9).** No code has been written for it yet.

## 1. Goal

A new set of Demiurge prefabs for a classic isometric real-time-strategy base: headquarters, power, barracks, factories, refinery, radar, airfield, and real-world field fortifications (sandbags, pillboxes, foxholes, trenches, barbed wire, tank barriers). There are no super-weapons. Every building can show:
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
3. **Barracks**: low blocks, a parade pad, a flag mast; the door opens.
4. **Vehicle Factory**: a wide arched hangar with a roller door that opens, and a gantry crane.
5. **Ore Refinery**: tanks and silos, a conveyor or unloading dock, and an arm that swings.
6. **Storage Silo**: a pair of silos; the fill level shows.
7. **Radar / Comms Centre**: a lattice mast and a dish that turns.

### B. Advanced buildings (wave 2)
8. **Airfield**: a runway pad with markings, a control tower and a hangar.
9. **Helipad**: a pad with an "H" or ring marking, landing lights and a small hut.
10. **Naval Yard**: a dock on water, a crane and a slipway.
11. **Tech Lab**: a modern block with glass and antennas.
12. **Repair Bay**: an open pad with an overhead gantry and arms.

No super-weapons and no Advanced Power Plant.

### C. Field fortifications (wave 3: real-world, modern-warfare designs)
13. **Sandbags and blast barriers**: modern fabric-and-wire-mesh blast-barrier cubes filled with earth (stackable, one or two high), concrete T-walls and road barriers, plus sandbag walls (straight, curved, corner, along a spline), sandbag rings for a machine-gun nest or mortar pit, and sandbag-lined windows and doorways. Bags are laid in staggered courses, slightly squashed, with seeded variety; the height is set in courses.
14. **Pillboxes**: modern square and hexagonal concrete pillboxes and precast guard posts with firing slits, a blast wall in front of the entrance, optional earth banked up to the slits, and a camouflage net option. Low, half-buried and two-storey variants.
15. **Bunker**: a larger buried command or shelter bunker, with an earth mound, concrete entrance, stair down, ventilation pipes and an aerial.
16. **Foxholes**: one- and two-man holes with a spoil berm and a sandbag lip; a weapon pit variant with a firing step.
17. **Trenches (paused, Holly's decision 11)**: drawn along a spline. Options: straight or zig-zag (fire bays and traverses), depth, width, revetments (timber planks, wattle, corrugated sheet, sandbags), duckboards on the floor, a firing step, parapet and parados berms, dugout entrances, and a communication-trench variant.
18. **Razor and barbed wire**: concertina razor-wire coils (single, double, triple stack), wire on steel screw pickets, a double-apron fence, wire topping on walls, and low trip wire. Modelled **thick** so it stays visible at sprite size (decision 10).
19. **Tank barriers (Panzersperre)**: concrete dragon's teeth in rows, steel Czech hedgehogs, concrete blocks and road barriers, rail-section posts, and an anti-tank ditch with a spoil bank.
20. **Other field works**: machine-gun nest, mortar pit, gun pit or revetment for a parked vehicle (an earth horseshoe), observation post, checkpoint with a barrier boom that lifts, camouflage nets over poles.
21. **Walls and gate**: concrete and chain-link wall pieces (straight, corner, T, end, gate) on the cell grid or along a spline; the gate opens.
22. **Towers**: a steel or precast watchtower, and a searchlight tower whose light turns.
23. **Gun emplacements**: a sandbagged or concrete gun position with a turret and gun, using the existing Turret / Main Gun flags; an anti-aircraft gun pit.

#### Digging into the ground
Foxholes, pits, ditches and buried bunkers go **below Z = 0**. With a ground tile on, the tile is cut so the hole shows. Without one, the prefab brings its own small patch of ground with the hole in it. On Terrain, the Drop on Surfaces option places it, and cutting into the terrain itself waits until trenches resume.

### D. Base props (wave 4)
Tents, fuel tanks, ammo crates, container stacks, comm towers, barrels, sandbag rings, floodlights, parked trucks and forklifts. Most of these already exist and get an RTS look.

## 4. Footprint and pad

- **Scale**: real-world metres, in proportion to the prefabs already in Ilex (a barracks sits beside an existing house at the size it would in life). Footprints snap to a whole-metre grid, and the JSON gives the footprint in metres (decision 2).
- **Pad**: a raised foundation slab that fills the footprint, with an optional bevelled edge.
- **Ground tile** under the pad: Grass, Dirt, Sand, Concrete, Snow or None. This gives the "diorama tile" look of the references, and switching it off gives a clean game sprite.
- The ground is at Z = 0 and the front faces −Y, like every other prefab. The JSON gives the footprint and the cell the origin sits in.

## 5. Build-up states

A **Build Progress** spinner (0–100 %) on every RTS prefab, plus a **Build Steps** count (default 5) for export.

### How it builds
Every part the generator makes is tagged with a **build stage**:

Buildings:

| Stage | What shows |
|---|---|
| 0. Marked out | The pad outline, corner stakes, a few crates |
| 1. Foundation | The slab and the footings |
| 2. Frame | The steel or concrete frame, with scaffolding round it |
| 3. Walls | The walls rise behind the scaffold, cut off by a rising level |
| 4. Roof and fittings | The roof, roof clutter, doors and windows go in |
| 5. Complete | The scaffold is gone and the team trim is on |

Field works build in their own order:

| Stage | What shows |
|---|---|
| 0. Marked out | Tape or stakes along the line |
| 1. Half dug | The hole at half depth, a spoil heap beside it, shovels |
| 2. Dug | Full depth, spoil shaped into the berms |
| 3. Revetted | Planks, sheet or sandbags lining the walls; duckboards |
| 4. Complete | Sandbag lip, wire, camouflage |

Sandbag walls rise course by course; wire goes in picket by picket; pillboxes go shuttering → poured concrete → earth banked up.

Within a stage, parts appear in order from the ground up. The part being built is cut by a horizontal plane at its progress height, so the walls look half built. This uses the existing slice code: the cut closes the part, so it is never hollow.

### Build style (decision 4)
**Scaffold construction** only: the stages above, with scaffolding, a site crane on the bigger buildings, and crates and material stacks. Build Steps defaults to **5** (decision 5).

## 6. Damage states

Reuse `generators/ruin` and add RTS-specific touches:

| RTS state | From Ruin | Added for RTS |
|---|---|---|
| Intact | Intact | None |
| Damaged | Light | Scorch marks, broken windows, a smoke point |
| Heavily Damaged | Heavy | Holes, a bent mast, fire points, a stopped dish |
| Destroyed | Ruin | A burnt shell on the pad, wreck clutter, embers |
| Rubble | Rubble | A rubble mound; the pad stays, so the footprint still reads |

- **Field works** damage their own way: sandbags burst and slump, trench walls cave in, revetments splinter, wire is cut into gaps, dragon's teeth chip and crack, a pillbox's slit is blown open, and shell craters appear around them.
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
- each file in two versions, `…_tile.glb` with the ground tile and `…_pad.glb` with the pad only;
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

## 9. Decisions (Holly, answered)

### Answers
1. **List:** §3 as revised: no Advanced Power Plant, no super-weapons, real-world field fortifications added.
2. **Scale:** in proportion to the prefabs already in Ilex (real metres).
3. **Factions:** three neutral military looks (for example Olive Drab, Desert Tan and Urban Grey), original Ilex presets. Each building has **team-colour areas** (ID 64: stripes, panels, flags, door frames) that the game recolours.
4. **Build style:** scaffold construction.
5. **Build Steps:** 5.
6. **Damage:** the five states in §6, and team trim burns off when Destroyed.
7. **Ground tile:** both. Export writes each state with the ground tile and with the pad only.
8. **Detail:** the same level as the existing prefabs, plus a bit more (roof clutter, panel lines, vents, lights).
9. **Order:** core buildings first.
10. **Wire:** thick, so it is visible.
11. **Trenches:** paused.
12. **Era:** modern warfare.

### The original questions

1. **Building list:** is §3 right? What should be added, cut or renamed? Are there faction-specific buildings?
2. **Cell size:** what is one cell in metres in your game? (default 1 m)
3. **Faction looks:** how many, and what feel? For example clean steel with blue trim, red brick and tiled roofs, olive desert camouflage. They would be original Ilex style presets (materials and roof forms), with team colour on top.
4. **Build style:** Construction, Rise, Assemble, or all three as a choice?
5. **Build Steps:** how many frames for building up? (5 by default; 8–16 for a smooth build animation)
6. **Damage states:** are the five in §6 right? Does team trim burn off when Destroyed?
7. **Ground tile:** should exported states include the ground tile, or just the pad?
8. **Detail level:** low-poly flat-shaded like the first two reference images, or detailed like the others? This decides how much roof clutter, pipes and panel lines each building gets.
9. **Order:** core buildings first (wave 1), or field fortifications first?
10. **Barbed wire at sprite size:** real thin wire geometry, or a simpler look (flat strips with an alpha texture) that reads better as a small sprite?
11. **Trenches on Terrain:** should trenches and foxholes also cut into a Demiurge Terrain when dropped on it, or only into their own ground patch for now?
12. **Era:** should the field works look Second-World-War (timber, wattle, concrete), modern (HESCO-style barriers, razor wire), or both as a style choice?

## 10. Build order and size

| Step | Work | Rough size |
|---|---|---|
| R1 ✅ (status §83) | RTS Base category, the three faction looks with team-colour areas, footprint and pad, ground tile, build-stage tags, Build Progress spinner with the slice cut, the RTS damage mapping, effect points | 1 day |
| R2 ✅ (status §84) | Wave 1: the seven core buildings with their working parts | 1.5–2 days |
| R3 ✅ (status §85) | Export RTS States (multi-node export, JSON) and help pages; jointed moving nodes done (status §87); per-pose files still to come | 0.5 day |
| R4 ✅ | Wave 2: five advanced buildings | 1 day |
| R5 ✅ | Wave 3: field fortifications (sandbags and blast barriers, pillboxes, bunker, foxholes, razor wire, tank barriers, pits, checkpoint, walls, towers, gun emplacements), with their build stages and damage; trenches later | 1.5–2 days |
| R6 | Wave 4: props | 0.5 day |

That is about 6–7 days in total. The first buildable, destroyable, exportable building is ready after R1 + R3 plus one building from R2, about 2 days in.

**Tests (headless, as for every generator):**
- every RTS prefab at every build step and damage state is a valid mesh with UVs and material IDs;
- polygon count rises with build progress;
- the pad stays at every damage state;
- (when trenches resume) trenches follow their spline, stay below ground with closed walls, and zig-zag bays alternate;
- sandbag courses stagger and wire coils stay inside their footprint;
- moving parts have joints with pivots inside the footprint;
- the export writes the listed files and a JSON that matches them.
