//! Help page content, part 3: Phase 10A / 10B characters and the Ilex names.

use super::pages::*;
use crate::editor::CommandTab;
use crate::ui::actions::Action;
use Block::*;

pub const CHARACTERS: Page = Page {
    id: "characters",
    title: "17. Characters and creatures (MakeHuman)",
    blocks: &[
        P("The MakeHuman window builds RPG characters on the MakeHuman hm08 base body (CC0), so every human, elf, dwarf or anime hero starts from a real, clean-topology body."),
        Shot(
            "characters",
            &[
                m(960.0, 660.0, "An Elf in the Wave pose"),
                m(1070.0, 790.0, "A Dire Wolf creature"),
                m(560.0, 160.0, "Studio tiles: click one, then click or drag in a viewport"),
            ],
        ),
        H("Making a character"),
        Steps(&[
            "Click MakeHuman on the header (or Tools > MakeHuman..., the Characters tab, or Create > Geometry — Characters & Creatures). The window has tabs: Main, Body, Face & Body Detail, Hair, Eyes, Clothes, Skin, Pose, Face Cloner, Stylised and Library; the Modify tab shows the same controls as rollouts.",
            "Click an archetype (Human, Elf, Dwarf, Goblin, Orc, Chibi, Anime Hero or Anime Heroine), then click in a viewport to place it, feet on the ground, or drag to set its height. The tool stays armed; Place ... at Origin drops one at 0,0,0.",
            "Body (MakeHuman Macros): Gender, Age, Muscle, Weight, Height, Proportions, Breast size and firmness, and the African / Asian / Caucasian mix.",
            "Anime Ratio grows the head and eyes and slims the body toward a toon look; 0 keeps realistic proportions.",
            "Randomise (Main tab): Everything, Body only or Face only, with Keep gender and a Face variation amount. 🎲 Randomise makes a new person; Apply Seed rebuilds the one a seed gives.",
            "Stylised tab: tick Show stylised low-poly parts for the procedural low-poly Hair (Crop, Long, Ponytail, Spiky, Bun, Beard), Outfit (Bodysuit, Tunic, Knight, Ranger, Robe) and Weapon (Sword, Axe, Staff, Shield). Characters that already use them always show them.",
            "Detail Sliders: every MakeHuman face and body target (nose, ears, chin, torso, legs...). Search filters them; Mirror L/R moves both sides together. Right-click a slider to reset it.",
            "Creatures: Wolf, Dragon, Spider, Slime, Golem and Serpent, with a Size slider and a Seed.",
            "Material IDs: 1 Skin, 2 Eyes, 3 Hair, 4 Cloth, 5 Metal, 6 Leather, then 7 Eyebrows, 8 Eyelashes, 9 Teeth, 10 Tongue, 11 MakeHuman Hair and 12 upwards for each MakeHuman clothing piece. The Character Pack Multi/Sub-Object material (with skin subsurface scattering) is assigned for you.",
            "Every change is one undo step; Convert to Editable Poly freezes the character for hand modelling.",
        ]),
        H("MakeHuman hair, clothes and skins (CC0)"),
        Shot(
            "wardrobe",
            &[
                m(975.0, 680.0, "MakeHuman ponytail, casual suit, shoes and skin"),
                m(1065.0, 700.0, "Short hair, another suit and a middle-aged African male skin"),
                m(1430.0, 500.0, "Scroll the Modify tab down to Character — MakeHuman Assets"),
            ],
        ),
        Steps(&[
            "Select a humanoid and open the Hair, Eyes, Clothes and Skin tabs of the MakeHuman window (or the Character — Hair, Eyes & Mouth, Clothes and Skin & Topology rollouts on the Modify tab).",
            "Hair: click a style tile (10 bundled, plus your imports). New realistic humans start with short02 (male) or ponytail01 (female), and high-res eyes.",
            "Hair Colour: Natural keeps the texture; a swatch (Black to Platinum, plus Blue, Pink and Green) or the colour button dyes the hair and eyebrows while keeping the strand detail.",
            "Pick Eyebrows (12), Eyelashes (4), Teeth (6), Tongue, a Skin (23), the Eye Mesh (Low or High) and an Eye Colour (9), or None.",
            "Tick any of the 20 clothing pieces in the Clothes list; several can be worn at once (up to 12). Body faces under a piece are hidden so the skin does not poke through.",
            "Body Topology swaps the base body for a low-poly MakeHuman proxy (proxy741, female1605 or male1591).",
            "Every piece follows the body sliders and the pose, and gets its own textured sub-material in the Character Pack; edits you make in the Material Editor are kept.",
            "Face Kit puts on the default eyebrows, eyelashes, teeth and tongue (new Humans start with it); Take Off All Clothes and Remove All Assets clear them again.",
            "Picking MakeHuman hair replaces the procedural hair and beard.",
            "Library tab: Import Folder... or Import .zip / .mhclo... adds MakeHuman 1.x assets (hair, clothes, eyebrows, eyelashes, teeth, tongue or proxies) to ~/.local/share/ilex/makehuman/. Import as: Auto-detect guesses the kind from the folder names; pick one if it guesses wrong. Imports sit next to the bundled items everywhere; Remove (click twice) deletes Ilex's copy only. Check each asset's licence.",
        ]),
        H("Easy Pose (the rig)"),
        Steps(&[
            "Every humanoid carries the MakeHuman default skeleton (163 bones), fitted to its own body shape, with MakeHuman's skin weights.",
            "Character — Easy Pose: click a preset (A-Pose, T-Pose, Relaxed, Walk, Run, Sit, Kneel, Wave, Fighting Stance, Victory, Spell Cast). Presets shape the hands too: fists for Fighting Stance and Victory, a loose grip for Run.",
            "Or pick a Joint (Whole Body, Spine, Chest, Neck, Head, Jaw, Clavicle, Upper Arm, Elbow, Wrist, Thigh, Knee, Foot) and drag Bend, Twist and Side. Left and right move together unless 'Pose this side only' is on.",
            "Hands: Open, Relaxed, Grip, Fist or Point curl every finger (both hands, or only the picked side with 'Pose this side only').",
            "IK Move: pick Hand or Foot and a side, then click Up, Down, Forward, Back, Out or In to move it 5 cm; the elbow or knee bends to follow (two-bone IK).",
            "Copy L to R, Copy R to L, Mirror Pose, Reset Joint and Reset Pose. Save Pose... writes a .ilexpose file; Load Pose... opens .ilexpose and older .mmaxpose files.",
            "The body and eyes follow the pose and the feet stay on the ground. Every pose change is one undo step.",
        ]),
        H("Clone a face from photos or video frames"),
        Steps(&[
            "Select a humanoid, then click Load Photos / Frame Folder... in the 📸 Clone Face from Photos / Videos rollout (or Tools > Face Cloner (Photos / Frames)..., or 📸 Face Cloner on the toolbar).",
            "Load Photos... takes one or more photos of the same person; Load Frame Folder... reads every picture in a folder (every n-th one if you set the stride). Videos are not read directly: export the clip to frames first. A slow head turn from one side to the other gives every view.",
            "MediaPipe finds 478 face landmarks with depth on every picture. Blurry frames, near-duplicates and (with Neutral expression only) open mouths are dropped, and the best frames per view are kept: profile, three-quarter and front, each side.",
            "Untick a picture to leave it out, or click Pins... to drag a landmark where it belongs (right-click a pinned dot to unpin it).",
            "Click ✨ Clone Face onto <name>. The MakeHuman head sliders are fitted across all views, the fit is re-checked on renders of the new head, then a fine warp adds what the sliders cannot reach. It fades out above the neck. One undo step.",
            "With Bake the photos into the skin on, the photos are also projected onto the head's UVs: the light is taken out of each one, the views are blended, and the rest of the body skin is tinted to the face's tone. The result is Material ID 1, \"Skin: Cloned Face\". Use Photo Skin switches it off and on; Remove Photo Skin drops it.",
            "Optional: in 4. MobileSAM Masks, click Download (about 41 MB) or Install from File... MobileSAM then cuts skin-coloured hair, hands and background out of every photo. Without it the mask is the face outline times a skin colour model, which already drops dark hair, brows and glasses frames.",
            "Warp Strength (right-click resets to 1) scales the fine warp; Reset Cloned Face takes the clone off. The Detail Sliders refine the result.",
            "Cloned Face Presets: type a name and click Save to keep the face (sliders, warp and photo skin) in ~/.local/share/ilex/faces/; pick one and click Load onto Character to put it on any humanoid (one undo step), or Delete.",
        ]),
        Tip("Best pictures: 20 to 30 photos (or frames) from profile to profile, a few a little above and below, in one session under soft, even light, with a neutral face, no glasses and hair held back, from a metre or more away. Raise Frames per view to 5 or 6 to use them."),
        Tip("The clone reshapes the existing hm08 head, so topology, UVs, the rig and every MakeHuman asset still fit; the head keeps the body's scale. Ears and the back of the head are guessed. Accuracy is limited by the landmark detector: on test renders it closes about a quarter to two fifths of the true 3D shape difference, so treat the result as a strong starting point. The photo skin covers what the photos see (face, sides and neck); the back of the head and the body keep the tinted base skin. Its brightness follows the photos' exposure, and lighting the shading model cannot explain (hard shadows, shine) stays in it."),
        Tip("Not done yet: the MakeHuman normal, AO, bump and specular maps and litspheres (only the colour and alpha textures are imported); clothes follow the body binding, not their own skin weights; no bundled MakeHuman community packs yet (import your own in the Library tab), expressions or extra rigs; no asset thumbnails yet (tiles show names); and height / proportion targets for ages other than young adult. Posing is forward kinematics plus two-bone IK nudges for the hands and feet (no IK goals that stay pinned while you pose the body, fingers only through the five hand shapes, no face bones, no animation), and the procedural hair, armour and weapons are placed from the posed joints but are not bent with the limbs."),
        ShowMe("Open the MakeHuman window", Show::Act(Action::CharacterStudio)),
        ShowMe("Show the Create tab", Show::Tab(CommandTab::Create)),
    ],
};

