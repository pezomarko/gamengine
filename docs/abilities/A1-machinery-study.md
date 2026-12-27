# A1: how an ability is heard, seen and felt today, and how to build the standard

Team Abilities, coder seat. A read-only study of `main` at `01c8fb99`
(`01c8fb997ff05cd9b02b4155aece26fbc3c8fb6a`), written 2026-12-24.

**How this was made.** Every file named here was read in the checkout; nothing in the
repository was changed, built or run, and no cargo command was used. Two small read-only
scripts in my scratchpad tabulated `assets/content/abilities.toml` (Python's `tomllib`) and
listed the animation names in the two CC0 libraries' `.glb` files (their JSON chunk only).
**Nothing here is measured.** A number is one of three things, and says which: quoted from a
document (with its line), counted or computed from the source at `01c8fb99` (the method is
given), or an estimate (marked so). Paths are relative to `the checkout`.

Contents: 0 the plan in short; 1 the brief's facts, checked; 2 sound; 3 what the client
knows; 4 effects; 5 animation; 6 feel; 7 statuses; 8 tests and gates; 9 the strike moment
today; 10 the build plan; 11 decisions for Josip; 12 questions for the architect; 13 what
surprised me.

---

## 0. The plan in short

1. One contract first: the standard as rules (a new `docs/FEEL.md`, or LOOK.md 13.14), with
   amendments to SOUND.md 1-9, LOOK.md 13 and 6.4, MODELS.md 9.1, CONTENT.md 3 and 5,
   VOCABULARY.md 5.1, CLIENT.md 8.
2. Tools before content: a burst of consecutive 1080p frames and a cue trace beside the WAV
   (the reel), and an offline bench of effects with a frame-cost line in `budgets.toml`.
3. Fix the strike moment where it breaks today, under a test on scripted sample streams:
   one rule for when a sample's stance takes effect (drawing, effects and sound alike), the
   own swing heard at its strike and not at its wind-up's start, the own bolt heard once,
   the charge's blow drawn as a blow.
4. Show every confirmation (spark, flash, number, hit sound) when the drawn blow lands, not
   when the zone's message arrives.
5. Make sound content: the patches move to `gm-model` unchanged (same hashes), sound sets
   become rows, the `sound` key is read, then new patches by kind and new cues (hit by kind,
   block, heal, status, miss, knockdown, reload, gunshot, own dash, buff).
6. Make the look content: effect recipes keyed by `fx`, everybody's bolts in their element,
   telegraphs in the true shape from the row's numbers.
7. Feel in presentation only: hit-stop as a hold of the pose, a flinch, a camera impulse
   with a setting; marks for every lasting status.
8. Clips: judge the library clips nobody has looked at, then the first kit's rows; then the
   first kit to the standard as a reel and a WAV for Josip; then the other kits.
9. No byte on the wire is needed for the first kit: everything it needs is on the wire or
   can be inferred. Four small wire additions are priced in 3.3 for Josip to take or leave.

---

## 1. The brief's facts, checked

| Brief says | Verdict | Evidence |
|---|---|---|
| 97 ability rows, one retired, six verbs | **True.** 97 `[[ability]]`, `backstab` retired; step keys are exactly `melee_arc`, `projectile`, `area_effect`, `apply_status`, `move_self`, `guard`. First verbs: 34 melee, 28 projectile, 22 area, 6 status, 4 move, 3 guard | `assets/content/abilities.toml` (retired at line 1208), counted by script |
| Twenty patches, 22,050 Hz, pinned by hash, 32 voices, one volume | **True** (one volume and a mute) | `crates/gm-client/src/sound/synth.rs:9`, `:146`, `:206-414`, pins `:703-724`; `mixer.rs:15`; `settings.rs:31-33` |
| "Nothing on the wire" for sound is a principle | **True**, and SOUND.md is out of date about what is on the wire: since v32 every client gets every `Hit` and `Healed`, and since 2026-12-23 the two bodies of a parry or a broken guard get a `Moment`; sound reads none of these | SOUND.md 1.3 (lines 24-29), 6 (250-265), 9 (311-327); PROTOCOL.md 39 (979-989), 44 (1144, 1266-1289); `crates/gm-net/src/control.rs:342-356`, `:857-881` |
| Every swing, cast and hit sounds the same | **True**, with a ±8% pitch by whose it is for steps, hits, staggers, swings and landings | `crates/gm-client/src/sound/mod.rs:200-205`, `cues.rs:457-463` |
| Silent: block, heal, status landing, reload, a gunshot of its own, knockdown, own dash, every instant buff | **True**, three nuances: a gunshot plays the spell's `cast` patch (own) or a one-tick `cast` and a `launch` (others'); another body's instant buff is a one-tick `CAST` stance and sounds as a cast when that tick is sampled; the own body's instant buff makes no `Action` at all | `cues.rs:250-262`, `:364-372`; `crates/gm-core/src/sim/mover.rs:1443-1463`; `crates/gm-core/src/build.rs:1447-1454` |
| Patches take 1.17 MiB of 2 MiB | **True**: 1,228,060 bytes (my sum of the lengths in `synth.rs` gives the same: 17 one-shots 275,500, three loops 952,560) against `max_patch_bytes = 2097152` | SOUND.md 2 (88-91); `budgets.toml:135` |
| Effects: unlit triangles each frame, one effect per verb | **Half true.** Three verbs have an effect (melee: wedge and slash; projectile: bolt; area: disc and burst); `apply_status`, `move_self` and `guard` have none | `crates/gm-client/src/fx.rs:770-958` |
| Only one's own bolt has its element's colour | **True**: another's bolt is the fixed `BOLT` colour, because its `def` is an index into its owner's kit, which no other client has | `crates/gm-client/src/app/online.rs:2076-2089`; LOOK.md 13.7 #1 (1196) |
| An area is a disc whatever its shape; a cone is a full disc | **True**, and the disc's radius for a cone is the cone's *length*, centred on the caster's feet: the four cones (`flame_burst`, `gust`, `chill_wave`, `static`, 200-220 long, 30-35° half-angle) are drawn five to six times their angle, behind the caster too | `fx.rs:922-958`; `crates/gm-core/src/sim/zone.rs:286-293`; rows by script |
| A cast shows nothing before its bolt or area | **True of the effects**; the body does play its cast clip | `fx.rs:826-841`; `assets/content/anims.toml` cast rows |
| Statuses tint the body for stagger, root, taunt, haste only | **True**, and only one tint at a time (stagger/root first, then taunt, then haste) | `crates/gm-client/src/avatars.rs:587-596` |
| Every body's status mask is on the wire | **True**: 24 bits, on every body record whose mask changed | `crates/gm-net/src/snapshot.rs:112-119`, `:552-554`; `crates/gm-server/src/session.rs:657` |
| 24-bone rig, 35 clips from a CC0 library, 15 ability rows | **True**, except that there are **two** libraries (Universal Animation Library 1 and 2, both CC0) and some clips are keyed on the idle | `anims.toml` (35 `[[clip]]`, 57 `[[play]]`, ability rows at 409-511); `scripts/art/sources.toml:148-168`; `scripts/art/clips.py:43-44` |
| Dash, charge, leap, knockdown, reload, sitting, strafing procedural or nothing | **True** (leap and blink are a one-tick `CAST`, then the air or the idle) | MODELS.md 9.1 (629-651); `crates/gm-model/src/anim.rs:190-280`; `zone.rs:2618-2661` |
| Spark, flash, numbers, red edge, knockback, stagger exist | **True**; the flash is only for bodies whose health the client knows (own, party, creatures, the target) | `fx.rs:687-730`, `:786-809`; `avatars.rs:597-600`; `crates/gm-client/src/app/hud_view/world.rs:9-25` |
| Every melee arc has an authored `hit_stop_ms` nothing reads | **True**: 35 arcs, 28 at 30 ms and 7 at 40 ms; parsed and carried to every client in the content pack; read by nobody | `crates/gm-content/src/lib.rs:433-434`, `:904`; `crates/gm-core/src/vocab.rs:419-420`; grep |
| The camera moves only for a firearm's recoil | **True**, and only in First Person | `online.rs:1708-1719`, `:2617-2633` |
| The ability row's `sound` key exists and nothing reads it | **True of the client**: it is parsed, its shape checked, written into the bundle's manifest and printed by `content report`; **no row of the 97 has one** | `gm-content/src/lib.rs:260-262`; `looks.rs:258-279`; `crates/gm-tools/src/content.rs:1163-1168`, `:2344-2353`; `crates/gm-model/src/manifest.rs:145-150` |
| The ability in use is already on every snapshot | **Only with a script's stance.** `acting` rides with windup, swing, recovery and cast (`anim::acts`); not with dash (a charge or a dash names nothing), guard or parry; and a bolt or an area names an index into its owner's kit, not the pack | `mover.rs:71-74`; `snapshot.rs:26-41`, `:540-545`; PROTOCOL.md 5 (213, 221-226), 21 (772-778) |
| Each of the twenty statuses can be seen on a body | **Not possible for three**: Cleanse and Dispel are instant and never stored; Shock lasts one tick. Seventeen can be marks, three are events | `vocab.rs:220-223`; `crates/gm-core/src/status.rs:146-160`; MATRIX.md 8 (243) |

---

## 2. Sound (question 1)

