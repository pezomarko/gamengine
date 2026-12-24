# Licences of the content's files

Every file under `assets/content/` that is not written by this project, and every scenery
model under `assets/scenery/src/`, is listed here with where it came from and under what
terms (CONTENT.md 2 and 11: CC0 and ours only). The
official content as a whole is CC-BY-SA 4.0 (LICENSE.md at the root).

## Models (`models/`)

Props under `props/`, official avatars under `avatars/`, armour overlays and patches under
`armour/` (CONTENT.md 2). This section is written by `scripts/art/licenses.py` from the art
pipeline's tables (`scripts/art/sources.toml`, `people.toml`, `props.toml`; CONTENT.md 7.5)
and checked in CI: to change a row, change the table it comes from and run the script.

<!-- art:begin: scripts/art/licenses.py writes everything from here to art:end -->

### The sources

Every third-party file the art pipelines read (`scripts/art/sources.toml`; `scripts/art/fetch-sources.sh` fetches each and refuses any other bytes).

| Source | Licence | From | File | Bytes | SHA-256 |
|---|---|---|---|---|---|
| *KayKit Adventurers 1.0* (Kay Lousberg) (`kaykit-adventurers`) | CC0 1.0 | https://github.com/KayKit-Game-Assets/KayKit-Character-Pack-Adventures-1.0/archive/672074b73ba276876a19e8816ecdc5241817ab47.zip | `KayKit-Character-Pack-Adventures-1.0-672074b.zip` | 6,147,593 | `00777a7b9811a7c7f8dd3fda4e56604f6a93b33673d64557153f354d677b47af` |
| *Dirt Floor* (eye-candy.xyz (Poly Haven)) (`polyhaven-dirt-floor`) | CC0 1.0 | https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/dirt_floor/dirt_floor_diff_1k.jpg | `dirt_floor_diff_1k.jpg` | 903,417 | `6c2e7f1c5eab8239fec561f255c607d0e3a86046925ba3a8b9340805efc1ab62` |
| *Rusty Metal 02* (Rob Tuytel (Poly Haven)) (`polyhaven-rusty-metal-02`) | CC0 1.0 | https://dl.polyhaven.org/file/ph-assets/Textures/jpg/1k/rusty_metal_02/rusty_metal_02_diff_1k.jpg | `rusty_metal_02_diff_1k.jpg` | 564,932 | `adaf094391518b6afe787a123942110aa88ef521c844f970b124420f5ed5d3d9` |
| *Universal Base Characters (Standard)* (Quaternius) (`quaternius-base-characters`) | CC0 1.0 | https://quaternius.itch.io/universal-base-characters | `Universal Base Characters[Standard].zip` | 128,968,391 | `fdbf1804c90dfc1ea03e992bff7da2dfd1a79318e13270a660180f9308455f40` |
| *Modular Character Outfits - Fantasy (Standard)* (Quaternius) (`quaternius-fantasy-outfits`) | CC0 1.0 | https://quaternius.itch.io/modular-character-outfits-fantasy | `Modular Character Outfits - Fantasy[Standard].zip` | 294,347,394 | `c3468b18871cc8c8f05ab14df7712baf22cb9f389cbd870babf130e595187f70` |
| *Fantasy Props MegaKit (Standard)* (Quaternius) (`quaternius-fantasy-props`) | CC0 1.0 | https://quaternius.itch.io/fantasy-props-megakit | `Fantasy_Props_MegaKit_Standard.zip` | 150,213,360 | `8b6f7e806d222e585478f0e1bdc6b271bbc7bc6f84dd6af8ca703a7c64f0cb1e` |
| *LowPoly Animated Knight* (Quaternius) (`quaternius-knight`) | CC0 1.0 | https://quaternius.itch.io/lowpoly-animated-knight | `Knight Character Animated by Quaternius.zip` | 8,491,964 | `94ff0550d0a593aaf2f2d102ec90d4b63a1c0c1da77fcef892b72c8af81dc38d` |
| *Medieval Village MegaKit (Standard)* (Quaternius) (`quaternius-medieval-village`) | CC0 1.0 | https://quaternius.itch.io/medieval-village-megakit | `Medieval_Village_MegaKit_Standard.zip` | 161,003,471 | `e60dea67c10f30dccccfbff92a7933f5ea5cfe99be0e2a0fa5118cceabeec5c4` |
| *LowPoly Medieval Weapons* (Quaternius) (`quaternius-medieval-weapons`) | CC0 1.0 | https://quaternius.itch.io/lowpoly-medieval-weapons | `Medieval Weapons Pack by Quaternius.zip` | 3,734,480 | `546d6e168d71cc3ea0c5d388a7834658619ac2ace8be960050e5fb1dbd344a2a` |
| *RPG Characters* (Quaternius) (`quaternius-rpg-characters`) | CC0 1.0 | https://quaternius.com/packs/rpgcharacters.html | `Warrior.gltf` | 3,035,392 | `2bab905ce12d279e1d099c2a8de0b1ef31c9f5e8d1959b41d24470b4f4181add` |
| *Stylized Nature MegaKit (Standard)* (Quaternius) (`quaternius-stylized-nature`) | CC0 1.0 | https://quaternius.itch.io/stylized-nature-megakit | `Stylized_Nature_MegaKit_Standard.zip` | 104,088,529 | `298f6732b872e4cf7b30e6e7abf9641c7f6dc6b326df37ac089533ed7e3d58c9` |
| *Universal Animation Library (Standard) 3.0* (Quaternius) (`quaternius-ual`) | CC0 1.0 | https://quaternius.itch.io/universal-animation-library | `Universal Animation Library[Standard].zip` | 15,904,933 | `cc73fc4e495b82958207316596317a3f40b9fa38065bde1027937452da537724` |
| *Universal Animation Library 2 (Standard)* (Quaternius) (`quaternius-ual2`) | CC0 1.0 | https://quaternius.itch.io/universal-animation-library-2 | `Universal Animation Library 2[Standard].zip` | 18,735,003 | `4008ea208a604773a2b2177d965f0f5d3195498b5bf838c3f5785d68e95f2a68` |