pub const NAMES: Page = Page {
    id: "names",
    title: "18. Ilex, Veach, Luxon and Demiurge",
    blocks: &[
        P("MiniMax is now Ilex 3D, named after the Common Holly (Ilex aquifolium) in its logo. Nothing you made is lost."),
        H("Your old files"),
        Steps(&[
            "Open reads Ilex scenes (.ilex) and scenes saved before the rename (.mmax) side by side. Saving an old scene writes a .ilex beside it and leaves the .mmax alone.",
            "Poses use .ilexpose; older .mmaxpose files are recognised too.",
            "The old minimax command still starts the app, and preferences, hotkeys, assets and crash reports in ~/.config/minimax and ~/.local/share/minimax keep working until an ilex folder exists.",
            "Old modifier names (Terrain, Ocean, Settlement, Medieval Architect, Battlefield / Ruin) in saved Show Buttons sets still add the right modifier.",
        ]),
        H("The family names"),
        Steps(&[
            "Veach: the path tracer in F10 (Veach Path Tracer), its Veach MIS & Adaptive Sampling settings, the Veach À-Trous Wavelet Denoiser, and the F9 Veach Rendered Frame Window.",
            "Luxon: light and optics. Luxon LightMix in F9, Luxon Photometric & Area Lights on a light's Modify panel, Luxon Volumetric Godrays & Mist in the 8 dialog, and Luxon Lens FX (Bokeh, Anamorphic & Glare) in F10.",
            "Demiurge: world building. Demiurge Worlds (Terrain, Ocean, Planet, Smoke Plume) and Demiurge Settlements (Settlement, Buildings & Props) on the Create tab, and the Demiurge Terrain, Ocean, Settlement, Medieval Architect and Battlefield & Ruin modifiers.",
        ]),
        ShowMe("Open Render Setup", Show::Act(Action::RenderSetup)),
    ],
};