### 2.1 A patch: written, rendered, stored, pinned, budgeted

- **Written** as a Rust constant: a `Patch` is a name, a level, a looped flag and a slice of
  `Part`s (`synth.rs:110-118`); a `Part` is a source (sine, triangle, band-limited saw,
  seeded noise), a frequency with an optional exponential sweep and vibrato, an
  attack-hold-decay envelope in milliseconds, a gain and an optional two-pole
  state-variable filter whose cutoff may sweep (`synth.rs:17-108`). The twenty are one
  static array in `Cue`'s order (`synth.rs:120-185`, `:206-414`); a cue is an enum index.
- **Rendered once at start**, every patch to mono `f32` at 22,050 Hz (`synth.rs:461-487`,
  `render_all` `:604-606`, called by `Sound::new` `mod.rs:109-111`). A patch lasts as long
  as its longest part; a loop is rendered 4 s, its last tenth folded over its first and
  shaped by two slow waves (`synth.rs:472-484`, `:578-591`); every patch is normalised to
  0.8 × its level (`synth.rs:593-601`).
- **The same bytes in both builds**: `sin`, `exp`, `ln`, `pow` are `gm_model::det`'s own
  series, not libm (`synth.rs:15`; `crates/gm-model/src/det.rs:12-85`).
- **Stored**: natively as `Arc<Vec<Vec<f32>>>` shared with the mixer (`mixer.rs:124-158`);
  in the browser copied into one `AudioBuffer` each at 22,050 Hz and then let go
  (`web.rs:190-200`, `:162-165`).
- **Pinned**: FNV-1a of each patch's sample bits (`synth.rs:610-619`), all twenty pinned in
  a test (`synth.rs:694-738`); the hash of all twenty (`synth.rs:622-632`) is on the report
  line (`mod.rs:385`, `:404`) and the browser gate compares it with the native run's
  (`scripts/check-sound.sh:201-205`).
- **Budgeted**: a test asserts ≤ 2 MiB rendered (`synth.rs:740-751`, a literal, not
  `budgets.toml`); `budgets.toml:135` records the line.

**Memory, computed from the parts' lengths** (samples × 4 bytes; the total matches SOUND.md 2):

| Patch | ms | bytes | | Patch | ms | bytes |
|---|---|---|---|---|---|---|
| step_a, step_b | 60 | 5,292 each | | launch | 100 | 8,820 |
| land | 120 | 10,584 | | impact | 129 | 11,376 |
| dash | 250 | 22,052 | | burst | 395 | 34,840 |
| swing | 160 | 14,112 | | hurt | 150 | 13,232 |
| hit | 111 | 9,792 | | death | 600 | 52,920 |
| stagger | 181 | 15,964 | | click, blip, chime | 15, 50, 260 | 1,324, 4,412, 22,932 |
| parry | 183 | 16,096 | | wind, murmur, drone | 3,600 | 317,520 each |
| cast | 300 | 26,460 | | **all** | | **1,228,060** |

The three loops are 77.6% of it. One second of one-shot is 88,200 bytes. **869,092 bytes
are left under the 2 MiB line: 9.85 s of new one-shot sound.** Synthesis took 32.2 ms for
all twenty in a release build (SOUND.md 11, 436-438), about 26 ms a megabyte.

### 2.2 The mixer, and how it chooses among 32 voices

Natively (`mixer.rs`, `device.rs`): `cpal` opens the default device asking for 512 frames
(`device.rs:72-99`); the callback renders exactly what it is handed (`device.rs:187-222`).
Commands (`Cue { cue, left, right, pitch }`, `Loop`, `Master`, `Quiet`, `mixer.rs:20-40`)
cross from the frame thread in a `Mutex<VecDeque>` the callback only `try_lock`s
(`mixer.rs:42-83`). A cue takes **the first free voice, else the quietest by its starting
gain** (left + right, not by what it is playing now), and the stolen voice's last output is
carried on and dies in 0.5 ms (`mixer.rs:179-202`). Pitch is a playback step clamped to
0.25-4 (`mixer.rs:174`): faster is also shorter. Two loop slots fade at 1 a second and are
never stolen (`mixer.rs:205-220`, `:253-277`); the sum is soft-clipped past 0.7
(`mixer.rs:297-307`). The callback allocates nothing (test `mixer.rs:533-570`).

In the browser (`web.rs`): a pool of 32 chains made once (gain → stereo panner → master →
analyser → destination, `web.rs:201-223`); a cue is a new `AudioBufferSourceNode` with
`playbackRate` = pitch in the first chain whose source has ended, else the quietest chain's
source is stopped (`web.rs:288-348`). The context is made on the first gesture
(`web.rs:113-139`); cues before it are dropped and counted.

At most **8 cues start a frame**, the nearest to the listener (`cues.rs:39-40`, `:435-453`).
There are no buses: one master (`(volume/100)²`, mute) and the air at 0.35 under it
(`mod.rs:26`, `:152-161`).

### 2.3 Where each cue comes from

The sound reads **every sample of every entity once, in tick order, up to the render tick**
(`mod.rs:217-271`: a sample at tick T is read once `T ≤ render tick`, `mod.rs:231-234`), and
each entity's removal (`mod.rs:226-229`, `:261-270`). It reads nothing of the reliable stream.

| Cue | Inferred from | Fields | Where |
|---|---|---|---|
| swing | a body's stance becomes `SWING`, or `WINDUP` → `RECOVER` | `EntityState.anim` | `cues.rs:255-257` |
| stagger, cast, dash, death | the stance becomes `STAGGER`, `CAST`, `DASH`, `DEAD` | `anim` | `cues.rs:258-261` |
| parry | `PARRY` ended within 0.25 s of opening | `anim`, the samples' ticks | `cues.rs:264-273` |
| hit | the health the wire carries fell (not by dying), at most every 0.3 s | `EntityState.health` (own party, creatures, the target only: `session.rs:499-511`) | `cues.rs:275-284` |
| land, step_a/b | air → ground after 48 u or 0.15 s; 64 u of ground every ≥150 ms | `pos`, `flags & ON_GROUND`, `anim` | `cues.rs:285-318` |
| launch | a bolt's first sample with its owner's body behind it on its line, or the own body's bolt | `SpawnInfo::Projectile.owner`, `yaw`/`pitch` (its direction), `pos` | `cues.rs:188-194`, `:231-244`; `mod.rs:250-254` |
| impact | a bolt removed whose way on hits the world, or within 48 u of a body | removal, last two `pos` | `cues.rs:324-340` |
| burst | a harmful area's first sample, its owner in sight | `SpawnInfo::Area.{owner, harmful}` | `cues.rs:195-197` |
| own swing | a predicted `Action::Swing` (at most one a frame) | the own prediction | `cues.rs:363-370` |
| own cast | a predicted `Action::Fire` or `Action::Area` | the own prediction | `cues.rs:371` |
| own stagger, death, parry | the zone's word on the own body, each with its tick | `ClientState::own_anims` (`crates/gm-net/src/client.rs:423-426`) | `cues.rs:374-396` |
| own hurt | the own health fell | own record's `health` | `cues.rs:397-401` |
| own land, steps | the mover's own ticks | `OwnNow.travel`, `on_ground` | `cues.rs:402-431` |
| click, blip, chime | a button; a chat line; an invitation or a trade asked | the screens; `ChatFrom`, `Heard`; `Invited`, `TradeAsked` | `screens.rs:967`; `online.rs:1300`, `:1316`, `:1334`, `:1457` |

Never heard though on the wire: `Hit` (who hit whom, how much, how much the block took,
where: `control.rs:863-872`, sent to every session `crates/gm-server/src/zone/outcomes.rs:138-146`),
`Healed` (`control.rs:876-881`), `Moment` (`control.rs:920`, the client drops it in its
catch-all `online.rs:795`), `Killed`, the status masks, `RELOAD` and `DOWN` stances, the
own body's dash.

### 2.4 The `sound` key: where it is parsed and where it stops

`abilities.toml` row → `AbilityToml.sound: Option<String>` (`gm-content/src/lib.rs:260-262`)
→ its shape checked as a key, nothing more (`gm-content/src/looks.rs:258-269`) →
`AbilityLook.sound` (`looks.rs:20`, `:276`) → written into the bundle's manifest
`AbilityEntry.sound` (`gm-tools/src/content.rs:1163-1168`; `gm-model/src/manifest.rs:145-150`)
→ printed by `gm-tools content report` as "- (by verb)" when absent
(`content.rs:2344-2353`). **It stops there**: the client reads `AbilityEntry.icon` and `.prop`
(`front/stage.rs:34`, `:387`; `app/sheet_view.rs:80`; `app/hud_view/facts.rs:272`) and never
`.sound`; `content check` does not ask whether it names a patch; no row uses it. CONTENT.md 3
(line 99) already gives its meaning: "the patch its cues use; absent: the patch of its verb
kind as today".

`gm-tools` links `gm-model` and `gm-content` but not `gm-client`
(`crates/gm-tools/Cargo.toml:14-30`), so today it cannot know the patch names it would
validate against: the patch table would have to move to `gm-model` (where `det` already is).

### 2.5 What a sound per ability costs: rendered variants against parameters