### The files

One row a file under `models/` (`scripts/art/people.toml`, `scripts/art/props.toml`). The scripts named are in `scripts/art/`.

| File | From | Licence |
|---|---|---|
| `avatars/striker_mail.glb` | the soldier, dressed: `Superhero_Male_FullBody.gltf`, `Hair_Buzzed.gltf`, `T_Superhero_Male_Ligh.png`, `T_Eye_Brown.png`, `T_Hair_1_BaseColor.png`, `T_Hair_2_BaseColor.png` of *Universal Base Characters (Standard)* (Quaternius); `T_Peasant_BaseColor.png`, `Male_Peasant_Body.gltf`, `Male_Peasant_Arms.gltf`, `Male_Peasant_Legs.gltf`, `Male_Ranger_Feet_Boots.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); made by `blender-body.py` (one armature, the bones renamed to MODELS.md 2, the prop bones added, the skin under the clothes cut, fitted to 8,900 triangles), `gltf-atlas.py` (one 1024 texel atlas, the hair tinted 0.42, 0.3, 0.2, the clothes 0.95, 0.55, 0.45) and `glb-retarget.py` (scaled 1 wide, 1 tall, 1 deep); a striker | CC0 1.0 |
| `armour/cuirass_striker.glb` | `Male_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the soldier by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/hood_striker.glb` | `Male_Ranger_Head_Hood.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the soldier by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/trousers_striker.glb` | `Male_Ranger_Legs.gltf`, `Male_Ranger_Feet_Boots.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the soldier by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/robe_striker.glb` | `Male_Peasant_Body.gltf`, `Male_Peasant_Arms.gltf`, `T_Peasant_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the soldier by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/cape_striker.glb` | ours: a cloth plane `blender-body.py` hangs from the soldier's shoulders, its swatch drawn by `cape-swatch.py` | CC-BY-SA 4.0 |
| `armour/cuirass_striker_mail.png` | `Male_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the soldier by `blender-body.py` and baked onto the soldier's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/trousers_striker_mail.png` | `Male_Ranger_Legs.gltf`, `Male_Ranger_Feet_Boots.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the soldier by `blender-body.py` and baked onto the soldier's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/helm_striker.glb` | `Helmet2.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the soldier's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `armour/barbute_striker.glb` | `Helmet1.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the soldier's `head` by `blender-rigid-overlay.py`, 1.45 times its width | CC0 1.0 |
| `armour/great_helm_striker.glb` | `Helmet3.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the soldier's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `avatars/brute.glb` | the brute, dressed: `Superhero_Male_FullBody.gltf`, `Hair_Buzzed.gltf`, `Hair_Beard.gltf`, `T_Superhero_Male_Ligh.png`, `T_Eye_Brown.png`, `T_Hair_1_BaseColor.png`, `T_Hair_2_BaseColor.png` of *Universal Base Characters (Standard)* (Quaternius); `T_Peasant_BaseColor.png`, `Male_Peasant_Body.gltf`, `Male_Peasant_Legs.gltf`, `Male_Ranger_Feet_Boots.gltf`, `Male_Ranger_Acc_Pauldron.gltf`, `Male_Ranger.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); made by `blender-body.py` (one armature, the bones renamed to MODELS.md 2, the prop bones added, the skin under the clothes cut, fitted to 8,900 triangles), `gltf-atlas.py` (one 1024 texel atlas, the hair tinted 0.25, 0.17, 0.11, the clothes 0.8, 0.62, 0.5) and `glb-retarget.py` (scaled 1.25 wide, 1.07 tall, 1.22 deep); a colossus | CC0 1.0 |
| `armour/cuirass_brute.png` | `Male_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the brute by `blender-body.py` and baked onto the brute's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/hood_brute.glb` | `Male_Ranger_Head_Hood.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the brute by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/trousers_brute.png` | `Male_Ranger_Legs.gltf`, `Male_Ranger_Feet_Boots.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the brute by `blender-body.py` and baked onto the brute's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/robe_brute.glb` | `Male_Peasant_Body.gltf`, `Male_Peasant_Arms.gltf`, `T_Peasant_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the brute by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/helm_brute.glb` | `Helmet2.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the brute's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `armour/barbute_brute.glb` | `Helmet1.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the brute's `head` by `blender-rigid-overlay.py`, 1.45 times its width | CC0 1.0 |
| `armour/great_helm_brute.glb` | `Helmet3.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the brute's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `avatars/veteran.glb` | the veteran, dressed: `Superhero_Male_FullBody.gltf`, `Hair_SimpleParted.gltf`, `Hair_Beard.gltf`, `T_Superhero_Male_Ligh.png`, `T_Eye_Brown.png`, `T_Hair_1_BaseColor.png`, `T_Hair_2_BaseColor.png` of *Universal Base Characters (Standard)* (Quaternius); `T_Peasant_2_BaseColor.png`, `Male_Peasant_Body.gltf`, `Male_Ranger_Arms.gltf`, `Male_Peasant_Legs.gltf`, `Male_Ranger_Feet_Boots.gltf`, `Male_Ranger.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); made by `blender-body.py` (one armature, the bones renamed to MODELS.md 2, the prop bones added, the skin under the clothes cut, fitted to 8,900 triangles, with a cape of ours (`short_cape`, its swatch drawn by `cape-swatch.py`)), `gltf-atlas.py` (one 1024 texel atlas, the hair tinted 0.72, 0.72, 0.7, the clothes 0.8, 0.95, 1.4) and `glb-retarget.py` (scaled 1.12 wide, 1.07 tall, 1.12 deep); a colossus | CC0 1.0 |
| `armour/cuirass_veteran.png` | `Male_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the veteran by `blender-body.py` and baked onto the veteran's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/hood_veteran.glb` | `Male_Ranger_Head_Hood.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the veteran by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/trousers_veteran.png` | `Male_Ranger_Legs.gltf`, `Male_Ranger_Feet_Boots.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the veteran by `blender-body.py` and baked onto the veteran's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/robe_veteran.glb` | `Male_Peasant_Body.gltf`, `Male_Peasant_Arms.gltf`, `T_Peasant_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the veteran by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/helm_veteran.glb` | `Helmet2.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the veteran's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `armour/barbute_veteran.glb` | `Helmet1.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the veteran's `head` by `blender-rigid-overlay.py`, 1.45 times its width | CC0 1.0 |
| `armour/great_helm_veteran.glb` | `Helmet3.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the veteran's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `avatars/huntress.glb` | the huntress, dressed: `Superhero_Female_FullBody.gltf`, `Hair_Long.gltf`, `T_Superhero_Female_Light_BaseColor.png`, `T_Eye_Brown.png`, `T_Hair_1_BaseColor.png`, `T_Hair_2_BaseColor.png` of *Universal Base Characters (Standard)* (Quaternius); `T_Peasant_BaseColor.png`, `Female_Peasant_Body.gltf`, `Female_Ranger_Arms.gltf`, `Female_Peasant_Legs.gltf`, `Female_Ranger_Feet.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); `quiver.gltf`, `rogue_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); made by `blender-body.py` (one armature, the bones renamed to MODELS.md 2, the prop bones added, the skin under the clothes cut, fitted to 8,900 triangles), `gltf-atlas.py` (one 1024 texel atlas, the hair tinted 0.45, 0.2, 0.1, the clothes 0.6, 0.85, 0.55) and `glb-retarget.py` (scaled 1 wide, 1 tall, 1 deep); a striker | CC0 1.0 |
| `armour/cuirass_huntress.png` | `Female_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the huntress by `blender-body.py` and baked onto the huntress's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/hood_huntress.glb` | `Female_Ranger_Head_Hood.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the huntress by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/trousers_huntress.png` | `Female_Ranger_Legs.gltf`, `Female_Ranger_Feet.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the huntress by `blender-body.py` and baked onto the huntress's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/robe_huntress.glb` | `Female_Peasant_Body.gltf`, `Female_Peasant_Arms.gltf`, `T_Peasant_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the huntress by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/helm_huntress.glb` | `Helmet2.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the huntress's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `armour/barbute_huntress.glb` | `Helmet1.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the huntress's `head` by `blender-rigid-overlay.py`, 1.45 times its width | CC0 1.0 |
| `armour/great_helm_huntress.glb` | `Helmet3.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the huntress's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `avatars/sorceress.glb` | the sorceress, dressed: `Superhero_Female_FullBody.gltf`, `Hair_Long.gltf`, `T_Superhero_Female_Dark_BaseColor.png`, `T_Eye_Brown.png`, `T_Hair_1_BaseColor.png`, `T_Hair_2_BaseColor.png` of *Universal Base Characters (Standard)* (Quaternius); `T_Peasant_2_BaseColor.png`, `Female_Peasant_Body.gltf`, `Female_Peasant_Arms.gltf`, `Female_Peasant_Legs.gltf`, `Female_Peasant_Feet.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); made by `blender-body.py` (one armature, the bones renamed to MODELS.md 2, the prop bones added, the skin under the clothes cut, fitted to 8,900 triangles, with a cape of ours (`mantle`, its swatch drawn by `cape-swatch.py`)), `gltf-atlas.py` (one 1024 texel atlas, the hair tinted 0.1, 0.08, 0.08, the clothes 0.62, 0.5, 1) and `glb-retarget.py` (scaled 0.97 wide, 1.02 tall, 0.97 deep); a caster | CC0 1.0 |
| `armour/cuirass_sorceress.png` | `Female_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the sorceress by `blender-body.py` and baked onto the sorceress's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/hood_sorceress.glb` | `Female_Ranger_Head_Hood.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the sorceress by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/trousers_sorceress.png` | `Female_Ranger_Legs.gltf`, `Female_Ranger_Feet.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the sorceress by `blender-body.py` and baked onto the sorceress's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/robe_sorceress.glb` | `Female_Peasant_Body.gltf`, `Female_Peasant_Arms.gltf`, `T_Peasant_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the sorceress by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/helm_sorceress.glb` | `Helmet2.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the sorceress's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `armour/barbute_sorceress.glb` | `Helmet1.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the sorceress's `head` by `blender-rigid-overlay.py`, 1.45 times its width | CC0 1.0 |
| `armour/great_helm_sorceress.glb` | `Helmet3.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the sorceress's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `avatars/elder.glb` | the elder, dressed: `Superhero_Female_FullBody.gltf`, `Hair_Buns.gltf`, `T_Superhero_Female_Light_BaseColor.png`, `T_Eye_Brown.png`, `T_Hair_1_BaseColor.png`, `T_Hair_2_BaseColor.png` of *Universal Base Characters (Standard)* (Quaternius); `T_Peasant_2_BaseColor.png`, `Female_Peasant_Body.gltf`, `Female_Peasant_Arms.gltf`, `Female_Peasant_Legs.gltf`, `Female_Peasant_Feet.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); made by `blender-body.py` (one armature, the bones renamed to MODELS.md 2, the prop bones added, the skin under the clothes cut, fitted to 8,900 triangles, with a cape of ours (`shawl`, its swatch drawn by `cape-swatch.py`)), `gltf-atlas.py` (one 1024 texel atlas, the hair tinted 0.82, 0.82, 0.8, the clothes 0.85, 0.8, 0.75) and `glb-retarget.py` (scaled 0.96 wide, 0.925 tall, 0.96 deep); a caster | CC0 1.0 |
| `armour/cuirass_elder.png` | `Female_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the elder by `blender-body.py` and baked onto the elder's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/hood_elder.glb` | `Female_Ranger_Head_Hood.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the elder by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/trousers_elder.png` | `Female_Ranger_Legs.gltf`, `Female_Ranger_Feet.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the elder by `blender-body.py` and baked onto the elder's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/robe_elder.glb` | `Female_Peasant_Body.gltf`, `Female_Peasant_Arms.gltf`, `T_Peasant_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the elder by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/helm_elder.glb` | `Helmet2.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the elder's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `armour/barbute_elder.glb` | `Helmet1.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the elder's `head` by `blender-rigid-overlay.py`, 1.45 times its width | CC0 1.0 |
| `armour/great_helm_elder.glb` | `Helmet3.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the elder's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `avatars/whelp.glb` | the whelp, dressed: `Superhero_Male_FullBody.gltf`, `Hair_SimpleParted.gltf`, `T_Superhero_Male_Ligh.png`, `T_Eye_Brown.png`, `T_Hair_1_BaseColor.png`, `T_Hair_2_BaseColor.png` of *Universal Base Characters (Standard)* (Quaternius); `T_Peasant_BaseColor.png`, `Male_Peasant_Body.gltf`, `Male_Peasant_Arms.gltf`, `Male_Peasant_Legs.gltf`, `Male_Peasant_Feet.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); made by `blender-body.py` (one armature, the bones renamed to MODELS.md 2, the prop bones added, the skin under the clothes cut, fitted to 8,900 triangles, the head 1.15 of the base's), `gltf-atlas.py` (one 1024 texel atlas, the hair tinted 0.5, 0.34, 0.18, the clothes 1, 0.95, 0.8) and `glb-retarget.py` (scaled 0.8 wide, 0.84 tall, 0.8 deep); a infiltrator | CC0 1.0 |
| `armour/cuirass_whelp.png` | `Male_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the whelp by `blender-body.py` and baked onto the whelp's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/hood_whelp.glb` | `Male_Ranger_Head_Hood.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the whelp by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/trousers_whelp.png` | `Male_Ranger_Legs.gltf`, `Male_Ranger_Feet_Boots.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the whelp by `blender-body.py` and baked onto the whelp's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/robe_whelp.glb` | `Male_Peasant_Body.gltf`, `Male_Peasant_Arms.gltf`, `T_Peasant_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the whelp by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/helm_whelp.glb` | `Helmet2.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the whelp's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `armour/barbute_whelp.glb` | `Helmet1.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the whelp's `head` by `blender-rigid-overlay.py`, 1.45 times its width | CC0 1.0 |
| `armour/great_helm_whelp.glb` | `Helmet3.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the whelp's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `avatars/thief.glb` | the thief, dressed: `Superhero_Female_FullBody.gltf`, `Hair_BuzzedFemale.gltf`, `T_Superhero_Female_Dark_BaseColor.png`, `T_Eye_Brown.png`, `T_Hair_1_BaseColor.png`, `T_Hair_2_BaseColor.png` of *Universal Base Characters (Standard)* (Quaternius); `T_Peasant_2_BaseColor.png`, `Female_Peasant_Body.gltf`, `Female_Ranger_Arms.gltf`, `Female_Peasant_Legs.gltf`, `Female_Ranger_Feet.gltf`, `Female_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); made by `blender-body.py` (one armature, the bones renamed to MODELS.md 2, the prop bones added, the skin under the clothes cut, fitted to 8,900 triangles), `gltf-atlas.py` (one 1024 texel atlas, the hair tinted 0.1, 0.08, 0.08, the clothes 0.45, 0.45, 0.55) and `glb-retarget.py` (scaled 0.92 wide, 0.93 tall, 0.92 deep); a infiltrator | CC0 1.0 |
| `armour/cuirass_thief.png` | `Female_Ranger_Body.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the thief by `blender-body.py` and baked onto the thief's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/hood_thief.glb` | `Female_Ranger_Head_Hood.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the thief by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/trousers_thief.png` | `Female_Ranger_Legs.gltf`, `Female_Ranger_Feet.gltf`, `T_Ranger_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the thief by `blender-body.py` and baked onto the thief's atlas by `blender-bake-patch.py` and `patch-join.py` | CC0 1.0 |
| `armour/robe_thief.glb` | `Female_Peasant_Body.gltf`, `Female_Peasant_Arms.gltf`, `T_Peasant_BaseColor.png` of *Modular Character Outfits - Fantasy (Standard)* (Quaternius); cut for the thief by `blender-body.py`, its texture packed by `gltf-atlas.py` | CC0 1.0 |
| `armour/helm_thief.glb` | `Helmet2.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the thief's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `armour/barbute_thief.glb` | `Helmet1.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the thief's `head` by `blender-rigid-overlay.py`, 1.45 times its width | CC0 1.0 |
| `armour/great_helm_thief.glb` | `Helmet3.obj` of *LowPoly Animated Knight* (Quaternius); bound whole to the thief's `head` by `blender-rigid-overlay.py`, 1.4 times its width | CC0 1.0 |
| `props/sword.glb` | `Warrior.gltf` of *RPG Characters* (Quaternius); `blender-quaternius-warrior.py` (the mesh split off the character's file) (the `Warrior_Sword` mesh with `Warrior_Sword_Texture`; until 2026-10-13 the KayKit Adventurers `sword_1handed.gltf`) | CC0 1.0 |
| `props/dagger.glb` | `dagger.gltf`, `dagger.bin`, `rogue_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) | CC0 1.0 |
| `props/staff.glb` | `staff.gltf`, `staff.bin`, `mage_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) | CC0 1.0 |
| `props/crossbow.glb` | `crossbow_1handed.gltf`, `crossbow_1handed.bin`, `rogue_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) | CC0 1.0 |
| `props/axe.glb` | `axe_1handed.gltf`, `axe_1handed.bin`, `barbarian_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) | CC0 1.0 |
| `props/wand.glb` | `wand.gltf`, `wand.bin`, `mage_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) | CC0 1.0 |
| `props/focus.glb` | `spellbook_closed.gltf`, `spellbook_closed.bin`, `mage_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) (the caster's focus, worn in the left hand) | CC0 1.0 |
| `props/spear.glb` | `Spear.obj` of *LowPoly Medieval Weapons* (Quaternius); `blender-obj-prop.py` (flat colours, so `gm-tools content build` gives it swatches) (the grip two fifths up the shaft, the length along +Z, decimated to three quarters) | CC0 1.0 |
| `props/bow.glb` | `Bow_Wooden.obj` of *LowPoly Medieval Weapons* (Quaternius); `blender-obj-prop.py` (flat colours, so `gm-tools content build` gives it swatches) (the grip at the handle, the length along +Z) | CC0 1.0 |
| `props/mace.glb` | `Hammer_Small.obj` of *LowPoly Medieval Weapons* (Quaternius); `blender-obj-prop.py` (flat colours, so `gm-tools content build` gives it swatches) (the grip low on the haft, the length along +Z, 958 triangles) | CC0 1.0 |
| `props/warhammer.glb` | `Hammer_Double.obj` of *LowPoly Medieval Weapons* (Quaternius); `blender-obj-prop.py` (flat colours, so `gm-tools content build` gives it swatches) (958 triangles) | CC0 1.0 |
| `props/claymore.glb` | `Sword_Big.obj` of *LowPoly Medieval Weapons* (Quaternius); `blender-obj-prop.py` (flat colours, so `gm-tools content build` gives it swatches) (the pack's `Claymore` is a thin red blade that reads as a line; 830 triangles) | CC0 1.0 |
| `props/scythe.glb` | `Scythe.obj` of *LowPoly Medieval Weapons* (Quaternius); `blender-obj-prop.py` (flat colours, so `gm-tools content build` gives it swatches) (the grip at the middle of the snath, 941 triangles) | CC0 1.0 |
| `props/katana.glb` | `Katana.obj` of *LowPoly Animated Knight* (Quaternius); `blender-obj-prop.py` (flat colours, so `gm-tools content build` gives it swatches) (512 triangles) | CC0 1.0 |
| `props/greataxe.glb` | `axe_2handed.gltf`, `axe_2handed.bin`, `barbarian_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) | CC0 1.0 |
| `props/buckler.glb` | `shield_round.gltf`, `shield_round.bin`, `knight_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) | CC0 1.0 |
| `props/tower_shield.glb` | `shield_square.gltf`, `shield_square.bin`, `knight_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) | CC0 1.0 |
| `props/hammer.glb` | ours: `scripts/art/made-prop.py hammer` (until 2026-12-23 `gm-tools content synth hammer`) | CC-BY-SA 4.0 |
| `props/greatsword.glb` | `sword_2handed.gltf`, `sword_2handed.bin`, `knight_texture.png` of *KayKit Adventurers 1.0* (Kay Lousberg); `gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise) (until 2026-12-23 ours, `gm-tools content synth greatsword`; the medieval pack's `Sword_Big` is the claymore) | CC0 1.0 |
| `props/shield.glb` | `Shield_Heater.obj` of *LowPoly Medieval Weapons* (Quaternius); `blender-obj-prop.py` (flat colours, so `gm-tools content build` gives it swatches) (the grip at the back strap, the face along +Y, 984 triangles; until 2026-10-13 ours, `gm-tools content synth shield`) | CC0 1.0 |
| `props/musket.glb` | ours: `scripts/art/made-prop.py musket` (until 2026-12-23 `gm-tools content synth musket`) | CC-BY-SA 4.0 |
| `props/pistol.glb` | ours: `scripts/art/made-prop.py pistol` (until 2026-12-23 `gm-tools content synth pistol`) | CC-BY-SA 4.0 |
| `props/maul.glb` | ours: `scripts/art/made-prop.py maul` (the Warden's) | CC-BY-SA 4.0 |
| `props/practice_sword.glb` | ours: `scripts/art/made-prop.py practice_sword` (the sparring master's) | CC-BY-SA 4.0 |
| `props/thorn_staff.glb` | ours: `scripts/art/made-prop.py thorn_staff` (the venomers') | CC-BY-SA 4.0 |

<!-- art:end -->

## Clips (`anims/`)

The shared animation set's clips (MODELS.md 9.1), retargeted to the standard rig by
`scripts/art/clips.py` (`scripts/art/blender-clips.py` reads them in Blender); which clip
of which library each file is made of is its row's `source` in `anims.toml`. The archives
are rows of `scripts/art/sources.toml` (`quaternius-ual`, `quaternius-ual2`), by SHA-256.

| File | From | Licence |
|---|---|---|
| `anims/idle.gmk`, `anims/walk.gmk`, `anims/jog.gmk`, `anims/sprint.gmk`, `anims/air.gmk`, `anims/punch.gmk`, `anims/cast.gmk`, `anims/hit.gmk`, `anims/death.gmk`, `anims/cut.gmk`, `anims/thrust.gmk`, `anims/stab.gmk`, `anims/jab.gmk`, `anims/shoot.gmk`, `anims/aim.gmk`, `anims/bolt.gmk`, `anims/zap.gmk`; and, keyed on its idle by `scripts/art/clips.py` (the keys are ours, in `anims.toml`), `anims/kick.gmk`, `anims/draw.gmk`, `anims/idle_blade.gmk`, `anims/idle_heavy.gmk`, `anims/idle_spear.gmk` | Quaternius *Universal Animation Library* [Standard] v3.0 (`UAL1_Standard.glb`: `Idle_Loop`, `Walk_Loop`, `Jog_Fwd_Loop`, `Sprint_Loop`, `Jump_Loop`, `Punch_Cross`, `Punch_Jab`, `Spell_Simple_Enter` + `Spell_Simple_Shoot` + `Spell_Simple_Exit`, `Hit_Chest`, `Death01`, `Sword_Attack`, `Pistol_Aim_Neutral` + `Pistol_Shoot`, `Pistol_Idle_Loop`; the strides from `UAL1_Standard_RM.glb`), https://quaternius.itch.io/universal-animation-library | CC0 1.0 |
| `anims/slash.gmk`, `anims/block.gmk`, `anims/block_two.gmk`, `anims/block_spear.gmk`, `anims/smash.gmk`, `anims/smash_two.gmk`, `anims/shield_up.gmk`, `anims/bash.gmk`, `anims/throw.gmk`, `anims/drink.gmk` | Quaternius *Universal Animation Library 2* [Standard] (`UAL2_Standard.glb`: `Sword_Regular_A` + `Sword_Regular_A_Rec`, `Sword_Block`, `Sword_Heavy_Combo`, `Idle_Shield_Loop`, `Shield_OneShot`, `OverhandThrow`, `Consume`), https://quaternius.itch.io/universal-animation-library-2 | CC0 1.0 |

## Fonts (`ui/`)

| File | From | Licence |
|---|---|---|
| `ui/fira_sans_medium.ttf` | Fira Sans Medium, The Mozilla Foundation and Telefonica S.A., via github.com/google/fonts (`ofl/firasans/FiraSans-Medium.ttf`) | SIL OFL 1.1 (`ui/OFL-fira_sans.txt`) |
| `ui/medievalsharp.ttf` | MedievalSharp, Wojciech Kalinowski, via github.com/google/fonts (`ofl/medievalsharp`) | SIL OFL 1.1 (`ui/OFL-medievalsharp.txt`) |
| `ui/gm_title.ttf` | "Gamengine Title": `ui/medievalsharp.ttf` (sha256 `74cb2e67…df5a5`, the file of github.com/google/fonts `ofl/medievalsharp/MedievalSharp.ttf`) with its small `w` redrawn as two of its own small `v` by `scripts/dev/title-face.py` (the uncial `w` read as `u`: "Town" as "Toun"); under another name because "MedievalSharp" is a reserved font name; the game's title face since 2026-12-23 | SIL OFL 1.1 (`ui/OFL-medievalsharp.txt`) |

## Scenery (`assets/scenery/src/`)

The models that stand in the maps (CONTENT.md 14): each a `.glb` baked by
`scripts/art/scenery.py` (Blender: the kit files named here joined, decimated to the
budget, their base colour and a baked ambient occlusion in one new atlas; boxes, posts,
boards, chains and cloths the script makes are textured from the kits' own sheets, named
with `T_` or by picture). The three kits are sources of `scripts/art/sources.toml`, and
"The sources" above (written by `scripts/art/licenses.py`) gives each its page, file, size
and SHA-256; only what is baked from them is in the repository. Each file's kit files are
its `source` in `assets/scenery/scenery.toml`, which the rows below repeat by kit, and
`gm-tools art check` fails a model that is not named here or whose kit is not a source.

| File | From | Licence |
|---|---|---|
| `barrel.glb`, `crate_big.glb`, `weapon_stand.glb`, `tool_rack.glb`, `dummy.glb`, `hay_target.glb`, `bench.glb`, `banner_yard.glb`, `bucket.glb`, `anvil.glb`, `anvil_log.glb`, `workbench.glb`, `stall.glb`, `stall_cart.glb`, `sack.glb`, `apple_crate.glb`, `table.glb`, `portcullis.glb`, `portcullis_chained.glb`, `torch.glb`, `lantern.glb`, `banner_red.glb`, `banner_blue.glb`, `sign_hanging.glb`, `bedroll.glb`, `altar_cloth.glb`, `shrine_bowl.glb`, `table_tipped.glb` | *Fantasy Props MegaKit (Standard)* (`quaternius-fantasy-props`): barrel from `Barrel`; crate_big from `Crate_Wooden`; weapon_stand from `Axe_Bronze`, `Sword_Bronze`, `WeaponStand`; tool_rack from `Axe_Bronze`, `Peg_Rack`, `Pickaxe_Bronze`; dummy from `Dummy`; hay_target from `Shield_Wooden`, `T_Trim_Props_BaseColor`; bench from `Bench`; banner_yard from `Banner_1`; bucket from `Bucket_Wooden_1`; anvil from `Anvil`; anvil_log from `Anvil_Log`; workbench from `Workbench`; stall from `Stall_Empty`; stall_cart from `Stall_Cart_Empty`; sack from `Bag`; apple_crate from `FarmCrate_Apple`; table from `Table_Large`; portcullis from `T_Trim_Metal_BaseColor`; portcullis_chained from `T_Trim_Metal_BaseColor`; torch from `Torch_Metal`; lantern from `Lantern_Wall`; banner_red from `Banner_1`; banner_blue from `Banner_2`; sign_hanging from `Banner_1`, `T_Trim_Furniture_BaseColor`, `T_Trim_Metal_BaseColor`; bedroll from `Bed_Twin1`; altar_cloth from `Candle_1`, `Chalice`, `T_Trim_Cloth_BaseColor`; shrine_bowl from `Pot_1`; table_tipped from `Table_Large` | CC0 1.0 |
| `crate.glb`, `fence.glb`, `signpost.glb`, `cart.glb`, `chimney.glb`, `door.glb`, `fence_iron.glb`, `rubble.glb` | *Medieval Village MegaKit (Standard)* (`quaternius-medieval-village`): crate from `Prop_Crate`; fence from `Prop_WoodenFence_Single`; signpost from `T_WoodTrim_BaseColor`; cart from `Prop_Wagon`; chimney from `Prop_Chimney`; door from `Door_4_Round`; fence_iron from `Prop_MetalFence_Simple`; rubble from `Prop_Brick1`, `Prop_Brick2`, `Prop_Brick3`, `Prop_Brick4` | CC0 1.0 |
| `pine_a.glb`, `pine_b.glb`, `tree_bare.glb`, `bush.glb`, `rock_a.glb` | *Stylized Nature MegaKit (Standard)* (`quaternius-stylized-nature`): pine_a from `Pine_5`; pine_b from `Pine_1`; tree_bare from `DeadTree_1`; bush from `Bush_Common`; rock_a from `Rock_Medium_1` | CC0 1.0 |
| `well_roof.glb`, `lantern_post.glb`, `brazier.glb` | parts of *Fantasy Props MegaKit (Standard)* (`quaternius-fantasy-props`) and *Medieval Village MegaKit (Standard)* (`quaternius-medieval-village`): well_roof from `Bucket_Wooden_1`, `T_Trim_Furniture_BaseColor`, `Roof_RoundTile_2x1`, `T_WoodTrim_BaseColor`; lantern_post from `Lantern_Wall`, `T_RockTrim_BaseColor`, `T_WoodTrim_BaseColor`; brazier from `Cauldron`, `T_Trim_Metal_BaseColor`, `T_RockTrim_BaseColor` | CC0 1.0 |
| `campfire_logs.glb` | parts of *Fantasy Props MegaKit (Standard)* (`quaternius-fantasy-props`) and *Stylized Nature MegaKit (Standard)* (`quaternius-stylized-nature`): campfire_logs from `T_Trim_Metal_BaseColor`, `Bark_NormalTree`, `Pebble_Round_1`, `Pebble_Round_3`, `Pebble_Square_1` | CC0 1.0 |

## The world's tiles (`assets/textures/src/`)

The pictures the maps' faces wear (CONTENT.md 15): each a 512×512 PNG made by
`scripts/art/textures.py` from a sheet or a photograph named here, cut, graded, flattened so
that it repeats without blotches, or painted over; five are drawn by the script itself.
The archives are sources of `scripts/art/sources.toml`, and "The sources" above gives each
its address, file, size and SHA-256; only what is made from them is in the repository.
Each tile's source is its row in `assets/textures/textures.toml` (`source`, `from`), which
the rows below repeat by source, and `gm-tools art check` fails a tile whose source has no
credit here. `assets/textures/base.wad` (the stand-ins the map compilers and the editor
read) and `assets/built/content/world/*.gmt` (what the client draws) are made from these
pictures and carry the same licences.

| Files | From | Licence |
|---|---|---|
| `cobble.png`, `cobble_worn.png`, `paving.png`, `market_tile.png`, `plaster_warm.png`, `plaster_pale.png`, `timber_wall.png`, `stone_wall.png`, `stone_trim.png`, `brick_red.png`, `roof_tile.png`, `roof_slate.png`, `wood_plank.png`, `wood_dark.png`, `soot_stone.png`, `dng_wall.png`, `dng_wall_damp.png`, `dng_block.png`, `dng_ashlar.png`, `dng_floor.png`, `dng_trim.png`, `dng_pillar.png`, `rune_stone.png`, `altar_stone.png` | *Medieval Village MegaKit (Standard)*, by Quaternius (`quaternius-medieval-village`): the base-colour sheets `T_Brick`, `T_UnevenBrick`, `T_RedBrick`, `T_Plaster`, `T_RoundTiles`, `T_WoodTrim`, `T_RockTrim` | CC0 1.0 |
| `yard_sand.png`, `dirt.png`, `sand.png` | *Dirt Floor*, by eye-candy.xyz (Poly Haven) (`polyhaven-dirt-floor`): the 1k diffuse photograph, painted over | CC0 1.0 |
| `metal_iron.png` | *Rusty Metal 02*, by Rob Tuytel (Poly Haven) (`polyhaven-rusty-metal-02`): the 1k diffuse photograph, painted over | CC0 1.0 |
| `coals.png`, `cloth_red.png`, `cloth_blue.png`, `cloth_cream.png`, `light_panel.png` | Drawn by scripts/art/textures.py, by the game's authors | CC0 1.0 |

## The skin (`ui/*.png`) and icons (`icons/*.png`)

Drawn for this project (`scripts/dev/skin-gen.py` writes the skin, each piece once per
density: `name.png`, `name@2x.png`, `name@3x.png`, `name@4x.png`), CC-BY-SA 4.0 unless a
row above says otherwise. The materials' icons (`icons/mat_*.png`, 2026-10-19: an ingot
a core, a stave a frame, a crystal a catalyst, a cut stone a gem, in the material's
colour) were drawn by a script of this project the same way (ITEMS.md 6.6).