pub const MECH_STATES: Page = Page {
    id: "mech-states",
    title: "19. Pose States & Mech Export",
    blocks: &[
        P("Save named poses of a jointed model and export each one as a .glb split into body, turret and gun, ready for sprite renders."),
        H("Flag the turret and gun"),
        Steps(&[
            "Select the turning turret and click Set as Turret (Hierarchy tab > Pose States & Mech Export, or Tools > Pose States & Mech Export). Select the main gun and click Set as Main Gun. Click again to unflag. The built-in spider mech comes flagged.",
            "The gun must be carried by the turret through a joint.",
        ]),
        H("Save states"),
        Steps(&[
            "Pose the model with the joints or IK Drag, then click Save State. Rename a state in its box.",
            "Load puts the model back in that pose; Update overwrites the state with the current pose; 🗑 deletes it. Every step can be undone.",
        ]),
        H("Team colour"),
        Steps(&[
            "Tick Team Coloured on a material in the Material Editor (M) to mark all its faces, or select polygons (4) and click Mark as Team Colour (ID 64) to mark single faces.",
            "On export all of them share one material named teamcolor.",
        ]),
        H("Export States"),
        Steps(&[
            "Click Export States… and pick a name, for example mech.glb. You get mech_<state>.glb for every state (or mech_current.glb when there are none) and mech.json.",
            "Each .glb has the nodes body, turret and gun; gun is a child of turret. The turret's origin sits on its turning axis and the gun's on its pitch axis, so a sprite renderer can turn or elevate them. Units are metres, +Y up, +Z forward.",
            "mech.json lists the states and files, the turret and gun pivots, axes and limits, and the turret angle and gun pitch of every state.",
        ]),
        ShowMe("Save a Pose State", Show::Act(Action::SavePoseState)),
    ],
};