| Way | Memory | Code | Verdict |
|---|---|---|---|
| A patch of its own for each ability, three beats each (wind-up, release, impact), ~200 ms each | 97 × 3 × 17,640 ≈ **5.1 MB** | ~20 lines of table each | **Does not fit** the 2 MiB line (869,092 free) |
| Families: 3 physical kinds × 2 beats (swing, hit) + 6 elements × 3 beats (cast, release, impact) + ~10 events (block, miss, heal, status on/off, knockdown, reload, gunshot, buff, guard break), 150-250 ms each | ≈ **0.61 MB** (estimate) → 1.84 MB of 2 MiB | ~35 new patches, a few KB of rodata | **Fits**, barely; each ability differs by the parameters below |
| Parameters at play time: **pitch** | 0 | exists (`Command::Cue.pitch`, `mixer.rs:24-29`; `playbackRate`, `web.rs:320`) | free; also stretches a cast patch to a cast's length (pitch < 1 is longer) |
| **gain** | 0 | exists (left/right) | free |
| **layers** (two patches at once: the body's kind and the element) | 0 | exists (two `Cue`s) | costs voices (32) and the 8-a-frame cap |
| **filter** per voice | 0 | not there: natively a state-variable filter per voice in `mixer.rs` (~40 lines; CPU to be measured against `max_block_us = 200`, today 91.5 µs for 31 voices, SOUND.md 11 line 440); in the browser a `BiquadFilterNode` per chain and two more `web-sys` features | worth it only if pitch and layers are not enough |
| Halve memory: `i16` storage natively | −50% native | the mixer converts per sample | the browser keeps `f32` in its own audio memory anyway |
| Halve the loops: render them at 11,025 Hz (they are low-passed at 500, 600 and 200 Hz) | −476 KB | a rate per patch in the mixer and in `createBuffer` | changes SOUND.md 1.5's "22,050 Hz" for loops: Josip's |

**Recommendation**: families plus pitch, gain and a two-layer choice, written as sound sets
(10.2 P5); a signature patch of its own only where a set cannot say it. Start-up cost grows
about 16 ms natively for 0.6 MB (from SOUND.md 11's rate; the browser's not measured).

### 2.6 What `--sound-dump` and `check-sound.sh` can prove

`--sound-dump FILE` renders the mixer from the frame clock at 22,050 Hz into a 16-bit stereo
WAV, at full gain and without the air (`device.rs:224-273`, `mod.rs:152-155`, `:341-343`):
a cue starts at the first sample of the block rendered at the end of the frame that issued
it (`mod.rs:281-290`), so **a cue's onset in the WAV is quantised to the frame**, and the
WAV's clock is the frames' (a frame is clamped to 0.25 s, `device.rs:247-262`).

`scripts/check-sound.sh` proves: the unit tests (≥5 synth, ≥8 mixer, ≥9 cues, ≥1 ears:
lines 60-66); an offline walk's WAV read in 100 ms windows for silence and steps (98-115,
`scripts/dev/wav-windows.py`); the arena with fifteen bots for at least one swing, one blow
landing, one launch, nothing dropped, the block cost (117-143); with `--browser` both builds'
context running, cues started, steals under half and the same patch hash as native
(151-210). The nightly lane runs it with `SKIP_TESTS=1` (`.github/workflows/gates.yml:145-146`,
`:169-170`); the fast lane runs every unit test (`ci.yml:77`).

It **cannot** prove: which patch a cue used (the report counts by cue name, `mod.rs:383-405`,
a fixed list), that a sound starts in the frame its picture does (no frame numbers beside
the WAV), or anything about feel. A cue trace (frame number, WAV seconds, cue, whose) is the
missing piece (10.2 P1).

---

## 3. What the client knows without new bytes (question 2)

### 3.1 The facts, and where they come from

Snapshots (PROTOCOL.md 5, lines 165-272): one per client per server tick, 64 Hz in a fight
(the arena, the dungeon) and 20 Hz in the town; bodies within 512 u every tick, to 1,536 u
every second tick, beyond every sixth (at 20 Hz: every tick, and every second tick far:
PROTOCOL.md 257-263). A track keeps a sample only when a record changed, plus a "rest
sample" one band interval back after a rest (`client.rs:343-361`). Others are drawn
6-13 ticks behind (94-203 ms at 64 Hz; 2-5 ticks, 100-250 ms, in the town; PROTOCOL.md
337-342). The reliable stream's messages are acted on when they arrive (`online.rs:766-790`).

### 3.2 The beats of the standard against the data

| Beat | Data it needs | Where it is today | Missing, and its cost on the wire |
|---|---|---|---|
| Wind-up or cast shows from its first tick (others) | stance, ability, its times | `anim` + `acting` (`snapshot.rs:104-107`, written only with a script's stance `:540-545`); the pack has every ability's ticks (`online.rs:1907-1917`) | first tick exact within 512 u; up to 1 tick late to 1,536 u, 5 ticks (78 ms) beyond, by the bands |
| the same (own) | the predicted script | `c.mover.script`, `script_anim` (`online.rs:2220-2238`) | none |
| Which dash or charge | the ability | `DASH` carries no `acting` (`mover.rs:71-74`) | `acting` with `DASH`: +8 bits on the stance change |
| True shape and reach of an area or cone before it lands | the area step's `shape`, `origin`, `delay`, `at`; the body's place, yaw, pitch | pack via `acting`; `pos`, `yaw` (12 bits), `pitch` (11 bits) on every body; the BSP for an aim ray | a Classic body's chosen target (the zone aims under it, `zone.rs:1709-1718`) is in no snapshot: +a uvar entity id in the cast's record, **not recommended** (draw along the facing, or wait for the area) |
| The area once it lands | origin, direction, extent, ability | `SpawnInfo::Area.{owner, def, radius, harmful}`, `yaw` = its direction (`session.rs:692-711`) | `def` is the owner's **kit** index: unknown for another's area; inferable from the owner's last `acting`; or the pack's id in the spawn record, +8 bits a record (it repeats until acked) |
| One strike moment (others) | the strike tick | the `WINDUP`→`SWING` sample's tick | none (section 9: the client's rules break it, not the wire) |
| Bolt's element in flight (own) | its ability | `def` → own kit → `damage_ink` (`online.rs:2076-2089`; `view.rs:352-360`) | none |
| Bolt's element in flight (others) | its ability | `def` is the owner's kit index (`snapshot.rs:26-31`) | inferable from the owner's last `acting` (wrong when a bolt is still flying as the next spell begins); or the pack's id in the spawn record, +8 bits a record |
| Who hit whom, how much, where | the blow | `Hit { attacker, target, amount, absorbed, at }` to every session since v32 (`control.rs:863-872`) | none |
| A hit's damage kind (own) | the ability | the own last acted ability for 3 s (`hud_view/state.rs:8`, `:144-151`, `:160-180`) | none (same ambiguity) |
| A hit's damage kind (others) | the ability | not in `Hit` | inferable from the attacker's last `acting`; or `Hit` gains a kind: +1 byte (or the ability: +2 bytes) a hit to every session |
| When a hit happened (to show it on the drawn blow) | its tick | not in `Hit` | stamp each arrival with the newest snapshot tick (0 bytes, ±1-2 ticks); or `Hit.tick`, about +4 bytes a hit |
| A heavy blow | the ability's `heavy` | pack (`vocab.rs:747-749`) via `acting` | none (7 rows are heavy: greatsword, spear, claymore, greataxe, warhammer, scythe, whirlwind) |
| A block | the hit and the guard | `Hit.absorbed > 0`; `flags::GUARDING` on every body (`snapshot.rs:58`); a full block is `amount == 0` | none |
| A parry (own and its attacker) | the moment | `Moment::Parried`/`WasParried` to the two bodies (`outcomes.rs:65-71`), dropped by the client (`online.rs:795`) | none |
| A parry (third parties) | the moment | the `PARRY` stance closing within 0.25 s (`cues.rs:25-27`, `:264-273`), `flags::PARRY` | `Moment` to all in sight: 9 bytes an event (measured, PROTOCOL.md 1286) |
| A broken guard | the moment | own: `Moment::GuardBroke`/`BrokeGuard`; others: `GUARDING` dropping with a `Hit` | as above |
| A miss | the absence of a hit | no message; inferable: a swing's active window ends with no `Hit` from it (allow a round trip for the own); a bolt removed with no body within 48 u (`cues.rs:324-340`) | none; an explicit miss message is not worth its bytes |
| A status gained or lost | the bits | the mask on every body; the own block's full list with remaining, stacks, source (`snapshot.rs:121-152`) | none for a mark (others' stacks are not sent: Chill ×3 would need 3 bits) |
| A heal | who, whom, how much | `Healed { source, target, amount }` to every session (`control.rs:876-881`); own health rising | none |
| Knockdown, death | the stance | `DOWN` (13), `DEAD`, `Killed`; the Knockdown and Launched bits | none |
| Recovery | the stance | `RECOVER` with `acting` | none |

### 3.3 The four wire additions, priced (only if Josip wants exactness over inference)

All four would be protocol v41 (version numbers are the orchestrator's to take). Bitcode's
sizes are estimates from the one measured message (`Moment` 9 bytes with its 2-byte prefix,
PROTOCOL.md 1286); a uvar on the snapshot is 8 bits for an ability id ≤ 127
(`crates/gm-net/src/bits.rs:71-82`; the pack has 97).

| Addition | Bytes | Volume (estimate) | Buys |
|---|---|---|---|
| W1 `Hit` gains the ability (u16) | +2 a hit | tens of hits a second in an arena (LOOK.md 13.13, 1361): <100 B/s of 30,720 | every hit's kind, heaviness and sound, exactly |
| W1' `Hit` gains its tick (u32) | +4 a hit | <200 B/s | others' confirmations exactly on the drawn blow |
| W2 the pack's ability id in projectile and area spawn info | +1 a spawn record | 87-123 bolts in 20 s in the gate's fight (SOUND.md 11, 456-457), each repeated until acked: tens of B/s | everybody's bolts and areas in their element, exactly |
| W3 `acting` with `DASH` | +1 a dash | negligible | which dash or charge |

The first kit needs none of them. SOUND.md 1.3 says the zone sends nothing *for* a sound
"and never will"; W1 would be bytes partly for a sound: Josip's decision.

---

## 4. Effects (question 3)

### 4.1 How `fx.rs` builds and draws

Every frame the client rebuilds a list of coloured vertices (`FxVertex`: position and RGBA,
28 bytes, `fx.rs:18-23`) from what the snapshot and the prediction say: `Effects::begin`
ages what is in the air (`fx.rs:638-670`), `fighter` handles each body (`fx.rs:770-842`),
`projectile`/`area` each entity (`fx.rs:848-863`, `:922-958`), `draw` adds what lingers
(`fx.rs:961-1053`), `end` forgets what was not seen (`fx.rs:1056-1061`). The frame appends it
to the renderer after the bodies, with the rings at the feet (`app/frame.rs:645-692`); the
renderer uploads it whole (`render.rs:1675-1690`) and draws it in **one call**, alpha
blended, depth tested and not written, no culling (`render.rs:1386-1425`, `:1746-1751`). The
buffer starts at 6,144 vertices and grows to the next power of two (`render.rs:1426-1432`,
`:1676-1684`).

The primitives (`fx.rs:55-251`): `sector_with`/`sector` (a ring piece on the floor, a
segment every 7.5°), `band_with` (a band standing on an arc), `line`, `wall` (a cylinder's
wall), `streak` (a ribbon facing the eye), `glint` (a diamond facing the eye), `disc` (a mark
on a surface), `shadow`. What lingers has an age and a fixed time: slash 0.10 s sweep +
0.24 s, spark 0.22 s, burst 0.35 s, flash 0.14 s, number 1.1 s, bullet mark 20 s
(`fx.rs:588-608`). Colours: by side (own warm white, friend blue, foe orange-red,
`fx.rs:357-365`), `BOLT`, `HARM`, `HELP` (`fx.rs:611-613`), the six element colours in code
(`avatars.rs:46-53`, used by the aspect ring and the own bolt's ink) and steel for physical
(`view.rs:358`).

**Triangles per piece, counted from the code** (not measured):

| Piece | Triangles | Where |
|---|---|---|
| a full disc (`sector` 0-360°) | 96 | `fx.rs:127-141` |
| a body's aspect ring (two discs) | 192 | `fx.rs:1136-1153` |
| side ring: own / squad / foe | 96 / 72 / 192 | `fx.rs:1111-1131` |
| a body's shadow | 24 | `fx.rs:99-111`, `:275-319` |
| a wind-up wedge (90° arc) | 76 | `fx.rs:1157-1201` |
| a slash (wedge, ribbon, two bands) | 148 | `fx.rs:977-1012` |
| an area (disc, rim, running ring) | 288 a frame | `fx.rs:937-957` |
| a burst (disc and wall) | 144 | `fx.rs:1033-1052`, `:204-215` |
| a bolt / a spark / a bullet mark | 10 / 16 / 20 | `fx.rs:1073-1096`, `:1013-1032`, `:77-93` |

So twenty bodies with an element are 4,320 triangles (12,960 vertices, 363 KB uploaded) a
frame before any fight effect. LOOK.md 13.6 (1179-1180) says the effects are "one draw call
of a few hundred triangles" and were never measured: that is no longer true in a crowd.

### 4.2 What an effect can be given

A place and facing (feet, chest height, the eye for billboards), a reach and an arc (from
the ability), radii and heights, a colour and an alpha that may vary along the shape (the
`_with` forms take a function of the place along the angle), and a time (an age against a
fixed span, or the stance's own time: the wedge fills over the wind-up, `fx.rs:828-831`).
Not available: textures, particles kept between frames, lighting, depth write, anything
on the GPU but the triangles (LOOK.md 13.1.4, 1066-1068).

### 4.3 A table of effect recipes keyed by `fx`

A recipe is data the client interprets with the primitives above, one entry per beat of the
reference's spell (cast, release, travel, impact, mark) and of a blow (wind-up, strike,
impact). A sketch of `assets/content/fx.toml` (names and colours come from A2's
`IDENTITY.md`; nothing here chooses them):

```toml
# A recipe: what each beat draws. Inks are tokens of the identity table; sizes in units,
# times in seconds; `at` says where a beat stands (hands, feet, weapon, aim, impact).
[[fx]]
key = "fire_bolt"
ink = "fire"
cast    = { at = "hands", glow = 10.0, shape = "rise", pulse = 9.0 }    # while CAST lasts
release = { at = "hands", flash = 18.0, shape = "ring", secs = 0.12 }
travel  = { trail = "streak", width = 1.4, flicker = 0.3 }              # the bolt
impact  = { at = "impact", burst = "rise", radius = 40.0, secs = 0.35 }

[[fx]]
key = "flame_burst"
ink = "fire"
telegraph = { shape = "row" }            # the true shape from the ability row's numbers
impact    = { burst = "rise", fill = "shape", secs = 0.30 }
```

- **Where it lives.** `fx.toml` parsed by `gm-content` (beside `looks.rs`), compiled into the
  bundle's manifest as an `FxEntry` list (a manifest format bump: today
  `MANIFEST_VERSION = 9`, `manifest.rs:10`, refused by a client of another, `:238`); the
  ability row's `fx` key into `AbilityEntry` beside `sound` (`manifest.rs:145-150`).
- **What checks it.** `gm-tools content check` (the abilities loop, `content.rs:1156-1169`):
  every `fx` names a recipe, every ink a token, every number in range, every beat a known
  primitive.
- **Default by verb and kind** when a row names none, as today's "by verb", so the rows
  need keys only where an ability is meant to look its own.
- **Budget.** Triangles a recipe a frame (from 4.1's counts) and the frame cost (4.5).

### 4.4 A telegraph in the true shape, from the row's own numbers

What the client has (3.2): the acted ability's area step (`shape`, `origin`, `delay`, its
`at`), the body's drawn feet, yaw and pitch, the BSP.

- **Anchor**: `SelfFeet` → the drawn feet; `Weapon { offset }` → the offset in the body's
  yaw frame, as the own tracer already does (`online.rs:2336-2341`); `Aim { range }` → a
  client twin of `Zone::aim_point` (`zone.rs:1812-1834`: the first world surface or body
  along the view ray, dropped to the ground) against the BSP and the drawn capsules;
  `Impact` → the own tracer's end, unknown for another's bolt.
- **Shape**: a cone is `sector(feet, (yaw - half_angle, yaw + half_angle), (0, length))`,
  the melee wedge's own primitive; a sphere or cylinder a disc of its radius; a box a turned
  quad. Exact from the numbers; the yaw is the wire's (0.1° steps).
- **Time**: filled from the cast's first sample to the step's `at`, as the wedge fills over
  a wind-up (`fx.rs:828-831`); an area with a `delay` (only `quake`, 1,300 ms, of the 23
  areas) exists on the wire from its spawn (`zone.rs:1836-1854`), so it fills again over its
  delay in its true shape (its direction is the entity's yaw, `session.rs:702`).
- **Limits**: the zone aims at the frame's aim and the live positions; the telegraph shows
  where the body looked a render delay ago. A Classic body's chosen target is not known to
  others (3.2). For the own body all of it is exact from the prediction.

### 4.5 Measuring an effect's frame cost

There is no switch for effects and the offline client draws none (`frame.rs:322-359`: fires
only), so today nothing can measure them. The method to copy is `check-look.sh`'s prop cost
(lines 138-180): `gm-client --map assets/maps/built/town.bsp --bench FRAMES --no-vsync
--crowd 48 --crowd-dir DIR --headless [--software]`, a bare run against a run with the
thing, five pairs, the median of the differences; reported on the software GPU (the gate's
default) and gated on the real GPU with `--gate-fps` against `[look]`. For effects:

1. a crowd that draws effects offline: `--crowd-fx KIND` (each member draws its stance's
   recipe on its cycle in `Avatars::push_crowd`, `avatars.rs:811-904`), and `fx_tris=` on
   the `--report` and `bench:` lines (`app/report.rs:7-24`);
2. pairs `bare` / `--crowd-fx all` in `check-look.sh`, on `--software` (Lavapipe: the cost is
   fill, so large blended discs near the camera matter, not vertex counts) and on the iGPU;
3. a line `[look] max_fx_draw_ms` beside `max_prop_draw_ms = 0.5` (`budgets.toml:169`), and
   possibly a triangle cap a frame. COMMON.md 1: by difference, on a quiet machine, with the
   load and the GPU beside every number.

---

## 5. Animation (question 4)

### 5.1 The choice of a clip

`Avatars::push` hands the animator the body's stance, its hold (right hand, or the left for
a guard), the acted ability's key and times, the look's key (`avatars.rs:601-643`). The
rows a stance plays, in order: the acted ability's own; the look's for what it holds; the
look's for any hold; the hold's; anybody's (`crates/gm-model/src/clips.rs:386-427`). Of
several, the one whose clip's wind-up mark is nearest the ability's, by |ln(strike/windup)|
(`clips.rs:429-454`): a quick bolt plays `bolt`, the fireball `cast`. For another body the
times come from the pack by `acting` (`online.rs:1907-1917`, `Act::of`).

### 5.2 Stretching, and where the strike is defined

`Act::of` gives the wind-up as the first step's `at` plus its arc's windup, the active and
recovery ticks for a melee first step; for any other first step only the time to that step
(`crates/gm-model/src/anim.rs:303-333`). `clip_seconds` maps the stance's clock onto the
clip (`anim.rs:412-460`): `[0, strike)` over the wind-up, `[strike, rest)` over the active
ticks, the recovery at the clip's speed to twice it; a cast's `[0, strike)` over the time to
its step, then the clip's own speed. **The strike is a mark per clip**: `strike` and `rest`
seconds in its `[[clip]]` row (`anims.toml`, e.g. `slash` 0.20/0.33), packed as frames
(MODELS.md 9.1, 456-471), read by `Clip::mark`. The stance's clock is the client's frame time
since it saw the stance change (`anim.rs:740-755`); each stance is faded into (70 ms to a
wind-up, **50 ms to a swing**, 160 ms to a recovery, `anim.rs:23-32`), so the drawn pose
reaches the strike frame up to 50 ms after the stance changes. A test holds the marks to the
ability's times in the animator's own clock (`anim.rs:1028-1100`) and every ability's
stretch to between a third and three times the clip's speed
(`crates/gm-tools/src/clips.rs:41-43`, `:862-892`). **Nothing ties the strike frame to the
effect or the sound** (section 9).

### 5.3 The first-step rule

`script_anim` (`zone.rs:2587-2604`), `swing_of` (`app/view.rs:335-348`) and `Act::of`
(`anim.rs:316-332`) read only an ability's **first** step. `charge` is the one row whose blow
is not its first step (`move_self` 400 ms, then a melee arc at 400 ms with no wind-up): its
stance is `DASH`, then `CAST` while the arc is active; so its blow plays the cast clip,
draws no wedge and no slash, and is heard as a cast by others (the own body hears a swing:
`Action::Swing` comes from the arc step, `mover.rs:1415-1420`). The other multi-step rows
(`sword_3`, `dagger_3`, `break_armor`, `shadow_slash`, `bellow`, `primal_rage`,
`will_of_steel`) begin with their main verb and are unaffected.

### 5.4 From a library or the pose tool to the bundle

1. A `[[clip]]` row in `anims.toml`: `source` (`ual1:` or `ual2:` and the library's name),
   `cut`, `mirror`, `turn`, `pose` (keys on the rig, written as the procedural poses are:
   the "pose tool"), `point`, `left_hand`, `loop`, `strike`, `rest` (the file's header,
   lines 1-49; MODELS.md 9.1, 507-520).
2. `scripts/art/fetch-sources.sh quaternius-ual quaternius-ual2` (in the cache here:
   `cache/art/quaternius-ual*`), then `python3
   scripts/art/clips.py KEY`: Blender in Docker (`scripts/art/blender.sh`,
   `blender-clips.py`) samples the library, Python retargets and writes
   `assets/content/anims/KEY.gmk`, committed (`clips.py:1-26`). A keyed clip is a `pose` on
   the library's idle and still goes through Blender for that idle.
3. A `[[play]]` row: `state` (`blow` is the three of a swing), `hold`, `ability` or `model`,
   `clip`, `legs`, `over`, `carry`, `speed`.
4. `gm-tools content build` packs `clips.gmk` (set version 3) into the bundle with its
   hash in the manifest; bump `assets/content/VERSION` (54 today); `content check --built`
   reproduces it byte for byte (CONTENT.md 5.2, 604-613; HANDOVER 2.1, 370-395).
5. Look: `gm-tools content look KEY --clip X --out x.png`; `gm-client --offline --headless
   --crowd 8 --crowd-state blow,0.08 --crowd-act W,A,R,KEY --screenshot x.ppm` (MODELS.md
   9.1, 653-658).
6. Budget: clips are in `[art]`'s characters' share; 35 clips are 92,223 bytes (MODELS.md
   9.1, 476-478), about 2 KB a second of clip packed; **the phone's share has about 196 KB
   left** (HANDOVER 2.4, 461-463).

### 5.5 Clips the two libraries have that nobody has judged

Listed from the libraries' own files (43 animations each); none is named in any document or
row:

| Clip (library) | Seconds | Could serve |
|---|---|---|
| `Hit_Head` (1) | 0.43 | a second flinch, a blow to the head |
| `Hit_Knockback` (2) | 0.83 | the flinch under a heavy blow |
| `Idle_Shield_Break` (2) | 1.07 | a guard broken |
| `LayToIdle` (2) | 1.53 | getting up after a knockdown (HANDOVER 2.2 lists "a knockdown and getting up" as missing) |
| `Spell_Simple_Idle_Loop` (1) | 2.10 | a cast held: the hands' glow for as long as a cast lasts |
| `Pistol_Reload` (1) | 1.67 | the pistol's reload (MODELS.md 9.1 lists the reload as procedural) |
| `Melee_Hook`, `_Rec` (2) | 0.47, 0.60 | another empty-hand blow |
| `Sword_Regular_B`, `_Rec`, `_C`, `_Combo` (2) | 0.53, 1.03, 2.00, 3.00 | more blade strokes for chains |
| `Jump_Start`, `Jump_Land` (1) | 1.33, 1.27 | a leap's take-off and landing |

Tried and not shipped, by MODELS.md 9.1 (615-619): the armed idle, the shield dash, the two
sword lunges, the call; the roll, the slide and the dive for the dash (629-633).

### 5.6 What First Person draws

The own body is not drawn; the held prop is drawn in view space (`Avatars::view_model`,
`avatars.rs:722-790`) moved by `swing` (−1 in the wind-up, 1 in the swing, 0.55 in the
recovery, 0 otherwise, eased at 34 a second, `online.rs:2574-2581`), a kick of 1 on a
predicted shot decaying at 6 a second (`online.rs:2582-2585`), the stride's bob and the
reload (`avatars.rs:745-780`). No arms or hands; nothing for a cast's wind-up (`CAST` is 0);
an empty or sheathed hand draws nothing (`online.rs:2596-2613`). The own slash is drawn
under the eye so it crosses the view (`online.rs:2256-2258`). LOOK.md 6.4 (624-625) says a
kick comes "on a launch or a swing"; the code kicks on a launch only. A First Person build
holds only what shoots, and the knife (MODES.md 2; BUILDING.md 879-880): its kit is the gun
mode's plus the body skill.

### 5.7 What the procedural states do

`stance()` (`anim.rs:124-290`): `DASH` a fixed forward lean, arms back (190-195); `DOWN` on
the back at once, the fall being the 90 ms fade (251-260); `RELOAD` the weapon low, the off
hand working at 7 Hz (261-272); `COMMAND` on one knee, an arm out (234-242); `SIT` (243-250);
`STAGGER` leaning back with a 14 Hz wobble, the `hit` clip laid over it (273-280; anims.toml
`over = true`); a fallback `CAST` with both hands forward, pulsing (221-233). Getting up from
`DOWN` is the 120 ms fade into the next stance.

---

## 6. Feel (question 5)

### 6.1 `hit_stop_ms`

Authored on every melee arc (35 rows: 28 at 30 ms, 7 at 40 ms; default 0,
`gm-content/src/lib.rs:433-434`), compiled to ticks rounding up (`lib.rs:904`;
`crates/gm-core/src/tick.rs:41-45`): **30 ms is 2 ticks (31 ms) at 64 Hz and 1 tick (50 ms)
in the 20 Hz town; 40 ms is 3 ticks (47 ms) and 1 tick (50 ms)**. Stored as
`MeleeArc.hit_stop` "Ticks the attacker's animation freezes on hit" (`vocab.rs:419-420`;
VOCABULARY.md 5.1, line 78) and carried to every client in the pack. Nothing reads it.

### 6.2 A hold of the pose in presentation only

The animator is per body and is advanced with the frame's `dt` (`avatars.rs:622-643` →
`Animator::advance_motion`, `anim.rs:729-778`). A hold is a per-body `hold_until` in the
avatars' track: while it lasts the animator is advanced by 0 (the stance clock and the fade
both stop); the next stance change still resets it on time (`anim.rs:740-745`), so the hold
eats part of the swing's drawn motion and never its timing. Nothing of the mover, the
prediction ring or the stance timeline is touched. In First Person the same hold stops
`view.swing` easing (`online.rs:2580-2581`).