pub const RTS_BASE: Page = Page {
    id: "rts-base",
    title: "20. RTS Base Prefabs",
    blocks: &[
        P("Buildings for a real-time strategy base: each one stands on a raised pad and a diorama ground tile, builds up in steps behind scaffolding, and wrecks through five damage states."),
        H("Place one"),
        Steps(&[
            "Open the Prefab Library (🏠 Prefabs) or the Create tab's Buildings & Props, pick RTS Base, then a building: Command Centre, Base Power Plant, Barracks, Vehicle Factory, Ore Refinery, Storage Silo, Radar / Comms Centre, Airfield, Helipad, Naval Yard, Tech Lab or Repair Bay, or a field work: Sandbag Wall, Blast Barriers, Concrete T-Walls, Pillbox, Command Bunker, Foxhole, Razor Wire, Tank Barriers, Machine-Gun Nest, Mortar Pit, Vehicle Revetment, Checkpoint, Base Wall and Gate, Guard Tower, Searchlight Tower, Gun Emplacement or Anti-Aircraft Pit. Field works stand on the ground with dug pits, without a pad or scaffold.",
            "The prefab gets the faction's material pack. Team-colour areas use Material ID 64, which a game recolours per player.",
        ]),
        H("The RTS Base rollout (Modify tab)"),
        Steps(&[
            "Faction: Olive Drab, Desert Tan or Urban Grey.",
            "Build Progress: 0 to 100 %, or click a Step from 0 (marked out) to 5 (complete). The part being built is cut at a rising level and capped, so walls look half built. Scaffolding, stakes and crates go when the building is complete, and the team trim goes on.",
            "Damage State: Intact, Damaged, Heavily Damaged, Destroyed or Rubble. The pad and tile never wreck. Team trim burns off from Destroyed on.",
            "Ground Tile: Grass, Dirt, Sand, Concrete, Snow or None. Pad and Bevelled Edge switch the slab and its bevel.",
        ]),
        H("Export for a game"),
        Steps(&[
            "Select one RTS building, then Tools, Export RTS States (.glb)..., and pick a file name.",
            "It writes a .glb for every Build Step (0–5) and every damage state, each twice: _tile with the ground tile and _pad with the pad only.",
            "Each wrecked state has empty fx_fire_0, fx_smoke_0, fx_sparks_0… nodes where the game spawns its own fire, smoke and sparks.",
            "A .json note lists the states and files, the footprint in metres and 1 m cells, the effect points, and the shared teamcolor material. Axes: metres, +Y up, +Z forward.",
            "Finished, intact states keep the moving parts (radar dish, factory door, hangar doors, dock crane top, repair arms, gun mounts, checkpoint boom, sliding gate, searchlight) as their own nodes at their pivots; the .json lists each one's motion, axis and stops.",
        ]),
        H("Moving parts"),
        Steps(&[
            "Select one RTS building with moving parts, then Tools, Rig RTS Moving Parts.",
            "The body becomes an Editable Poly and each part its own object on a hinge or a slider, with its stops.",
            "Turn or slide a part with its joint in the Hierarchy tab, then Save Pose State (for example door open). Undo goes back to the building.",
        ]),
        ShowMe("Open the Prefab Library", Show::Act(Action::BuildingsBrowser)),
    ],
};