When: for **another's blow**, when its confirmation is shown at the drawn strike (6.4, 10.2
P4); for **the own blow**, either when the zone's `Hit` arrives (a round trip after the drawn
strike: by then a sword's 60 ms active window has passed and the hold would fall on the
recovery) or at the drawn strike by the client's own wedge test against the drawn bodies,
which is what the zone tests too (it rewinds to the attacker's view, PROTOCOL.md 7.4,
360-369), at the price of a false hold when the zone refuses (a block, a parry, an evasion).
That is a decision (11).

A flinch of the struck body is the same mechanism the other way: the library's `hit` clip
laid over **any** stance for its 0.33 s (today `over` is used for `STAGGER` only,
`anim.rs:646-657`), `Hit_Knockback` for a heavy blow (5.5).

### 6.3 A camera impulse, and its setting

The camera is made in `Online::seen` (`online.rs:1676-1742`): First Person at the eye,
Classic by `orbit_camera`, Action by `third_person_camera` (`app/view.rs:73`), the latter two
traced against the BSP. The recoil's punch is the one impulse today: angles that decay
(`app/mod.rs:127-128`, `:158-159`; `online.rs:1708-1719`) applied in First Person only
(`online.rs:2617-2633`). An impulse for heavy blows belongs beside it, **as angles** (no
position, so no wall to trace against) in all three viewports, and **only in the picture**:
the frames sent carry `self.sim` yaw and pitch (`online.rs:1535-1550`), which an impulse must
never change. The setting is a key in `settings.toml` / the browser's `localStorage` entry
(CLIENT.md 8, 956-978; `settings.rs:14-41`, parse `:109-160`), a box on the settings page
beside the sound's (`menu/pages.rs:322-357`), and its words in `assets/words/en.toml`.
"Heavy" has to be defined (the row's `heavy`, a 40 ms hit-stop, a share of health): 12.

### 6.4 Where the flash, the spark and the numbers are made

| Thing | Made in | From |
|---|---|---|
| spark at the chest and flash, for a body whose health the client knows | `Effects::fighter` (`fx.rs:786-809`) | the health drop in the drawn sample |
| spark and number where the own hand's blow landed | `Effects::hit` (`fx.rs:687-700`), from `on_hit` (`online.rs:1375-1415`) | `Hit` on arrival; a bolt's waits for the own tracer to get there (`fx.rs:691`) |
| spark and small number for another's blow on another | `Effects::seen_hit` (`fx.rs:718-723`) | `Hit` on arrival |
| "Blocked" | `fx.rs:693-699` | `amount == 0 && absorbed > 0` (own hand only) |
| healing numbers | `fx.rs:727-730`, `online.rs:1936-1946` | `Healed` |
| the numbers' look | `Effects::numbers` (`fx.rs:736-766`), drawn by `hud_pops` (`hud_view/world.rs:199`) | |
| the flash's tint | `avatars.rs:597-600` | `Effects::flash` (`fx.rs:1064-1066`) |
| the red edge | `hud_view/world.rs:9-25` | `Effects::own_hurt` (`fx.rs:800`) |

---

## 7. Statuses (question 6)

**The twenty** (`vocab.rs:64-116`): Slow, Haste, Root, Bleed, Burn, Chill, Shock, Silence,
Stagger, Fortify, Weaken, Expose, Regen, Stealth, Knockdown, Launched, Taunt, Fury, Cleanse,
Dispel. Boons: Haste, Fortify, Regen, Stealth, Fury (`vocab.rs:213-218`). **Cleanse and
Dispel are instant and never stored** (`vocab.rs:220-223`; `status.rs:146-160`); **Shock lasts
one tick** (MATRIX.md 8, 243); Chill at its stacks becomes Root (Freeze) and clears
(`status.rs:208-226`); Stealth keeps a body out of snapshots beyond `m` units (MATRIX.md 8,
250). All twenty appear in the content (by script).

**How the mask reaches the client**: `Statuses::mask()` over the stored slots
(`status.rs:77-83`) → `EntityState.status` of every body (`session.rs:657`) → 24 bits when
it changed (`snapshot.rs:552-554`) → `RenderEntity.status` (`client.rs:833`, from the nearer
sample) → `Body.status` (`online.rs:1995`); the own body's from its predicted statuses
(`online.rs:2684`), adopted from the own block's full list.

**What is drawn today**: stagger or root darkens the body, taunt flushes it red, haste
brightens it, one at a time (`avatars.rs:587-596`); the own statuses are chips over the
hotbar with icons (LOOK.md 3.3, 409-415); a target's plate shows its elements, not its
statuses (LOOK.md 3.4, 417-426). Knockdown shows as the `DOWN` stance. Nothing else.

**Where a mark would be drawn**, three places, not exclusive:

- **On the name plate**, after the name: the plates are laid out and drawn in
  `hud_view/world.rs:41-192` (an element's icon is already drawn there, `:134-145`); a `Tag`
  is filled in `other_tag` (`online.rs:2011-2051`). **All 18 stored statuses already have
  icons** (`assets/content/icons/status_*.png`, four densities). Cheap, colour-blind safe,
  limited to bodies with a name within 900 u and in sight (`online.rs:2024`). Cost: the
  HUD's `max_hud_ms = 0.15` (`budgets.toml:172`).
- **On the body**, as effect triangles: a mark at chest or head height, or a swirl at the
  feet that keeps clear of the side ring (radius 16-19.6) and the aspect ring (8.5-14),
  `fx.rs:1111-1153`. Reads at a distance and from above (Classic's camera).
- **On the body's tint**, as today (`avatars.rs:587-600`): one tint a draw, so it can carry
  one status at most.

Shock, Cleanse and Dispel are events: a flash or burst on the body when the bit appears, or
when several bits clear at once.

---

## 8. Tests and gates (question 7)

| What holds | Where | Run by |
|---|---|---|
| patches: bounds, seamless loops, pinned hashes, memory | `sound/synth.rs` (5 tests) | `cargo test` (CI fast lane, `ci.yml:77`); `check-sound.sh` (60-66) |
| mixer: ears, pitch, stealing without a click, fades, soft clip, no allocation | `sound/mixer.rs` (8) | same |
| cues on scripted sample streams | `sound/cues.rs` (9, lines 494-907) | same |
| gain and pan | `sound/mod.rs` (1) | same |
| effects: sectors, wedge, slash, health spark, area, bolt, own tracer (4), numbers | `fx.rs` (11, lines 1237-1603) | `cargo test` |
| the animator: marks on the server's ticks, fades, stride, legs, laid-over clips | `gm-model/src/anim.rs` (11) | `cargo test` |
| clip set reader | `gm-model/src/clips.rs` (4) | `cargo test` |
| clips against content: stretch within 1/3-3×, no bind pose, head band, feet on the ground, crouch | `gm-tools/src/clips.rs` (7) | `cargo test` |
| the walk's and the fight's WAVs, both browser builds' sound | `scripts/check-sound.sh` | nightly (`gates.yml:145-146`, `:169-170`) |
| the bundle reproduced, props drawn over the crowd (cost) | `scripts/check-look.sh` | nightly (`gates.yml:81-82`) |
| render and RAM on `test_room`, fps on a self-hosted iGPU | `scripts/check-perf.sh` | nightly (`gates.yml:141-142`) |
| sizes: native cap and baseline, both wasm caps | `check-binary-size.sh`, `check-web.sh` | CI `sizes` job |

**Nothing holds the strike moment.** The anim test holds the clip to the ability's times,
the cue tests hold each cue to its own stream, the fx tests hold each effect to its own
frames, but no test puts the three on one clock.

**The "one strike moment" test** (new, `crates/gm-client`, beside the cue tests): a scripted
track for one body (idle; wind-up at tick 10 with `acting` = an ability of the pack; swing
at 20; recovery at 24; idle at 44), sampled as the wire would sample it at full rate, every
second tick and every sixth (with the rest sample of `client.rs:347-357`), at 64 Hz and
20 Hz, drawn at 30, 60 and 144 frames a second with the render tick of `render_tick`. Each
frame: the drawn state by the one rule (`others_at`'s), fed to `Effects::fighter` (when is
the slash pushed?), to an `Animator` with the made-up clip set of `anim.rs:965-1014` (when
does the clip's time cross `strike`?), and the same track to `Sound::feed` (when is the
strike's cue produced?). Assert: the three in the same frame, and that frame the first whose
render tick has reached the swing sample's tick. A second case drives the own mover through
a script and asserts the same for the own body; a third feeds a `Hit` arriving six ticks
before the drawn strike and asserts the spark, the flash, the number and the hit cue land
on the strike's frame. **Today it fails in three places** (section 9: 1, 2 and 5).

---

## 9. The strike moment today: where it breaks

Derived from reading the code; not run.

1. **Others' stances: the picture leads the sound by half a sample interval.** The drawn
   state takes the nearer sample (`client.rs:802`, `if alpha < 0.5 { sa } else { sb }`), so
   the stance, the clip and the slash turn to `SWING` half-way to the swing sample; the
   sound reads that sample only when the render tick reaches it (`mod.rs:231-234`). Half an
   interval is 7.8 ms within 512 u, 15.6 ms to 1,536 u, 47 ms beyond at 64 Hz; 25 ms and
   50 ms in the town. The far cases are more than one frame at 60 fps.
2. **The own swing is heard at the wind-up's start.** `Action::Swing` is pushed when the
   arc step begins (`mover.rs:1415-1420`, with `active_from = now + windup`) and the cue is
   started at once (`cues.rs:364-370`), while the own slash and clip strike at the predicted
   swing: early by the whole wind-up, 80 ms (`dagger_2`) to 700 ms (`drill`), 150 ms for the
   sword. Others' swings are heard at their strike.
3. **The own bolt is heard twice**: `cast` at the predicted release (`cues.rs:371`) and
   `launch` when the zone's copy is first read, about a round trip and a render delay later
   (`cues.rs:188-194`, `:231-234`).
4. **The own bolt's impact is heard late**: at the zone's removal at render time
   (`cues.rs:324-340`), while its number and spark wait for the drawn tracer's end
   (`fx.rs:687-700`; LOOK.md 13.8, 1261-1262).
5. **Others' hits are confirmed before they are drawn**: the spark and the small number are
   made when `Hit` arrives (`online.rs:1396-1400`), about one render delay (≥ 94 ms at
   64 Hz, ≥ 100 ms in the town) before the drawn blow lands; for a body whose health is
   known, the flash and the hit cue come again at render time from the health drop
   (`fx.rs:791-798`; `cues.rs:275-284`): two moments for one blow.
6. **The own melee hit is confirmed a round trip late**, and twice on a body whose health
   is known: the number and a spark at `Hit`'s arrival, a second spark and the flash a render
   delay later.
7. **The charge's blow is drawn and heard as a cast** (5.3).

---

## 10. The build plan

### 10.1 Contract amendments (before any code, in the same package as the first code they govern)

| Document | Sections | What changes |
|---|---|---|
| **new `docs/FEEL.md`** (or LOOK.md 13.14) | all | the standard's six points as rules; the beats per verb (wind-up, strike, impact; cast, release, travel, impact, mark); **one rule for a sample's discrete state** (it takes effect at its own tick, for the drawing, the effects and the sound alike); confirmation at render time; the identity table (from A2's IDENTITY.md); what First Person and Classic show; the tests that hold it; what was rejected and why |
| SOUND.md | 1.3, 1.5, 2, 3, 3.1, 6, 7, 8, 9, 10, 11 | 1.3: the reliable messages a client draws anyway (`Hit`, `Healed`, `Moment`, `Killed`) are heard too; 1.5 and 2: the new patch count, sound sets, the moved table and its memory; 3: the own body's swing at its strike, the own bolt once, the new cues; 6: drop "sound for abilities by name", "blocks", "a heal, a status landing"; 7: the strike test, the cue trace, the kit's WAV; 8: memory and cues a frame; 9: close "whether sounds become content" and "whether a stranger's hit should be heard" (it is on the wire since v32); 1.1's "71,334 bytes left" is stale (the WebGPU cap is 3 MiB, `budgets.toml:84`) |
| LOOK.md | 13.1, 13.2, 13.3, 13.5, 13.6, 13.8, 13.13, 6.4, 8 | telegraphs in the true shape; the cast's beats; everybody's bolts and areas in their element; impact by kind; status marks; block, parry and miss looks; confirmations at the drawn blow; hit-stop and flinch; the camera impulse; First Person's blow and cast; effect recipes; 13.6's "a few hundred triangles" corrected; the new `[look]` line |
| CONTENT.md | 3, 5.1, 5.2, 2 | `sound` names a sound set; the new `fx` key; `sounds.toml` and `fx.toml`; check resolves both; the manifest's new entries and format |
| MODELS.md | 9.1 | the strike mark is the strike moment; the hold and the flinch over any stance; the first-step rule replaced by the first blow of the script; the new clips |
| VOCABULARY.md | 5.1 | `hit_stop`: ticks the attacker's pose is held in the picture when the blow lands; never the simulation |
| CLIENT.md | 8, 4.6 | the impulse setting |
| PROTOCOL.md | 7.3, 8 | a sample's discrete state at its own tick; reliable messages shown at render time; v41 only for the wire additions Josip takes |
| `budgets.toml` | `[look]`, `[sound]` | `max_fx_draw_ms` (new); `max_patch_bytes` kept or raised |

### 10.2 Packages, in order

Each is one topic and a few hundred changed lines; each client package reports what it adds
to the native client and both browser builds (COMMON.md 4). "Decision" names what needs
Josip (J) or the architect (A).

| # | Package | Files | Acceptance | Budget | Decision |
|---|---|---|---|---|---|
| C1 | **The standard and the amendments** of 10.1 | `docs/FEEL.md` (new) or `docs/LOOK.md`, and the sections above | the architect's review; Josip's decisions written in | | J: the standard, where it lives |
| P1 | **The reel**: `shots N NAME` in UI scripts (N consecutive presented frames), a cue trace (frame, WAV seconds, cue, whose) under `--report` or a flag, `kit.ui` for a stage | `crates/gm-client/src/script.rs`, `shot.rs`, `sound/mod.rs`; `scripts/dev/journey/kit.ui` (or beside it); `docs/BUILDING.md`, `docs/CLIENT.md` 9.1 | a stage run writes N consecutive 1920×1080 pictures and a WAV whose traced onsets fall in the frames that show them | none | |
| P2 | **The effects' bench**: `--crowd-fx`, `fx_tris=`, pairs in `check-look.sh`; today's numbers (rings, shadows, an area) | `main.rs`, `avatars.rs`, `fx.rs`, `app/report.rs`, `scripts/check-look.sh`, `budgets.toml`, LOOK.md 8 | the gate prints the median cost of 5 pairs on `--software`, gates it on `--gate-fps` | `[look] max_fx_draw_ms` (new) | J: the line's value |
| P3 | **One strike moment**: the one rule (`client.rs:802`), the own swing at `active_from`, the own bolt once, the own bolt's impact at its drawn end; the strike test of 8 | `crates/gm-net/src/client.rs`, `crates/gm-client/src/sound/{cues,mod}.rs`, `app/online.rs` (`hear`), a test module; SOUND.md 3 | the strike test at every band, rate and frame rate; the cue tests updated (the own swing's test, `cues.rs:765-874`, expects it at `active_from`); `check-sound.sh` counts within today's ranges | none | A: the rule |
| P3b | **The blow that is not the first step**: `script_anim`, `swing_of`, `Act::of` take the script's first melee arc | `crates/gm-core/src/sim/zone.rs`, `app/view.rs`, `gm-model/src/anim.rs`, their tests | the charge's stance is `DASH` then `SWING`; its wedge, slash and blow clip; `test_content` mirror unchanged | none | A (a zone-side stance change, no wire change) |
| P4 | **Confirmation at the drawn blow**: `Hit`, `Healed`, `Moment` stamped with the newest snapshot tick on arrival and shown when the render tick reaches it; one spark a blow; a flash on every struck body; block and parry marks; a miss event | `app/online.rs`, `fx.rs`, `app/hud_view/state.rs`, tests in `fx.rs` | a `Hit` arriving 6 ticks early is shown within a frame of the drawn strike; one spark per blow | none | A or J: the own melee contact predicted or confirmed |
| P5a | **The patches move to `gm-model`** unchanged (types, table, render, fingerprint) | `crates/gm-model/src/sound.rs` (new), `crates/gm-client/src/sound/synth.rs` (thin) | the twenty pinned hashes unchanged; browser hash equals native | none | |
| P5b | **Sound sets as content**: `assets/content/sounds.toml` (a key → each beat's patch, pitch, gain, layer), the `sound` key read, the acting ability carried into the cues, check of both, the manifest's entry | `gm-content/src/{lib,looks}.rs` + `sounds.rs`, `gm-tools/src/content.rs`, `gm-model/src/manifest.rs`, `gm-client/src/sound/{cues,mod}.rs`, `assets/content/sounds.toml`, CONTENT.md 3 and 5, SOUND.md 2 and 3 | content check refuses an unknown set or patch; a cue test hears the acted ability's set; `check-sound.sh` both builds | `[content] max_bundle_bytes` (the manifest: 1,242,436 of 1,441,792, `budgets.toml:152-153`) | A: manifest format 10, content VERSION |
| P6 | **The new cues**: hit by kind, block, heal, status on and off, miss, knockdown, reload, gunshot, own dash, own instant buff; the strike and the wind-up as two beats; the sound reads P4's queue | `sound/{cues,mod}.rs`, `app/online.rs`, tests | one cue test per rule on scripted streams and messages; `check-sound.sh`: nothing dropped, new counts reported | `[sound]` cues a frame (8) | A: SOUND.md 1.3's wording |
| P7a | **Patches for the first kit** (its kinds and events, A2's timbres) | `gm-model/src/sound.rs`, SOUND.md 2, 11 | bounds, pinned hashes, memory test; the kit's WAV listened to | `[sound] max_patch_bytes`: 869,092 bytes free | J only if more is needed |
| P8 | **Effect recipes as content**: `fx.toml`, the `fx` key, the manifest's `FxEntry`, the interpreter over the primitives; cast glow at the hands (the hands' places from the pose, `avatars.rs:656-675`), release, travel, impact; everybody's bolts and areas in their element | `gm-content` (`fx.rs` new), `gm-tools/src/content.rs`, `gm-model/src/manifest.rs`, `gm-client/src/{fx,avatars}.rs`, `app/online.rs`, LOOK.md 13, CONTENT.md 3 | fx tests per beat (geometry within its reach, ages); check refuses unknown keys; P1 bursts; P2's cost under the line | `[look] max_fx_draw_ms` | |
| P9 | **Telegraphs** in the true shape (4.4), the landed area in its true shape | `fx.rs`, `app/view.rs` (`area_of` beside `swing_of`), `app/online.rs`, tests | the four cones' triangles inside their wedge; `quake` fills over 1,300 ms; bursts | `[look]` | A: Classic targets of others |
| P10 | **Hit-stop and flinch**, presentation only (6.2) | `avatars.rs`, `gm-model/src/anim.rs`, `app/online.rs` (view model), `anims.toml`, VOCABULARY.md 5.1, MODELS.md 9.1 | the held pose does not advance; the mover is bit-identical with holds on and off; bursts | `[art]` characters (flinch clips, a few KB) | |
| P11 | **The camera impulse** and its setting (6.3) | `app/mod.rs`, `app/online.rs`, `settings.rs`, `menu/pages.rs`, `assets/words/en.toml` (+ `gm-words`), CLIENT.md 8 | the frames' aim unchanged with it on; the setting round-trips; the screens gate sees the box | none | A: what "heavy" is; J: on by default? |
| P12 | **Status marks** (7): icons on the plates, marks on the body for controls and harm over time, the three events | `app/online.rs` (`Tag`), `app/hud_view/world.rs`, `fx.rs`, `avatars.rs`, tests | a mark for every bit; captures of the seventeen | `[look] max_hud_ms` 0.15 | |
| P13 | **Clips for the standard**: judge 5.5's clips; flinches, the cast held, the get-up, the guard broken; the first kit's ability rows | `anims.toml`, `assets/content/anims/*.gmk`, `assets/built/content`, `assets/content/VERSION`, MODELS.md 9.1 | the clip tests (stretch, bind pose, head band, ground); `content check --built`; captures | `[art]` phone's characters' share (~196 KB left) | J if over |
| P14 | **The first kit to the standard**: its rows' `sound` and `fx`, its own patches, recipes and clips; its reel in its styles | the content tables; what the kit needs | the reel and the WAV judged by Josip (PLAN.md 11.6); every gate | as above | J: the verdict |
| P15+ | the other kits in A2's order, the staff's elements, the creatures; a browser capture of each kit (`stage.sh web`) | | | | |

Wire packages, only if Josip takes them (3.3): W1 `Hit` with the ability and the tick, W2 the
pack's ability id in projectile and area spawn info, W3 `acting` with `DASH`. Each is a
protocol bump the orchestrator numbers.

**Order for the first proof**: C1 → P1 and P2 (different files, side by side) → P3 (+P3b
if the kit has a charge) → P4 → P5a → P5b → P7a → P6 → P8 → P9 (if the kit has areas or
cones) → P10 → P11 → P12 (the kit's statuses) → P13 (the kit's clips) → P14. P1 comes early
so that every later package is judged on pictures and a WAV, and the "before" is on record.

### 10.3 The reel, and its limit

What exists can make it without new code but for P1's burst: a stage slot (`scripts/dev/stage.sh
up --slot S`, then `run --slot S --script kit.ui --out DIR -- --sound-dump DIR/kit.wav`;
BUILDING.md 799-895) gives 1920×1080 pictures from the client's own surface (CLIENT.md 9.1),
on Lavapipe, in real time: **9 to 12 frames a second under load** (BUILDING.md 882-887), so a
150 ms wind-up is one or two frames apart and the WAV's onsets are quantised to ~100 ms. That
is enough to show the beats as stills. A frame-by-frame reel of the strike moment needs a
fixed clock, which only an offline run has: a later package could run the kit against a
dummy on `gm-core`'s own zone inside the client, or render a recorded fight through the
replay viewer at a fixed step (it advances by `frame_dt × speed`, `playback.rs:123-125`; but
replays record no `acting` and are silent today, PROTOCOL.md 21, SOUND.md 6). Neither is
needed for the first proof.

### 10.4 The first kit, from the machinery's side

A2 recommends the body. From here: a **blade kit** (the Soldier's sword chain, the
pommel or the shield's bash, Illusion Slash, Break Armor, Overhead, Shield Wall) needs P1-P7
(not P3b), P8 only for Illusion Slash's bolt, P10-P13, and no telegraph: the most of the
blow half of the standard for the least new machinery. A **caster kit** (the Sorceress: firebolt, flame burst, fireball, seal of
silence, haste) needs everything including P8-P9, and shows the spell half. The Brute's
kit contains the charge (P3b).

---

## 11. Decisions for Josip

1. The standard itself, and whether it is a new document (`docs/FEEL.md`).
2. What "a sound of its own" means: families by kind with per-ability pitch, gain and
   layers (fits 2 MiB) against a patch per ability (≈ 5 MB: does not fit).
3. If more sound memory is wanted: raise `[sound] max_patch_bytes`, or render the loops at
   11,025 Hz (SOUND.md 1.5's 22,050 Hz), or store `i16` natively.
4. A new budget line `[look] max_fx_draw_ms` (P2 measures what to put in it).
5. Bytes on the wire, each optional (3.3): W1 the ability and the tick on `Hit`, W2 the
   pack's ability on bolts and areas, W3 `acting` with a dash; and with W1 the wording of
   SOUND.md 1.3.
6. The own melee contact: shown at the drawn strike by the client's own test (instant, now
   and then wrong) or on the zone's word (a round trip late).
7. The camera impulse on or off by default.
8. Any clip that pushes the phone's characters' share past its line.

## 12. Open questions for the architect

1. The one rule for a sample's discrete state: at its own tick (recommended: the strike
   moment is then the server's tick for all three; every stance is shown up to half an
   interval later than today) or at the midpoint with the sound made to follow.
2. Sound sets and effect recipes as content tables, the patches as code moved to
   `gm-model` (recommended), or patches as data too (a SOUND.md 1.2 change).
3. One manifest bump for both P5b and P8, or two.
4. What "heavy" is for the impulse and the flinch: the row's `heavy` (7 rows), a 40 ms
   hit-stop (7 rows, a different seven), a share of the target's health, or a look key.
5. Status marks: plates, body, tint, which for which; Shock, Cleanse, Dispel as events.
6. Others' Classic-mode targeted areas: a telegraph along the facing, or none until the
   area spawns.
7. The charge's stance (P3b) is a zone-side change of what `anim` says: acceptable without
   a protocol bump?
8. Whether a per-voice filter is wanted (native mixer lines, browser `BiquadFilterNode`
   bytes) or pitch and layers suffice.
9. First Person's cast: a glow at the view model's tip, a tint at the frame's foot, or both.
10. Whether a fixed-clock offline kit stage is worth a later package for frame-by-frame
    reels (10.3).

## 13. What surprised me, and what the brief had wrong

- The strike moment breaks in seven places (section 9), and nothing tests it; the most
  audible is the own swing heard a whole wind-up early.
- A stranger's hit, a block, a heal and the own parries are all on the wire already
  (`Hit` to everyone since v32, `absorbed`, `Healed`, `Moment`); SOUND.md 6 and 9 still say
  they are not. `Moment` is sent and the client throws it away.
- "The ability in use is on every snapshot" holds only for a script's stances; a stranger's
  bolt or area names an index into a kit nobody else has.
- Three of the twenty statuses cannot be marks: Cleanse and Dispel are never stored,
  Shock lasts a tick.
- The `sound` key is wired through to the bundle and stops there; no row uses it.
- Others' sparks and numbers appear about a render delay before the blow that causes them.
- A gunshot sounds like a spell; the own bolt is heard twice.
- The libraries hold a get-up, a guard break, a heavy flinch, a cast held and a pistol
  reload that nobody has judged; HANDOVER 2.2 lists two of these beats as missing.
- Effects are thousands of triangles in a crowd (aspect rings and shadows), against
  LOOK.md 13.6's "a few hundred", and were never measured.
- The cones are drawn five to six times their angle (a full circle for 60-70°), centred on
  the caster.
- SOUND.md 1.1's browser headroom (71,334 bytes) is stale since the 3 MiB cap.
- LOOK.md 6.4's "a kick on a launch or a swing": the code kicks on a launch only.

---

## Appendix: the numbers' sources

- Ability table: `abilities.toml` parsed by `abilities_table.py` (scratchpad
  `scratch/`): 97 rows;
  first verbs 34/28/22/6/4/3; damage types by ability slash 18, blunt 21, pierce 15, fire 4,
  water 4, grass 6, electric 4, ground 4, air 3; shapes cylinder 16, sphere 3, cone 4;
  `hit_stop_ms` 30 × 28, 40 × 7; no `sound` key; slots primary 40, active 33, secondary 15,
  extra 6, guard 3.
- Library clips: `glb_anims.py` over `UAL1_Standard.glb` and `UAL2_Standard.glb` in
  `cache/art/quaternius-ual*/unpacked/`: 43 animations each.
- Patch lengths and bytes: the parts' attack + hold + decay in `synth.rs:206-414`, × 22,050
  Hz, rounded as `render` rounds, × 4 bytes; loops 4 s less the folded tenth.
- Triangle counts: the loops in `fx.rs` (a segment every 7.5°, `SEGMENT_DEG`, `fx.rs:32`).
- Tick roundings: `TickRate::ms_to_ticks` (`tick.rs:43-45`) at 64 and 20 Hz.
- Sizes on the wire: `bits.rs:71-82` for a uvar; PROTOCOL.md 1286 for `Moment`; bitcode's
  size of a `Hit` is an estimate.
- Nothing was measured; the machine's load while reading was 2.17 (uptime at 14:44).
