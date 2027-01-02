# Custom models

Status: v1, implemented in Phase 6 (2026-10-01). The contract for player-uploaded avatar models: what a creator
uploads, what the hub checks, stores and serves, what a client caches and draws, and how a model
is moderated and taken down. PLAN.md 2.6 (asset budgets), 2.9 (streaming), 7 (legal) and 11.4
(data model) are binding. `gm-model`, `gm-ingest`, `gm-hub::models` and the client's model cache
implement this document; when they disagree, the document wins. Section 13 holds the proposed
numbers the director has not confirmed and the review log.

## 1. Principles

1. **Cosmetic only.** A model never touches the simulation. Hitbox, hull, speed and reach come
   from the archetype frame (VOCABULARY.md 3); one database flag swaps any avatar for the
   frame's mannequin with identical stats (PLAN.md 7).
2. **Readability survives customisation** (PLAN.md 3.2, MATRIX.md 1). Frame = silhouette: a
   model is uploaded *for one frame* and must fill that frame's envelope. Stance = the game's
   shared animations: an upload carries none, so nobody can hide a windup. Aspect = the aura,
   drawn by the client whatever the model is.
3. **The server recompresses.** A client only ever loads bytes our own pipeline wrote. Uploads
   are parsed in a sandboxed worker process, never inside the hub and never on a client.
4. **Content-addressed.** A model is named by the SHA-256 of its ingested bytes. The cache key,
   the integrity check and the takedown handle are the same 32 bytes.
5. **Never wait for art.** An entity is drawn the tick it appears, as its frame's mannequin
   (one grey; tinted by armour class until 2026-10-17). The model swaps in when it is ready; if it never is (refused, taken
   down, unreachable), the mannequin stays.
6. **Measured.** Every number here is a budget in `budgets.toml` or a measurement in
   PLAN.md 11.10.

## 2. The standard rig

Model space is the game's: **+X forward, +Y left, +Z up**, origin on the ground between the
feet, world units (32 u = 1 m). A model stands in T-pose: arms along ±Y, legs along −Z.

54 bones, fixed indices, fixed parents: the body's 24, and since 2026-12-27 the fingers' 30
(below the table; what shapes them is 9.2):

| # | Bone | Parent | # | Bone | Parent |
|---|---|---|---|---|---|
| 0 | `hips` | — | 12 | `hand_r` | `forearm_r` |
| 1 | `spine` | `hips` | 13 | `thigh_l` | `hips` |
| 2 | `chest` | `spine` | 14 | `shin_l` | `thigh_l` |
| 3 | `neck` | `chest` | 15 | `foot_l` | `shin_l` |
| 4 | `head` | `neck` | 16 | `toe_l` | `foot_l` |
| 5 | `clavicle_l` | `chest` | 17 | `thigh_r` | `hips` |
| 6 | `upper_arm_l` | `clavicle_l` | 18 | `shin_r` | `thigh_r` |
| 7 | `forearm_l` | `upper_arm_l` | 19 | `foot_r` | `shin_r` |
| 8 | `hand_l` | `forearm_l` | 20 | `toe_r` | `foot_r` |
| 9 | `clavicle_r` | `chest` | 21 | `prop_r` | `hand_r` |
| 10 | `upper_arm_r` | `clavicle_r` | 22 | `prop_l` | `hand_l` |
| 11 | `forearm_r` | `upper_arm_r` | 23 | `prop_back` | `chest` |

**The fingers** (2026-12-27): 24 to 38 are the left hand's, 39 to 53 the right's, in each
`thumb`, `index`, `middle`, `ring`, `pinky`, and of each three joints from the knuckle out,
named `thumb_01_l` to `pinky_03_r`; the first hangs from the hand, each next from the one
before. *Why all five, and three joints:* the grip's axis (LOOK.md 6.3) lies 26° across the
line of the knuckles, so across the haft the little finger's knuckle is 2.6 cm from its
middle and the middle finger's over 5 (measured on the packs' man): fingers that move as one
cannot all end on it, and with two joints the last bone of a finger is 7 cm of straight stick.
The price is 1,920 bytes of matrices a body a frame; a vertex costs what it did.

**Required**: `hips`, `spine`, `chest`, `head`, both `upper_arm`, `forearm`, `thigh` and `shin`.
The rest are optional; a missing optional bone behaves as its parent (a player's upload
without fingers keeps the hands it was modelled with; every body of ours has them all, a test
and the pipeline see to it). `prop_*` are attachment
points that follow their parent today: `prop_r` and `prop_l` the hands' (LOOK.md 6.3, 6.5),
`prop_back` the sheathed weapon's, behind the chest (LOOK.md 6.7).

A bone is its **pivot** (the joint's rest position in model space) and nothing else. Animation
is a model-space rotation per bone about its pivot, composed down the hierarchy:
`D(bone) = D(parent) · T(pivot) · R(bone) · T(−pivot)`, and `D` is the skinning matrix. Joint
axes and exporter conventions therefore do not exist for us: only joint positions do. The
shared animation set (section 9) is authored against this T-pose and drives every model and
every mannequin alike.

## 3. What a creator uploads

- One **glTF 2.0 binary** (`.glb`), self-contained (buffers in the BIN chunk, images in buffer
  views), at most **8 MiB**, with exactly one skin.
- glTF conventions: metres, +Y up, facing +Z. Ingestion converts to model space
  (`x ← z`, `y ← x`, `z ← y`, × 32).
- Joints are matched to the standard rig **by name** (case-insensitive, any non-alphanumeric
  run reads as `_`, so Blender's `upper_arm.L` matches). `gm-tools model template --frame F`
  writes a `.glb` of the frame's mannequin on the rig, to start from.
- Geometry: triangles (lists, strips or fans), with `POSITION`, `TEXCOORD_0`, `JOINTS_0` and
  `WEIGHTS_0`; `NORMAL` is computed when absent.
- One base-colour texture (PNG or JPEG, at most 4096 × 4096) shared by every primitive: one
  atlas, one draw call. `alphaMode` `MASK` or `BLEND` becomes a 1-bit cutout at the cutoff;
  `doubleSided` is honoured.

**Stripped, silently**: animations, morph targets, cameras, lights, extras, extensions, every
texture but base colour, vertex colours, further UV and joint sets, and every joint that is not
a standard bone (its weights go to its nearest standard ancestor).

**The pose** is the one the file was exported in, and it must be the T-pose: every limb (upper
arm, forearm, thigh, shin) within **15°** of its T-pose direction, the body upright (hips to
chest and chest to head within **30°** of +Z), left bones on the +Y side. Anything else is
refused with the bone and the angle named.

## 4. Validation

Every check runs; the answer lists every violation at once. `(r, h)` is the frame's hitbox
capsule (colossus 18 × 60, striker 14 × 56, caster 13 × 56, infiltrator 12 × 52).

| Check | Limit | Why |
|---|---|---|
| Triangles after merging, without degenerates | ≤ 9,000 (3,500 until 2026-12-23, section 11) | PLAN.md 2.6 |
| Bones in the ingested model | ≤ 24 by construction (budget 32) | PLAN.md 2.6 |
| Joints in the source skin | ≤ 128 | sanity; they are folded |
| Texture after resampling | each axis a power of two, 64..=1024 | PLAN.md 2.6 |
| Ingested bytes | ≤ 1,572,864 | PLAN.md 2.6 |
| UVs | inside [0, 1] (±0.01, clamped) | one atlas, no tiling |
| Body height: the `head` pivot | within ±8% of the frame mannequin's | frame = silhouette |
| Highest vertex (hair, hats, horns) | 0.90 h ..= 1.15 h | frame = silhouette |
| Box: every vertex | \|x\| ≤ 2.5 r, \|y\| ≤ 0.70 h, −0.05 h ≤ z | no screen-filling avatars |
| Coverage, front and side | 50% ..= 150% of the frame mannequin's | no invisible avatars, no impersonating a bigger frame |
| Required bones, hierarchy, pose | sections 2 and 3 | the shared animations must fit |

**Coverage** is the fairness rule. The T-pose mesh is rasterised orthographically at two pixels
per unit from the front and the back (along X) and from both sides (along Y), culled the way
the game draws it and with the texture's cutout applied; of each pair the smaller counts, so a
model that is only there from one side is not there. Only pixels inside the hitbox rectangle
(`2r × h`) count: an avatar must be visible where it can be hit. Front and side must each cover
at least half of what the frame's mannequin covers there, and at most one and a half times as
much: bulk is how a colossus reads against an infiltrator. The
bands of neighbouring frames still touch, because the frame table itself puts a striker and a
caster one unit apart; what the rule guarantees is that no frame can dress as the far one.

**2026-10-15, the reader's shape.** `gm_ingest::source::read_kind` reads in stages, each a
function: `parse` (the file and its node graph), `read_rig` (the skin, the bones matched by
name, the hierarchy checked, the inverse binds, every joint folded onto a standard bone),
`Reading::read_geometry` (every primitive: its material, its attributes bounds-checked,
its vertices bound and moved to model space, its triangles whatever the topology), `check`
(one atlas or swatches, no violation left), `atlas`, `pivots`, `compact`. The committed
content bundle is reproduced byte for byte by the staged reader (`gm-tools content check
--built`).

## 5. The ingested model (`.gmm`)

What the hub stores, what clients fetch, hash and cache. Little-endian.

```
magic "GMM1" | flags u16 (bit 0 cutout, bit 1 two-sided, bit 5 fingers) | frame u8 | texture format u8 (1 = BC1 sRGB, 2 = ETC2 RGB8 sRGB)
raw_len u32                      length of the payload after inflation
base    32 B                     ETC2 only (5.2): the id of the BC1 file this is the variant of
payload                          one zlib stream to the end of the file:
  scale        3 × f32           position = i16 / 32767 × scale
  average      4 × u8            mean opaque texel (sRGB): the colour of the stand-in
  bone_mask    u32               a bit per standard bone of the body present
  pivots       24 × 3 × f32      rest position per bone (an absent bone holds its parent's)
  fingers      u32, 30 × 3 × f32 only with flag bit 5: the same of the fingers' bones (2)
  vertex_count u32, index_count u32, tex_w u16, tex_h u16, mip_count u8, 3 zero bytes
  vertices     24 B each: position i16 × 3 + 0, normal i8 × 3 + 0, uv u16 × 2 (unorm),
               joints u8 × 4 (standard bone indices), weights u8 × 4 (sum 255)
  indices      u16 each, a multiple of 3
  texture      4×4 blocks in the texture format (8 bytes each way), largest mip first,
               down to the level whose smaller side is 4
```

**Fingers** (2026-12-27) are flag bit 5 (`FLAG_FINGERS`) and 364 bytes before compression, in
the files of what has them: the bodies, and an overlay that has sleeves to the fingertips. A
helm, a prop, a scenery model, the dummy and an upload without fingers are to the byte the
files they were. (The ingestion leaves out a hand's finger bones that move no vertex: a helm's
source carries the whole skeleton.) A client of before that day refuses the bit, as any flag it
does not know.

**A cutout's levels** (2026-12-25, the valley's trees, CONTENT.md 14.6d). The largest level's
one-bit alpha is the cutoff's; every level below is made in linear light with each texel's
cover carried along (the share of it that is opaque), and **every 4 × 4 block of every level
has as many opaque texels as its cover adds up to**, rounded to a texel, the remainder carried
to the next block in reading order: so each level is as opaque as the picture, in each block
and in all. In a block the most covered texels go first; of equal cover, those whose eight
neighbours are more covered (a leaf grows from its middle, not into stray dots); then the
first. The opaque texels keep the colour of their opaque part, so a cut edge does not darken.
Until that day a texel was opaque where at least half of it was: a leaf picture is a quarter
leaf (23 to 29 % in the nature kit), so from the level where a picture is a few texels across,
a tree's cards emptied and at 300 m a tree was its branches; measured in the game, a
broad-leaved tree's far crown covered 2.5 to 3.4 times the pixels of the tree at 300 m, and
0.9 to 1.4 times with this rule (the package's log). Rejected: that half rule; **one threshold
a level** that keeps the level's share, the decision as first written down, built and looked
at beside this rule: where a card is a pixel or two (300 and 600 m) its texels are the last
level's, a single block, and the two give the same pixels, but at 150 m a broad-leaved tree
keeps 6 to 11 % fewer of them, because a scenery atlas is half opaque bark, which holds a
level's share while its leaf half empties: at the level where a 256 atlas is 8 texels across,
the leaves' 22.6 % fell to the half rule's 12.5 under one threshold and keep 21.9 under the
blocks; an ordered dither of the cover (stray dots); coverage from the GPU's multisampling
(the renderer draws without it). A cloth patch keeps the half rule (5.1): where it is not
cloth the body shows, not the sky, so nothing thins.

**Scenery** (2026-12-23, CONTENT.md 14) is the container with flag bit 4 set
(`FLAG_SCENERY`): a thing that stands in a map. Rigid as a prop is (the frame byte 255,
`bone_mask` 1, zero pivots, every vertex on bone 0) and never a prop or an overlay as well;
its numbers are its own (3,000 triangles and 512² are the most the reader admits, the hero
class; the ingestion holds a model to its row's class, 1,500 and 256² unless marked;
196,608 bytes a file) and it may fill the format's cube where a prop stays within 96 u of
its grip. It is not uploaded and the hub never stores one: the files are official art under
`assets/built/content/world/scenery/`.

**An overlay** (2026-10-13, CONTENT.md 3.3) is a body's container with flag bit 3 set
(`FLAG_OVERLAY`): a frame, the rig, pivots, skinned vertices as a body's, within an
overlay's budgets (2,500 triangles, 512², 262,144 bytes); never a prop as well. A reader
that wants a body refuses it, and a client draws it only over a body of its frame.

### 5.2 The ETC2 variant (2026-10-15)

BC1 is what every desktop GPU samples and what the model's id is the hash of. Nearly no
phone samples it: on WebGPU, BC is an optional feature that Android never has and iPhones
had only from the A15; on WebGL2 the S3TC extension is on about a quarter of Android and
iOS browsers, while ETC2 is on 99.97 % of Android (web3dsurvey, October 2026). A client
without BC decoded the BC1 chain on the CPU and held a 1024² atlas as 4 MB of RGBA8 (the
largest level dropped, 1 MB), eight times the chain, which the plan's "entry-level
Android" could not carry a crowd of. Since 2026-10-15 the ingestion encodes the same
resampled, mipped levels a second time as **ETC2 RGB8** (`gm_model::etc`, our own
encoder, ETC1 individual and differential plus the T and H modes, checked against
Ericsson's reference decoder) and writes the **variant** beside the model: the same
container with texture format 2, the same geometry, rig and atlas size, and in its header
the id of the BC1 file it was made from. The variant is never a model of its own: it has no
row at the hub, it is not what a character's `model` names, and a client asks for it by the
model's id (`ModelGet { .. format }`, 6.2; the bundle's manifest names the variant's hash
beside the model's, CONTENT.md 4) and accepts it when its header names that id as its base
(`gm_model::format::stands_for`); a cached file is judged the same way, so a cache holds
whichever file stood for the id when it was fetched. The hub verifies a variant the worker
returned before storing it (`report::verify_variant`: the strict reader, the canonical
encoding, the format, the base, the same model but for its atlas; its texels are the
worker's encoding of the same image and are not compared) and serves the BC1 file where a
model has none. A **cutout** model has no variant: ETC2 RGB8 carries no alpha, the
punch-through and EAC modes are not written, and a GPU without BC decodes such a model's
BC1 chain as before; the alternative, an alpha side channel for the few cutouts, was not
worth a second stream in every reader. Icons, previews and the cloth patches (5.1) stay
BC1: the rasteriser samples BC1, and a patch's blocks are decoded to texels when they are
laid into a body's atlas in either format (`patch::composite_in`), so one patch file
dresses a body however its atlas is held.

### 5.1 The cloth patch (`.gmp`, 2026-10-15)

A piece of armour that stays inside the body's silhouette (the ranger's jerkin, its
trousers; CONTENT.md 3.3, LOOK.md 6.6) is not a mesh of its own but **pixels on the
official avatar's own atlas**, the way World of Warcraft dressed a character in 2004 and
GoldSrc swapped a skin: the file holds, per mip level of that atlas, only the 4 × 4 BC1
blocks the cloth touches, with the one-bit alpha saying which texels are cloth (a texel of a
coarser level is cloth where at least half of it is: a model's cutout rule, 5, is not a
patch's). A client
lays them over the body's blocks (`gm_model::patch::composite`: a block the cloth fills
whole is copied, a block it fills in part is decoded, the cloth's texels put over the
skin's and encoded again with a range fit) and draws the dressed body with that one
texture, one draw call. Little-endian:

```
magic "GMP1" | flags u16 (0) | frame u8 | texture format u8 (1 = BC1 sRGB) | raw_len u32
payload, one zlib stream:
  body         u8 length, then the official avatar's key it was baked for (`AvatarEntry.key`)
  tex_w u16, tex_h u16, mip_count u8, 3 zero bytes      the body's atlas: the patch is in its texel space
  per level, largest first:
    count u32
    gaps         count × u32: the first block's index, then each index less the one before
    blocks       count × 8 B of BC1
```

The reader checks the key, the sides, the level count against the sides, every index
below its level's block count and strictly rising, inflation bounded; the file is at most
393,216 bytes. A patch is baked for **one body** and applies to no other: a client lays it
only over the avatar whose key it names; a player's own model (MODELS.md 3) of that frame
wears it unseen, armour class being carried by the gait and the ring (9), not the cloth.

**A prop** (Phase 14, CONTENT.md 4) is the same container with flag bit 2 set
(`FLAG_PROP`), `frame` 255, `bone_mask` 1, zero pivots, every vertex on bone 0 with weight
255, at most 1,500 triangles, a 256² texture and 131,072 bytes, and no vertex further than
96 units from the origin (the grip). The reader accepts the combination whole or refuses
the file; the hub's verification of an upload, which wants a frame, refuses a prop.

The **model id** is the SHA-256 of the whole file. Ingestion is deterministic: the same upload
for the same frame gives the same bytes and the same id, on every machine since Phase 14
(the sRGB curves of the encoder use `gm_model::det::pow`, not the platform's `powf`). A reader checks everything (magic,
format, lengths against the counts, counts against the budgets, every index below the vertex
count, every joint in the mask, weights summing to 255, inflation bounded by `raw_len` and by
2 MiB) and refuses the file otherwise.

**Why not `.glb` with KTX2/Basis** (PLAN.md 2.9 as first written, **[CORRECTED]**): measured
2026-10-01 with the workspace's release profile, parsing glTF in the client costs **+370 KB**
and the Basis transcoder **+990 KB** (and a C++ toolchain for every target), against **+30 KB**
for this container with inflate and SHA-256. The client has 1.94 MiB left under its 10 MiB cap.
BC1 is what the budget of PLAN.md 2.6 already assumes (a 1024² atlas with mips is 0.70 MB of
VRAM; uncompressed it is 5.6 MB), every desktop GPU since 2008 samples it natively, and a
client without BC support decodes it to RGBA in forty lines. glTF stays the *upload* format,
where the interoperability matters. Mobile GPUs want ETC2 or ASTC: the hub keeps every source
upload, so a second variant is a re-run of ingestion in Phase 8, not a re-upload.

## 6. The hub

### 6.1 Storage

Blobs live in a content-addressed directory (`--models-dir`; an S3-compatible store behind the
same three operations at deployment): `<id>.gmm`, `<id>.png` (the preview) and
`src/<sha256 of the upload>.glb`. Rows live in Postgres:

```
models        (hash bytea pk, frame, status, bytes, triangles, vertices, tex_w, tex_h,
               source_hash, source_bytes, uploaded_by → accounts, uploaded,
               decided_by → accounts, decided, reason_code, reason)
status:       pending | active | rejected | takedown
model_holders (hash → models, account_id → accounts, tos_version, added)     pk (hash, account)
model_events  (id, at, model, actor → accounts, event, detail)                never deleted
characters.model  bytea → models(hash)            what the character wears, or null
accounts      + moderator bool, upload_strikes smallint, model_slots smallint default 4
```

A model belongs to everyone who uploaded it (`model_holders`): two players uploading the same
file hold the same id (the insert is `on conflict do nothing`; the second uploader becomes a
holder). Status is a property of the **upload** (`source_hash`), not of a holder and not of a
frame: every model ingested from the same file shares one status, and a decision on one is a
decision on all of them. Whatever adds a frame to an upload or decides its status first takes
the upload's lock (a transaction-scoped advisory lock on the upload's hash), so a frame that
arrives during a decision is either part of it or waits for it.

### 6.2 Requests (HUB.md 3 framing; a request that carries bytes writes them raw on the same
stream after its framed message, and so does an answer)

```
ModelUpload { session, frame, tos_version, len }  + len bytes  → ModelAccepted { model, status } | Err(Invalid(report))
ModelList   { session }                                        → Models(Vec<ModelSummary>)
ModelDrop   { session, model }                                 → Ok       (give up holding it)
SetModel    { session, character, model: Option<ModelId> }     → Ok       (offline characters only)
ModelGet    { session, model, format }                         → Blob { len } + len bytes (the variant in `format` when stored, 5.2; the BC1 file otherwise)
Mod         { session, op }                                    moderators only (section 10)
```

`ModelUpload` is accepted when the account has `upload_privileges`, has certified the current
terms (`tos_version`, section 10), holds fewer than `model_slots` models, has fewer than **3**
pending, has fewer than **3 strikes** (section 10), and is within **10 uploads per hour**; `len`
is checked against 8 MiB before a byte of the body is read. An account uploads **one file at a
time**, at most **8** uploads are in the hub's memory at once (the ninth is answered `Busy`),
and the body must arrive within 10 s plus its length at 64 KiB/s (138 s for 8 MiB). An upload whose SHA-256 the hub
already knows for that frame skips ingestion: the caller becomes a holder of the existing
model, or is told why it was refused. `ModelDrop` also takes the model off every character of
the account that wears it, and is refused while one of them is in a zone (what is worn does
not change in the world, section 12). A `pending` model that nobody holds any more leaves the
queue and the store with its files (its uploader withdrew it; the uploaded file goes too unless
another frame of it remains), an `active` one stays for its other holders, and a `rejected` or
`takedown` row always stays (section 10, "never again").

Ingestion runs in a child process (`gm-ingest-worker`, a binary of gm-ingest beside the hub's since 2026-10-15; `--ingest-worker PATH` names another; it writes `model.gmm`, `model.etc.gmm` when the model has an ETC2 variant, 5.2, and `report.json` last), at most **2** at a time, each with a
30 s wall clock, a 20 s CPU limit and a 2 GiB address-space limit. A worker is taken only when
the whole body has arrived (a slow sender holds one of the eight places in memory, never a
worker); an upload waits up to 30 s for one and is then answered `Busy`, which does not count
against the hourly limit. A worker that crashes or times out refuses the upload and nothing
else: the hub never parses a glTF, a PNG or a JPEG itself. What a small file may ask for is
bounded inside the worker as well: 4,096 nodes, 200,000 vertices and 200,000 triangles over
all instances of all meshes, and the reader stops after 64 problems.

**The hub believes the bytes, not the worker.** The worker has parsed a hostile file and may
have been subverted by it, so its answer is treated as a second upload, in our own format: the
`.gmm` it hands back (a regular file, at most 1.5 MiB) is read with the strict reader of
section 5, must be the canonical encoding of what it decodes to (one model, one id), must be
for the requested frame, and passes the pose and envelope rules of section 4 again, in the hub,
from those bytes alone (`gm_ingest::verify`). The id, the facts in the database and the preview
a moderator judges are all computed by the hub from the stored bytes; the worker's report is
only the text shown to the uploader. A worker that says "accepted" and returns garbage, another
frame's model, a shrunken model or a link to another file refuses one upload and stores
nothing.

A new model is `active` at once when the uploader's `trust_tier` is **2 or more**, otherwise
`pending` until a moderator decides (or whatever its siblings from the same upload already
are). `SetModel` needs a model that is `active`, held by the account, and ingested for the
character's frame; it locks the model row, so it cannot interleave with a takedown.

`ModelGet` serves an `active` model to any session; a `pending` or `rejected` one to its
holders and to moderators; a `takedown` one to moderators only. Per session: 8 MiB/s with a
128 MiB burst.

The hub's endpoint uses QUIC's loss-based congestion control (Cubic), not the fixed 64 KiB
window of the zones (PROTOCOL.md 1): that window is right for a few KB/s of datagrams and
would cap a download at 640 KB/s on a 100 ms path.

### 6.3 What zones are told

`Claimed` carries `model: Option<ModelRef { id, frame }>`, present only while the model is
`active`. A model leaves `active` only by a takedown (a rejection applies to `pending` models,
which no zone was ever told about): the hub then sends `HubNotice::ModelRevoked { model }` to
every zone, after the transaction commits.

## 7. The zone

A zone never sees model bytes. It keeps each player's `ModelRef` and announces the id while the
player's current frame equals the model's (a respec to another frame shows the mannequin until
the player respecs back):

```
FromZone::Roster(Vec<PlayerEntry { id, name, team, model }>)  to a joiner: everyone here, one message
FromZone::PlayerInfo { id, name, team, model: Option<[u8; 32]> } a join, or a change of what is worn
FromZone::ModelRevoked([u8; 32])                    to everyone: forget it, delete it
```

Model ids ride on the reliable stream, never in snapshots: 32 bytes per first sight would not
fit a datagram with a hundred players in view. A zone remembers a revoked id for **60 s** and
strips it from anyone who joins meanwhile: a claim that raced the takedown cannot bring the
model back.

## 8. The client

**Lookup order**: GPU cache → disk cache → hub. Until a model is on the GPU its wearer is the
mannequin.

**The format fetched** (5.2, 2026-10-15): at start the client reads its adapter's features
and fetches BC1 where the GPU samples BC, the ETC2 variant where it samples ETC2 and not
BC (nearly every phone), and BC1 decoded on the CPU where it samples neither (software
Vulkan, some old desktops); `--texture-format auto|bc1|etc2|rgba` forces one path for the
fitting room and the gates. A chain the GPU samples goes up as it is; one it does not is
decoded on the CPU (BC1 or ETC2) without its largest level. The composite of a body and its
cloth patches (LOOK.md 6.6) is made in the format the body's chain came in, a block at a
time; the model cache counts GPU bytes for the format uploaded.

**Disk cache**: one directory (`--cache-dir`, default the platform's cache directory +
`gamengine/models`), one file per model named by its id in hex. A file is written to a
temporary name (with the process id, so two clients may share the directory) and renamed. On
every read the SHA-256 is recomputed; a file that does not match
its name is deleted and fetched again. The cache has a byte cap (`--cache-mb`, default **2,048**
desktop; 500 mobile, PLAN.md 2.9; never under 16 MiB). Room is made *before* a file is written:
files are deleted least recently used first (the file's modification time, touched on use)
until the new one fits, and insertions happen one at a time, so the directory is never larger
than the cap, temporary files included. (Two clients sharing one directory see each other's
writes by the directory's modification time; between them they can exceed the cap by the one
file each is writing at that moment.) The own
character's model is **pinned** and evicted last; guild avatars join the pin set when guilds
reach the client, and the pin set is bounded to half the cap, so it can never be the cache. The
cap holds at all times, including while more models are in view than fit: those stay drawn
from memory and are fetched again next session.

**GPU cache**: a hard cap (`--vram-mb`, default **256**). Models not drawn for the longest time
are unloaded first; when everything loaded is in view and the next model does not fit, it is
not loaded and its wearer stays a mannequin: nearest wearers win.

**Fetching**: at most **4** downloads at a time, nearest wearer first, each given 120 s. A
failed fetch is tried again after 2 s, then 4, doubling to 60 s, for as long as somebody in
view wears the model; a model nobody has worn for 240 frames is forgotten. A model the hub
refuses is not asked for again this session. Fetched bytes are hashed before anything parses
them. A model that does not fit under the GPU cap waits the same way.

**Without BC support** the texture is decoded to RGBA8 on the CPU and uploaded uncompressed,
without its largest mip (a quarter of the memory: 1.4 MB instead of 5.6 MB for a 1024² atlas).

**Revocation**: on `ModelRevoked` the model is dropped from the GPU cache, deleted from the
disk cache and never requested again this session, also when the takedown arrives while the
model is being downloaded (the file the download writes is deleted when it lands).

**In a browser** (Phase 8) there is no directory: the same cache logic runs over the Cache
API with the same rules (a byte cap of its own that holds at all times, room made before a
write, the own avatar last to go, the hash before the parser, a revoked model gone for the
session) and async fetches in place of the four threads; models are parsed on the main
thread, one a frame. `docs/WEB.md` 4 is the contract; measured there: 48 ceiling avatars
(18.3 MB at the ceiling of 3,500 triangles; 20.0 MB at today's, not measured there yet) under
a 16 MiB cap, never above it, 32–37 of them served from the cache on the next visit.

## 9. Drawing and animation

One draw call per character (PLAN.md 2.6): one vertex buffer, one index buffer, one texture,
and one block of a shared uniform buffer (54 skinning matrices, 24 until 2026-12-27, the position scale, a tint and
the light) selected by a dynamic offset. Alpha is a cutout, never a blend. Shading is the
texture times a half-lambert term times the ambient light of the place the character stands,
read from the map's lightmap under its feet.

The animation set is the game's: a function from the snapshot's `anim` state (VOCABULARY.md
14: idle, run, air, windup, swing, recover, dash, dead, guard, parry, cast, stagger and the
later ones) and time to 24 bone rotations, cross-faded over 120 ms on a state change. Every
state has a **procedural pose** (`gm_model::anim::pose`), which was all there was until
2026-12-23; since then a state is drawn from an **authored clip** where the bundle has one
(9.1), and the procedural pose is what a client without the clips, and a state without a
clip, draws. The contract is unchanged: the set is **shared**, an upload carries none.

### 9.1 Clips (2026-12-23)

**Why.** Seventeen poses cross-faded made every body stand like a doll and every blow "move
the arm a bit" (LOOK.md 13, review VIS-08, ARCH-09). The bodies are Quaternius' Universal
Base Characters, and the same author's CC0 *Universal Animation Library* is recorded on the
same skeleton.

**What a clip is.** Frames, thirty a second, of the 21 driven bones' rotations and the
body's offset, in exactly the terms of a pose (section 2): a rotation per bone in model axes
relative to the T-pose, about the bone's pivot, relative to its parent's posed frame. So a
clip drives any model on the rig and every mannequin, whatever its proportions; the offset
is stored in hips' heights and a body multiplies it by its own. The three prop bones follow
their hands, and a clip says nothing of fingers: a hand's shape is a layer over any clip (9.2).
There are no faces.

**Retargeting is exact** because of that: the library's bind pose is our T-pose (measured
0.00° apart), so for each frame and bone `G = W_pose · W_tpose⁻¹` (a global delta, read in
Blender), turned to our axes (`x ← z, y ← x, z ← y`), and `R(bone) = G(parent)⁻¹ · G(bone)`
with the parents of our rig (`pelvis → hips`, `spine_01 → spine`, `spine_03 → chest`,
`neck_01`, `Head`, the arms, `calf → shin`, `ball → toe`). `scripts/art/blender-clips.py`
reads `G`; `scripts/art/clips.py` does the rest and writes one file a clip,
`assets/content/anims/<key>.gmk`, which is committed (CI needs neither Blender nor the
library). A loop's **stride** is how far the library's root-motion twin carries the body in
one loop, in hips' heights.

**The files.** A clip's source file: `GMKC`, version `u8` 1, rate `u8`, frame count `u16`,
stride `f32`, then the frames. A frame is 132 bytes: 21 rotations of 6 bytes (smallest
three: the largest component dropped and made positive, the other three in 15 bits each of
±1/√2, the dropped one's index in the top bits of the first two words; under 0.01° of
error) and the offset as three `i16` of 1/8192 of a hips' height. The bundle's
`clips.gmk` (`gm_model::clips::ClipSet`, named with its hash in the manifest's `clips`,
manifest format 7; the set's own version is 3 since 2026-12-24, CH-11: a play may be a
look's own; it was 2 since CH-13):

```
magic "GMK1" | version u16 (3) | flags u16 (0) | raw_len u32
payload, one zlib stream:
  clip_count u16, play_count u16, hold_count u16, ability_count u16, look_count u16
  per clip:    key (u8 length + bytes), rate u8, loop u8, frames u16,
               strike u16, rest u16 (frames; 0xffff for none), stride f32,
               frames × 132 B
  per play:    state u8, hold u8 (255 any, 0 empty, 254 other, 1.. the holds of the
               table in its order), clip u16, speed u16, legs u16 (a clip; 0xffff none),
               ability u16 (an index into the abilities; 0xffff any), look u16 (an
               index into the looks; 0xffff anybody's), flags u8 (1 laid over the
               procedural pose, 2 carried on the move), 1 zero byte
  per hold:    hold u8, prop key (u8 length + bytes)
  per ability: key (u8 length + bytes)
  per look:    key (u8 length + bytes)
```

The reader checks every count and length against its bounds before it allocates, every
mark inside its clip, every play's clip, legs, ability and look, and refuses a set of
another version (the client then plays the procedural poses and says so once: a client of
before CH-11 does that with this bundle). The 32 clips of CH-13 are 1,315 frames, 173,580 bytes
raw, **81,899 bytes** as `clips.gmk` (the twelve of CH-12 were 45,903). With the three
at-ease clips of CH-11 the 35 are 1,556 frames and **92,223 bytes**. With the Sorceress's
five of 2026-12-24 (the staff's casts and the empty hand's flick) the 40 are 1,718 frames
and **99,981 bytes** (92,429 before them, with the play table of that day). With the
Soldier's sixteen of 2026-12-24 (his blows with sword and shield, the shield's moves, the
struck body's; `cut` keyed again) the 56 are 2,276 frames and **141,127 bytes**. With
the Elder's nine of 2026-12-25 (her casts with the wand and the book, her guard with it,
her idle with both) the 65 are 2,517 frames and **152,626 bytes**.

**What plays what** is data, `assets/content/anims.toml`: `[[clip]]` rows, `[[play]]` rows
and `[holds]`.

- **A hold** is a name and the props that are it: blade, dagger, heavy, hafted (2026-12-27), spear, staff, wand,
  bow, gun, shield, focus (the Elder's book, 2026-12-25). The names are the table's; the code knows only *empty*, *other* (a
  prop in no list) and *any*. A body's hold is its right hand's prop, or empty when the
  hand is empty or the weapon is sheathed. A guard and a parry go by the **left** hand's
  hold when it holds something (a shield's guard is the shield arm's), and so does a cast
  when that hold has rows for it (a shield's: the other hand casts, LOOK.md 6.8); a left hand's prop
  with no row of its own keeps the procedural shield arm (a focus's parry; its guard is
  `ward` since 2026-12-25).
- **A play row** names a state (`blow` stands for the three stances of a swing), a hold and
  a clip. The hold's own rows win over `any`. A row with `ability = "drill"` is that
  ability's own, whatever is held, and wins over both: the zone names the ability a body
  acts (`acting`), the client knows its key from the pack.
- **Of several rows** a stance could play, the animator takes the one whose clip's own
  wind-up (`strike`) is nearest the ability's, by ratio: a bolt that leaves in a fifth of a
  second plays the short `bolt`, a fireball the long `cast`.
- **`legs = "idle"`**: the hips, the legs and the body's offset are that other clip's,
  looped, and the row's own clip gives the body from the spine up, which keeps the lean
  and the turn it was authored with (`spine' = hips_legs⁻¹ · hips_clip · spine_clip`). This
  is how the library's crouched block is a guard that stands.
  (2026-12-28: it goes on through a blow's three parts and does not begin again at each; a
  clip with a `strike` is stretched over the ability's own times, as the row's own is.)
- **`over = true`**: what the clip has moved since its first frame is laid, bone by bone,
  over the stance's procedural pose. The library's hit is a third of a second; the
  procedural stagger reels for as long as the stagger lasts; together they flinch and reel.
- **`carry = true`**, on an idle row: the arms (clavicles to hands) keep that idle's pose
  while the body strides or is in the air. A two-hander stays in two hands and a crossbow
  stays levelled on the run; the stride's own torso and legs carry them. (No row has it
  since 2026-12-27; the player still reads it.)

**What a hand holds is not a row's business since 2026-12-27** (LOOK.md 6.3): a hold's
**stance** of `grips.toml` is laid over the arm that holds, whatever the legs play
(`Motion.held`, `gm_model::grip::carry`, in `Animator::target` before the fade), in the
stance's states (standing, striding, in the air, dashing; a gun's also while it is shot;
the hold's guard in the guard and the parry), unless the row played is a look's own or an
ability's. So the armed idles and the held
aim are gone (`idle_blade`, `idle_heavy`, `idle_spear`, `aim`, and their rows): a stride
that exists or comes later carries every hold. The second hand of what is held in two is
solved after the fade, on the pose that is drawn (EQUIPMENT.md 5.3). The set's file
carries the grips (`ClipSet.grips`, one row a prop in the order of `holds`; the set's
version is 4).

**What a clip is made of** is in its `[[clip]]` row too, for the pipeline
(`scripts/art/clips.py`, CONTENT.md 7.3): a `source` (a clip of a library, or several one
after the other), then, in this order, `cut` (one span in seconds, or several joined),
`mirror` (left and right exchanged: the library's jab is left-handed), `turn` (a bone
turned in its own frame in every frame), `pose` (keys on the rig: bones set outright at
times and eased between, written as the procedural poses are, `ry(-82) rx(90)`), `point`
(the right wrist turned, the same in every frame, so that at one moment what the hand
holds points forward, or where `to` says, turned about itself by `roll`) and `left_hand`
(the left arm's two bones solved so that the hand reaches a point on the prop in the right
hand, so many units along it from the grip, on the striker's skeleton: a two-hander held
in two hands, a bowstring drawn), and last `flip` (left and right exchanged after all of
it: a clip keyed on the right hand for what the left holds, the bow's draw). A prop lies
`across` the forearm (every haft, through the fist: LOOK.md 6.3) or `along` it (a gun's
bore, over the fist that holds its stock), and `point` and `left_hand` are told which.
(Since 2026-12-27 the second hand of a two-hander is solved on each body when it is drawn,
EQUIPMENT.md 5.3, which goes over what `left_hand` wrote for the striker's skeleton. And an ability's own row may hold what the right hand holds in both hands whatever the hold's states say, its `two`: Frost Breath's, the same day.) (2026-12-28: a blow's row may say `spin = true` (`play::SPIN`): over its active part the whole body is drawn turning once round, leftward and evenly. It is laid over the pose that is drawn and over nothing else: the zone's facing, the aim and the camera do not turn, and a body stopped in it comes back by the shorter way. The set's bytes keep their version: the flag is a free bit of the row's.) (2026-12-28: `through = [from, to]` on a clip: between those times the keys are passed on one smooth way and not stopped at, which each key does otherwise. A swing keyed in five places is one swing.) **What the free library has no clip for is keyed this way on
the library's idle**: the kick, the bow's draw and loose, the armed idles.

**The server owns the time** (`gm_model::anim::Animator::advance_motion`):

- **A blow.** The zone says `windup`, `swing`, `recover` from the ability's own ticks
  (`script_anim`) and names the ability (`acting`); the client knows that ability's wind-up,
  active and recovery ticks from the pack (`anim::Act`). The clip has two marks: `strike`,
  where its wind-up ends and the blow lands, and `rest`, where its active part ends.
  `[0, strike)` is played over the ability's wind-up, `[strike, rest)` over its active
  ticks, whatever the clip's own lengths are: **the contact frame is on the server's tick
  by construction, and no clip can hide or shorten a wind-up**. The recovery is the clip's
  own, sped up to twice at most; a short recovery is cut off by the next state's fade.
  `gm-tools content report` lists every ability whose times play a clip's part slower than
  a third or faster than three times its own speed, and a test holds **every** ability to
  it: none is outside since CH-13 (the casts were, 3.6 to 5.2 times fast, until the quick
  bolt had its own clip).
- **A cast.** `[0, strike)` over the ticks to the script's first step (the bolt leaves at
  the mark), then the clip's own speed. A projectile's script ends at its bolt
  (`script_duration`), so what follows the mark is seen only through the fade back to the
  idle: a shot's clip is its raise, and the kick of a crossbow is not seen. A row that says
  a `recovery_ms` (VOCABULARY.md 6, since 2026-12-28) has a script that long after the
  mark, and its clip plays on through it at its own speed: Frost Breath's hold is seen for
  the row's 500 ms, then the fade.
- **A stride.** The phase of the loop advances by the ground covered over the stride
  (`stride × the body's hips' height`), not by time, so feet do not slide and the speed is
  the simulation's. The clips whose speeds lie round the body's (smoothed over 150 ms) are
  blended at the same phase: walk at 31 u/s, jog at 172, sprint at 264 (the library's
  root motion: 1.3 m, 5.0 m and 5.5 m a loop).
- **Legs under a blow.** A body that covers ground while it winds up, swings, recovers,
  casts, guards, parries, reloads or uses something has the stride's hips and legs under
  the stance's upper body (a clip's or the procedural pose's): none of it under 40 u/s,
  all of it from 100. It no longer slides.
- **A guard** is raised at the clip's speed to `strike` and held by drifting to and fro
  inside `[strike, rest)`; a parry is up at three times the speed.
- **A hold of the pose** (2026-12-24, FEEL.md 3.6: the hit-stop shown). A blow's landing
  holds the poses of its striker and of the body struck for the row's `hit_stop`
  (`Animator::hold`, `gm_model::anim::Hold`): from the end of the frame it is told in, the
  animator is advanced by nothing (the stance's clock, its fade, the stride and the ground
  it covers), a frame that ends past the hold moving by what is left of it; a change of
  stance ends it at once, so the next stance begins on its own frame and its own tick. The
  timing is the server's still: a hold eats drawn motion, never time.
- **A flinch, a fall, a getting up** (2026-12-24, FEEL.md 3.6). Three clips are played by
  their keys, not by a row, since no stance chooses them: `hit` is a struck body's flinch
  and `hit_heavy` its flinch under a heavy blow or a shove (the light one where the set has
  no heavy one), laid over whatever it is doing for the clip's own length, whole for 60% of
  it and let go over the rest (`Animator::flinch`; not on a thing, a body on the ground or
  a stance whose own row is laid over, the stagger's); `get_up` is played at 2.5 times its
  speed when a knockdown ends into the idle or the stride, and cut by any other stance. The
  fall is the `down` stance's row, `[[play]] state = "down"`, whose clip plays once and holds
  its last frame lying; without one the procedural knockdown stays.
- **Idle, air** loop on the client's clock; a clip without marks (a death, a kit drunk)
  plays once and holds its last frame.
- **A look's own rows** (2026-12-24, CH-11: nobody in town stands in a fighting stance).
  A `[[play]]` row with `model = "<key>"` is for whoever is drawn in that official look
  (CONTENT.md 3.2: the key the zone names in `Look.body`; the client hands the animator
  the key of the body's named look, `Motion.look`). Of the rows a stance could play, in
  this order: the acted ability's own; the look's for what the hand holds; the look's for
  any hold; the hold's; anybody's. A look without a row for a stance plays everybody's, so
  a smith who is hit reels as anybody does, and a row for `hold = "empty"` is a look's
  stance while its weapon rests on its back and no longer once it is drawn (LOOK.md 6.7).
  The stride goes by nobody's look: people walk alike. The tool refuses a `model` that is
  no look of the content.
- **Nobody is seen in the bind pose** (2026-12-24). A stance without a row is the
  procedural pose, never the rig as it was bound; a test holds it (`gm-tools`,
  `no_stance_of_any_hold_is_the_bind_pose`: every frame, every stance a zone reports of a
  body on its feet, every hold in either hand, with the clips and without: both arms are
  more than 15 degrees from where they were bound). What the director saw as "arms held
  out" on a bot in the town was the library's idle itself, which stands with its arms a
  hand's breadth off its sides: the `idle` clip turns each upper arm 13 degrees in (and
  the free arm of `idle_blade`), so that everybody without a row of their own stands with
  their arms at their sides.
- **A thing** (2026-12-24: a look some creature's row calls `rigid`, the Yard's straw
  dummy) plays no clip at all: it stands as it was made in every stance, without breath,
  stride, crouch or look, reels by the procedural stagger and falls by the procedural
  death (`Motion.rigid`). The dummy is bound in two pieces, its post to the hips and its
  straw to the chest (CONTENT.md 7.3), so a blow rocks the straw on its post. This is the
  whole of "the dummy's rigid set": it needs no clips.
- Over a clip's pose, as over a procedural one: the **crouch** (the procedural squat, on
  hips set level, so the head stays at the crouched hitbox; a test holds it) and the look's
  pitch on chest and head. The cross-fades between states are as before.

**The clips, and how each was judged.** All are from the free tiers of the library (CC0,
LICENSES.md) or keyed on its idle. Each was looked at on captures in the game's renderer,
on the body that owns the weapon at creation (START.md 4) holding it, beside the
procedural pose for the same moments.

| Clip | From | Plays | Judged |
|---|---|---|---|
| `idle`, `walk`, `jog`, `sprint`, `air`, `death` | library | standing, the stride, the air, dying | CH-12: a different game from the poses |
| `slash` | library | a one-handed blade's blow, a staff swung | CH-12; with a staff it is a stick swung from a low coil |
| `punch` | library | empty hands, the pommel | CH-12 |
| `cast` | library | a spell with a long raise (the fireball), but with a staff | CH-12; cast with the left hand, so what the right holds stays at the side |
| `bolt` | `cast`, 0.37 to 0.83 s | every quick spell and body skill, but with a staff or empty hands | the left palm thrust out; reads as a spell where both arms out read as a sleepwalker |
| `zap` | `bolt` mirrored, wrist pointed | no row since 2026-12-25 (the wand's casts play `wand_zap`) | the Elder points the wand at what she casts at; the free arm swung her book behind her hip |
| `staff_bolt` | `cast`, 0.37 to 1.47 s, the right arm keyed | a staff's quick spells (Firebolt, Ice Shard, Spark, Stone Throw, Shadow Dart, Thorn) | 2026-12-24, on the Sorceress from the three cameras: the staff tips from upright to point at the target, its head on the bolt's spawn point at the strike (0.3 u) beside the left palm; from her own Action camera that point is beside her head, so there the arm and the staff's foot swinging back carry it; after the strike the library's lowering, back to the idle's hold |
| `staff_burst` | the same, keyed | nothing since 2026-12-28 (it was the staff's cones') | swept from over the right shoulder to level ahead at chest height: told from the bolt by the sweep and the level end |
| `staff_breath` | keyed on the idle, 2.40 s, strike 0.40; its row holds the staff in both hands (`two = "over"`) | the staff's six second moves since 2026-12-28, a row each (Earth Pulse's says `hold = "staff"`: the Warden stomps with a maul, and an ability's row of one hold is for nobody who holds another) | 2026-12-27, the owner: "the pose will be 2 hands forward - in front of char, both hands holding onto weapon, shoulder width apart", "that's wind up, then cast". From the carry the staff is drawn in across the chest and put out level before it, both arms out, both palms over the haft a shoulder's breadth apart, the trunk leaning in; a push as the breath leaves, then the pose held, trembling, for as long as the script lasts (the clip's end is the hold; the row's `recovery_ms` of 500 since 2026-12-28, until which the script ended as the breath left and the hold was only the fade); let go, the staff is back at its carry in 0.26 s. The right arm is keyed (solved on the Sorceress by the grips' solver), the left hand brought to the haft on each body's own arms. Under a body that walks the legs are the stride's. A wand plays the keyed arms (the wand across in the right fist, the left palm open beside it), empty hands both palms out and down. As built: docs/abilities/sorceress/CLIPS-AS-BUILT.md 9 |
| `staff_cast` | `cast`, the right arm keyed | a staff's long spells (the Fireball, the Seal of Silence) | the staff raised out to the right past her head, high over the shoulder, down to the bolt's strike; the long raise tells it from the bolt, whose strike it shares |
| `bolt_r` | `bolt` mirrored, 0.37 to 1.47 s | an empty hand's quick spells (Ember Flick and the other flicks); its long ones keep `cast` | the right palm thrust out on the side the bolt leaves from (3.7 u from it); it stands in the library's stance mirrored, as `zap` does |
| `quicken` | keyed on the idle | Quickening, its own row | from the idle a dip on bent knees (the head 4 u down, the feet where the idle's stand), the staff and the left palm up on a spring, back to the idle; its script is one tick, so it is seen once a clip can play on past its stance |
| `sword_cut` | the slash, his shield arm keyed | the Sword (the chain's first) | 2026-12-24, on the Soldier from the three cameras at 64 and 20 Hz with sword and shield: the shared `slash` put his right forearm through his shield in the recovery (it plays every blade's and staff's blow, most without a shield, and is not changed); here the shield is carried in the library's own guard and kept clear of the blade and the arm in every frame; a coil to his right hip and a rising cut to his high left |
| `backcut` | the library's backhand (`Sword_Regular_B` and its recovery) | the Backcut (the second) | the blade drawn across to his left hip in a deep crouch, a backhand out to his right: the chain's only stroke to his right; its sword arm keyed where the library laid the blade through his left shoulder and chest (0.10 to 0.20 s), its shield before him, and its recovery played at twice the library's speed from 0.40 s so that it stands again inside the 281 ms the recovery shows (the library held the crouch to 0.87 s, and the fade to the idle lifted him 18.5 u in 0.12 s) |
| `mighty` | the smash, his shield arm keyed | Mighty Strike | the blade up behind his head and straight down to the floor before him; the shared smash laid his shield flat across his chin and through his neck and his thigh |
| `round_cut` | `Sword_Regular_C` without its first low sweep, both arms keyed | Break Armor | a full turn with a hop (his back to the target in the middle of the wind-up), then the cut from high right to low left; told from the Downcut by the turn; the blade kept out of his shin in the crouched recovery |
| `wave_cut` | the Sword's frames, the strike at 0.27 | Illusion Slash | the cast's [0, 0.27) is the coil and the first half of the cut: the wave leaves as the blade passes his front (the draft's 0.25 is between frames; the tool rounds it); what follows is seen once a clip plays on past its stance |
| `pommel_strike` | keyed on the idle, 0.60 s, strike 0.20 | Pommel Strike (in `punch`'s place since 2026-12-31) | the fist drawn back to the right shoulder, the blade laid back over it, then the hilt driven forward and up at head height with a lunge |
| `rise_cut` | keyed on the idle, 0.70 s, strike 0.20 | Shadow Slash (2026-12-31) | down in a crouch with the dagger drawn back low, then up out of it, the blade from the knee to over the left shoulder |
| `rise_stab` | keyed on the idle, 0.70 s, strike 0.20 | the dagger's third (2027-01-01; it played `jab`, the first stab again) | down with the blade held low before the right hip, then up out of it, the point driven up before the body above the head, onto the toes |
| `lunge` | the cross punch, keyed | the Thrust | from the armed idle the fist drawn back beside his ribs and the blade levelled within 0.07 s, the chest turned to his right so that the shield shoulder leads, then the blade driven straight out level (its tip 51 u out at the rest); the draft's step (the hips 6 u forward) is left out: it slid both feet without leg IK |
| `bash_drawn` | the library's bash, keyed | the Shield Bash | the shield cocked back beside his left shoulder by the strike, the chest turned to his left, then driven forward to before his chest, its face straight ahead; the library's bash held it still from the strike on |
| `punch_drawn` | the cross punch, keyed | the Fists | the fist drawn back to his chin with the shoulders turned in the wind-up (the library's did not move for 0.17 s), the shield held in guard |
| `hook` | the library's hook | the Hook | the fist cocked wide to his right and swung in low with a deep lunge; the shield kept up in guard (the library's free arm put it over his face, then through his shin) |
| `fall` | the library's knockback fall, both arms keyed | knocked down (`down`), held lying | thrown back off his feet and down on his back by 0.26 s; the getting up waits for an exit clip of the stance (until then the fade) |
| `get_up` | the library's rising from lying, both arms keyed | no row yet (an exit clip of DOWN) | its first frame is the fall's last (the draft's cut from 0.40 s began half risen: the head 16 u apart) |
| `guard_broken` | the library's shield break, the sword arm keyed | no row yet (a stagger that follows a guard) | the shield thrown out to his left and a step back; the library's arm had his sword through his head |
| `hit_heavy` | keyed on the idle | no row yet (a flinch laid over any stance) | the chest and head thrown back, the arms out and up, a little down; laid over the stagger it reads as a heavier blow than `hit` |
| `shield_jolt` | the shield guard, keyed | no row yet (laid over the guard on a block) | the shield jolted 3 u nearer his chest and tipped back, and back again in 0.2 s |
| `shot_kick` | the aim, keyed | no row yet (a clip played on past the shot's one tick) | the muzzle tipped up 8 deg and the head back, the barrel sliding back through the left hand |
| `reload_musket` | the aim, keyed, 2.8 s | no row yet (the reload stretched to the gun's reload time, for the musket alone) | the musket upright before him, the left hand to the belt and three strokes on the barrel, levelled again; the draft's strokes at the muzzle are beyond his reach |
| `idle_focus` | the idle, its upper arms and wrists turned | at ease with a wand (and a book in the other hand) | 2026-12-25, on the Elder from four cameras: everybody's `idle` stood the book's lower corner 1.1 u in her left thigh and the wand's tip in her right; here each upper arm hangs 10 deg less far in and the wrists are turned a little, the library's breath kept, so that the book clears her by 0.9 u and the wand by 1.2 u in every frame. On the move the stride keeps its own arms: in the walk, the jog and the sprint neither prop meets her |
| `wand_zap` | `zap` with the left arm keyed, the wand pointed a little in and down | the wand's casts (in `zap`'s place since 2026-12-25) | the wand raised out to her right and forward to point at what she casts at, its tip 1.5 u from `zap`'s at the strike (the effects' fallback stands on it); the book held before her left hip, raised a little at the strike (`zap`'s free arm swung it behind her in every frame); the wand's butt clears her wrist (in `zap` it grazed it after the strike). On the seven other bodies it meets nobody in any frame |
| `mend_lift` | `wand_zap`, the book raised | Mend | the wand's cast, the book brought up before her chest and stood up, its cover to the front, as the wand points: 15 u over its place at ease. From behind, where her body hides the wand, the book at her left shoulder tells it from the Wand |
| `purify_wash` | the quick cast, both arms keyed | Purify | the hands brought together before her chest by 0.13 s, the wand's tip at the book's top edge, then both arms swept out and down at the strike: the book flat out to her left at her hip, the wand out to her right. The only cast of hers with both arms out, from every camera |
| `field_plant` | the quick cast, the right arm and the chest keyed | Briar Patch | the wand raised over her right shoulder, its tip 58 u up, then brought down at the strike to point at the ground ahead 35 deg under level, the chest leaning 8 deg in; the book kept at her hip |
| `field_raise` | the quick cast, both arms and the chest keyed | Healing Spring | the book raised before her face and the wand over it pointing up, then the wand's tip lowered toward the aim at the strike while the book stays high: told from Briar Patch by the book (at her face, not her hip) before either lands |
| `flick_focus` | `bolt_r` with the left arm keyed | Thorn Flick, every body's bare-handed Grass bolt | the right palm thrust out as in `bolt_r`; the left arm held as the carried idle holds it, so that a book in that hand stays at her hip (`bolt_r`'s free arm swung it behind her); on a body with nothing in that hand, the hand hangs a little off the thigh |
| `ward` | the idle, both arms and the legs keyed | the guard with a focus (the hold `focus`, 2026-12-25) | from the carried idle the book stood up before her chest, its cover to the front, the wand drawn back low at her right; raised by its strike (0.13 s) and held by drifting, the book rising and sinking 0.8 u; the knees bent and the hips 2 u down with the feet where they stood (the legs solved to them). The procedural shield arm it replaces held the book edge on beside her shoulder |
| `ward_jolt` | `ward`'s held pose, the left arm keyed | no row yet (laid over the guard on a blocked blow, as `shield_jolt`) | the book knocked 3 u back toward her, the elbow bending, and back in 0.17 s |
| `smash_two` | the heavy combo's last blow, left hand on the haft | a two-handed swinger's blow; the Warden's maul: its hips and legs alone since 2026-12-27, the trunk and both arms are the weapon's path's (`blow.overhead`, LOOK.md 6.8) | the Brute's greataxe goes up before the brow and down before the right hip, on the clip's leap and lunge |
| `smash` | the same, one hand | **the drill**, the hammers' slam (the Soldier's overhead has `mighty`, his third stroke `cut`, since 2026-12-24) | the drill's 0.7 s is a long rise with the blade high over the head before it falls: it reads slow and heavy |
| `ground_slam` | `smash` with the hips lowered and the knees bent under the blow | Ground Slam of a hammer and a mace (`hold = "blade"`), since 2026-12-28 | a head on a short haft stopped 7 to 20 units over the floor; now 3 to 6 at the strike, 32 to 40 ahead; a warhammer's (`smash`, both hands) reaches it as it is, 40 to 48 ahead |
| `draw_high` | keyed on the idle, `draw` turned 60 degrees up | Arrow Rain, since 2026-12-28 | the trunk leans back and the head follows the arrow; the bow up at 60 degrees in both the draw and the loose |
| `leap_smash` | keyed on the idle, 1.15 s, strike 0.55; both hands (`two = "hold"`) | Earthshaker of the warhammer, since 2026-12-28 | a crouch with the head low behind, the feet 25 to 33 units off the ground at 0.35 s, the head round over the top and down 43 to 49 units ahead (measured on five bodies), a deep knee, up again by 1.15 s |
| `leap_smash_one` | the same leap, one hand | Earthshaker of the hammer and the mace, since 2026-12-28 | the shorter haft lands 30 to 38 ahead |
| `leap` | keyed on the idle, 1.10 s, strike 0.66, rest 0.70 (`scripts/art/clips.py leap`) | Leap, its rows of `air` and `recover`, since 2027-01-01 | a spring with both arms thrown up, the knees drawn to the chest over the top, the legs reached out for the ground at the strike, where it waits (`AIR` stops at the strike); then a landing deep on both knees and up; nothing of it slides, for the feet are off the ground until the rest |
| `whirl` | keyed on the idle, 0.80 s, strike 0.25, rest 0.49; its row turns the body (`spin`) and holds in both hands | Whirlwind of the scythe, the claymore and the greatsword, since 2026-12-28 | coiled to the right with the weapon drawn back, then straight out before the body and level while the row turns it; its tip 38 to 52 units from the middle |
| `rage` | keyed on the idle, 1.0 s, strike 0.30 | Primal Rage with the axe, since 2026-12-28 | the weapon straight up over the head at the arm's full stretch by the strike, the chest out and the feet apart; held a moment, then down |
| `rage_two` | the same with the left hand on the haft (`two = "hold"`) | Primal Rage with the greataxe, since 2026-12-28 | as `rage`, both arms up |
| `cut` | the library's sword attack, his shield arm keyed (2026-12-24) | the sword's third stroke, the Downcut (the second stroke until 2026-12-24) | a cut down across the body with a step; unlike the first |
| `thrust` | the cross punch, left hand on the shaft | no row since 2026-12-27 (was the spear's) | the spear's thrust is its weapon's path (`blow.thrust`, LOOK.md 6.8) on the side cut's lunging legs |
| `jab` | the jab, mirrored, wrist pointed | the dagger | side on, the blade running on from the arm |
| `stab` | the cross punch, wrist pointed | the sword's `thrust`, the dagger's second | as the jab with the hips in it |
| `kick` | keyed | the kick: the second move of the greataxe, the spear, the bow and the crossbow | the knee up, the leg out level, the body back; plainly a kick |
| `bash` | library | no row since 2026-12-24 (the Shield Bash plays `bash_drawn`) | the shield punched forward |
| `throw` | the overhand throw, to its release | the thrown knife | the arm back and the throw; the library's follow-through bends double to the ground and is cut off |
| `shoot` | the pistol's shot | what is aimed in two hands: the shot's trunk and legs (the arms are the hold's stance, LOOK.md 6.3) | until 2026-12-27 with `aim`, the held aim: two straight arms before the eyes, the stock ending in open palms |
| `draw` | keyed | the bow | the body side on, the bow upright on a straight arm, the left hand at the cheek; the string does not bend (the bow is a rigid prop) |
| `block`, `block_two`, `block_spear` | the library's block from the spine up, on the idle's legs | the guard and the parry of a blade, of a two-hander, of a spear | the weapon across the body where the procedural guard raised an empty forearm; the block's own left arm, thrown out behind for its crouch, is keyed to the side |
| `shield_up` | library | a shield's guard and parry | the shield before the chest, standing; the procedural one held it edge on beside the head |
| `hit` | library, laid over | the stagger | a nod of the head over the procedural reel; a small gain |
| `drink` | library | using an item | the left hand to the mouth, the weapon kept |
| (`idle_blade`, `idle_heavy`, `idle_spear`) | gone 2026-12-27 | were the armed idles | each hold's stance of `grips.toml` stands in their place, under every stride (LOOK.md 6.3) |
| `arms_folded` | library | at ease: the smith (his hammer in his fist), the supplier, the second weapons' seller, the sparring master and nobody else | arms crossed on the chest, the weight on one leg; the smith's hammer stands over his shoulder out of the fold, which reads as a smith's |
| `talk` | library | at ease: the weapons' seller and the fine goods' seller | the hands before the body, turning as somebody's who is telling a price; it loops in three seconds and is the same sentence every time |
| `akimbo` | keyed | at ease: the armour's seller (the lent Ironclad had it for an hour: with his tower shield on that arm it swung across his belly) | the hands on the belt, elbows out and a little back; keyed on the idle, so the body breathes and the arms do not |

**Tried and not shipped** (the clips are not in the set): the library's armed idle on
standing legs (bowed forward with the arms spread: its lean belongs to its crouch), the
library's shield dash for the brute's charge (a dive to the ground), its two sword lunges
for the spear (the arm ends behind the body: they are passing cuts), its call for the
bellow (leant on a rail).

**The rule the stances are held to** is the simulation's, not taste: the head band
(MODES.md 3.5) is the top twelve units of the hull wherever the head is drawn, and a
crouch means a shorter hitbox. So a stance a body *stays in* (standing, striding, in the
air, guarding) keeps its head, on the average, within half the band (6 units on a striker)
of a standing body's, and a test holds every such row to it, on the pose the animator
draws (the row's clip on its legs). A blow, a cast and a death pass through lower
(the smash ends with the blade on the ground and the head at the knees).

**Still procedural**, and why:

- **The dash and the brute's charge, the leap's take-off, the getting up from a knockdown (its fall is `fall` since 2026-12-24), the reload, the
  command stance, sitting**: the free tiers have a roll, a slide, a dive and a chair, none
  of which is these. **Sitting to rest is solved for each body** since 2026-12-25
  (`gm_model::rest`, LOOK.md 13.15), and what it was is the kneel before an altar
  (`anim::KNEEL`); both are seen with `gm-tools content pose sit|kneel --out F.png`.
- **A guard with empty hands, a bow or something aimed**: the block is a weapon's.
- **Strafing and walking backwards**: the stride's legs are the forward loops whichever
  way the body moves (the free tiers have no strafe); under a blow they are those too.
- **A musket's shot**: its script is one tick long (the bolt at 0 ms), so no stance shows;
  what is seen of a gunman is the aim he stands and runs in.
- **A smith at work, a keeper at a counter, a body that sits or leans** (2026-12-24). The
  town's people stand at ease by their looks' own rows (above), and that is all the free
  tiers give a standing townsman: arms folded and talking. They have a man leaning on a
  rail (it leans on nothing where no rail is, and a stall's counter is lower), a seated
  man (a chair nobody has), a woodcutter's two-handed swing (sideways at a tree: not a
  hammer's on an anvil) and farm work. What is missing: a one-handed hammer blow down on
  an anvil and the anvil where the smith faces it (he stands with his back to it, the
  map's post), hands on a counter at a counter's height, weighing or showing a ware, a
  sweep, a lean against a wall, a seat on a bench, and a second and third "talking" so
  that two sellers do not say the same sentence. A lent Mender and Frostweaver wear a
  body's look, which no row can name: they stand in everybody's idle.
- **The left hand on a two-hander during another hold's ability clip** (a kick with a
  greataxe is the idle's one-handed arm), and **fingers**, of which the rig has none.

**Looking at them**: `gm-tools content look sword --clip slash --out x.png` (the fitting
room in twelve moments of the clip), and `gm-client --offline --headless --crowd 8
--crowd-dir DIR --crowd-state blow,0.08 --prop sword --screenshot x.ppm` (the game's own
renderer: the crowd plays one motion, each member a moment further into it than the one on its left; `--no-clips`
for the procedural poses beside it; `--crowd-act 0.7,0.08,0.5,drill` for an ability's own
times and its own row). CONTENT.md 9.

The mannequin is generated from the rig (jointed segments, 784 triangles), one grey
(`MANNEQUIN_TINT`; tinted by armour class, cloth pale to plate dark iron, until 2026-10-17,
GEAR.md 12). Since 2026-10-13 a body without a model of its own wears the **official
avatar** of its frame when the content bundle has one (CONTENT.md 3.2: `avatars.toml`, the
striker first), untinted, whatever it has on; since 2026-12-23 a frame without one of its
own wears its first body's look (`Manifest::stand_in`), so the mannequin stands only for
an official look that has not loaded. The
armour a character **wears** is drawn over the body as an overlay with the body's pose
(LOOK.md 6.6), and the parts of the body it covers are not drawn (a mask of bones in the
block's spare number; the shader drops the triangle whole).

What a custom model must not hide is said by the client around it: **its elements by the HUD**
(the plates, and beside the name over its head; a ring at its feet in their colours until
2027-01-01, LOOK.md 13. The armour class was in the gait, the heavier the longer the stride,
until 2026-10-17: there is none, and every body walks light; the animator's weight knob stays
for a frame's own gait), and the side is the colour of the name over the head (a
pip until the director asked what it was: LOOK.md 13.4).

### 9.2 The hands (2026-12-27)

**Why.** Every weapon seemed to float beside four straight fingers: the packs have finger
bones and the ingestion folded them into the hand. The director: "rebuilding everything from
scratch is not a problem, that's what properly means, something reusable, must work
perfectly, fit all bodies, fit different weapons". *Rejected:* fingers bent in each mesh (a
fist for ever, of one width); finger keys in the clips (each clip again for each weapon).

**A hand's shape** (`gm_model::hand`) is laid over the pose after everything that makes one:
the clip, the procedural stance, the rest. `Open` is the hand as modelled (a palm on the
ground, on the knee); `Relaxed` an empty hand's; `Fist` an empty hand's that strikes;
`Round { radius }` is closed round a haft of that radius. It goes from one to another in
0.12 s, and is solved only when the shape or the body changes.

**Nothing in it is a number of a body or of a weapon.** `Hands` is measured once, when a model
is read, on its own mesh: where the finger's joints and tip are, how far the skin of the pad
stands from each bone at six places, the palm's outline across the haft. From these:

- **The seat** (`Hands::seat(side, radius)`), the one place that knows the palm's depth: the
  palm's pivot (`prop_r`, `prop_l`) is *inside* the hand, 1.5 to 2.4 cm under its skin, and
  the back of the hand is 1.8 to 2.1 cm away: what was centred on it was buried, and a staff
  (3.2 cm) came out of the back of the hand. A haft lies on the palm: its middle is out by the
  palm's depth and its own radius. Everything that draws a thing in a hand goes by
  `Hands::attach`, which is the grip (LOOK.md 6.3) moved by the seat: the world, the screens
  before it, the effects' points, `content look`. A thing on the arm (a shield, a book) has no
  haft and stays at the pivot. The first person's view model (LOOK.md 6.4) is the
  own body's arms, seated the same way.
- **The fingers** bend joint by joint, each until its skin touches the haft, and the first two
  let go again as far as lays the last bone's pad on it. The **thumb** goes round the other way,
  beside the forefinger on the business end's side; round a thin haft, for which it is too
  long, it lies further along it.

**What is asked of a new body, or a new weapon: nothing here.** `blender-body.py` refuses a base
without finger bones and says what to do; `crates/gm-model/tests/hands.rs` closes both hands of
every body of the bundle round 1, 2 and 4 cm and holds every fingertip to within 8 mm of the
haft's skin (the thumb's may lie on the forefinger round the thinnest) and every finger to no
more than 3 mm inside it. What a hand holds is said in one place of the client
(`avatars::InHand`): each weapon's radius is its row's of the grips' table (LOOK.md 6.3,
since the same day), 2 cm for a prop without one; the second hand of what is held in two
closes round the haft at its own point while it is on it, and a bow is in the left hand.

**The gloves.** The ranger's are cut off at the first joint, and the pipeline had thrown the
fingers out of them away as specks of bare skin: twelve bodies had stumps or shards for
fingers. Now a finger is kept from a little inside the end of its glove; the man's gloves,
cut for another hand (their thumb stood 24.5 mm beside his), are **made of the hand's own skin**
(`glove_of_skin`, the evening of 2026-12-27): the skin from 3.5 cm up the sleeve to where the
pack's glove ends on each finger, 1.5 mm out, with the pack's leather on it. (Moved onto the
fingers and weighed by them, as they were for an afternoon, they were torn and folded at the web
of the thumb.) So any glove more than 5 mm beside its hand fits it, and bends as it does; and the fingers are decimated by themselves, to `fingers` of
people.toml's `[build] ratios`, so that the budget does not make shards of them. The cast's
6,000 triangles became 6,600 for them (CONTENT.md 7.3).

## 10. Moderation and takedown (PLAN.md 7)

**Terms** (version 1; a draft for counsel to review before launch). By uploading, the account
holder certifies: *"I made this model or hold the rights to use it here. It does not depict a
real person without their consent. It is not sexual, hateful or otherwise unlawful. I
understand it may be refused or removed, with a stated reason, and that repeated violations end
my upload privileges."* The hub records the terms version with every holder row.

**Queue.** `Mod { op: Queue }` lists pending models oldest first, with the uploader, the facts
and the preview. `Decide { model, approve, code, reason }` moves `pending → active | rejected`.
Reason codes: `copyright`, `likeness`, `sexual`, `hateful`, `other`.

**Takedown.** `Takedown { model, code, reason, reference }` moves `active → takedown` in one
transaction: every character wearing it wears nothing, the hub stops serving and announcing it,
every zone is told (`ModelRevoked`) and tells its clients, which revert to the mannequin within
the tick. The uploader reads the code and the reason in `ModelList` (the statement of reasons).
`Reinstate { model, reason }` (a counter-notice) moves `takedown → active`; nobody wears it
again until they choose to.

**Repeat infringers.** A rejection or a takedown with any code but `other` is a strike on every
holder of the upload; an account with **3** strikes cannot upload. Reinstatement takes the
strike back, and with it the bar; a moderator can clear strikes.

**Never again.** A `rejected` or `takedown` row is kept, so the same upload is refused at once,
by the hash of the uploaded file, for every frame and without a second look. The bytes are
kept (not served) for appeals; purging them is an operator's decision.

**Records.** Every upload, decision, takedown, reinstatement and privilege change is a
`model_events` row with the actor: the audit trail the DSA transparency report is drawn from.

Moderators are accounts with `accounts.moderator`; the first is made with
`gm-hub --grant-moderator EMAIL`. Tools: `gm-tools model …` (creators) and `gm-tools mod …`
(moderators) speak the hub protocol; there is no HTTP surface.

## 11. Budgets and acceptance (PLAN.md 11.8 Phase 6)

`scripts/check-avatars.sh` is the gate; its numbers are `budgets.toml [avatars]`. The avatars
are generated (`gm-tools model synth`): distinct, just under the budget ceiling (8,364
triangles of 9,000, a 1024² atlas, on average 416,479 bytes ingested, and 877,752 on the GPU).

**The ceiling, raised on 2026-12-23 by the director** ("we can go with proper models"): a
character 9,000 triangles (from 3,500), an overlay 2,500 (from 1,500), a prop 1,500 (from
1,000). The bones, the one 1024² atlas and every byte cap stay. A body of 3,500 keeps a fifth of
the face its source has (the packs' bodies are 14,000–15,000 triangles, an outfit 13,000–27,000);
at 9,000 the faces and hands of the dressed prototypes read. A triangle costs 7.1 bytes of file and
19.6 of GPU memory. The ceiling is **one**: an official body gets no more than a creator does.
Rejected: a **2048² atlas** (the same body is 1,297,382 bytes of file and 2,974,904 on the GPU,
3.1 and 3.4 times as much, and only 90 of a hundred fitted the client's 256 MiB; the face gets its
texels by repacking the sheet instead); a **higher ceiling for the official bodies** (fairness); a
**second, lighter mesh for phones** (twice the pipeline's outputs and the bundle, for a client
whose limit is texture memory). A client built before this date refuses a model above the old
ceiling, so clients ship before such models do.

A generated avatar shares its vertices. One that shares none (flat-shaded, 27,000 vertices) is
1,401,048 bytes on the GPU at the ceiling, over `max_gpu_bytes_per_model`, which only this gate
reads; until the ceiling moved, no legal body could be. It fits the container's caps (a unit test
in `format.rs`), and the client's own cap on GPU memory counts it at its size.

- **Offline crowd** (no arguments; `--gate-fps` on the reference iGPU): the town with 100
  distinct avatars served from a directory, 1280 × 720, with a cache cap of 32 MiB, smaller
  than the 41.6 MB of models, so the run evicts. Every model must be drawn; the average must
  be at least 60 fps and the 99th percentile frame under 16 ms; RSS under `[client]`'s 200 MiB;
  the cache directory, sampled every 50 ms while the client runs, never above the cap. CI runs
  `--software`: 48 avatars against a 16 MiB cap under a software Vulkan adapter (no fps, no
  RSS: its video memory is process memory).
- **Online** (`--online`, needs a Postgres it may wipe and a display): the real path. A hub
  with its ingestion worker, 100 accounts each uploading its own `.glb`, a moderator approving
  them, a town zone at 20 Hz, 100 bots each wearing its model, twelve of them opening stalls,
  and the windowed client fetching every model from the hub under the 32 MiB cap, with one
  model taken down while it watches. The gate also bounds the zone's bytes per player and the
  bots' unexplained corrections (the netcode budget, one per 10 s).
- **Hub** (`crates/gm-hub/tests/models.rs`, real Postgres, the real worker process): upload →
  pending → approve → wear → claim carries it → takedown reverts it and tells the zone; an
  over-budget, an invisible and a malformed upload are refused with their reasons; a rejected
  upload cannot come back; a worker that crashes, hangs, is missing or lies refuses one upload
  and leaves the hub serving.
- **Zone** (`crates/gm-server/tests/town.rs`): six bots wearing models in the town, two of them
  racing for the same market tile, a takedown in the middle and a late arrival.

> **PENDING (2026-12-23): the run on the reference machine at the new ceiling.** Every
> number in the table below is of the **old** ceiling (3,486 triangles). The new one has had only
> `--software` and runs on a loaded machine, whose frame rates do not belong here. On a quiet
> reference machine, `scripts/check-avatars.sh --gate-fps` gives the numbers that replace them.
>
> **2026-12-24, on the reference player machine** (the director's PC: A10-7800, GTX 1060 6 GB;
> BUILDING.md, "The reference machine", has the method and every figure): the gate's scene at
> the new ceiling, headless at 1920×1080 on a quiet machine, a hundred avatars of 8,364
> triangles: 368 fps, a 99th percentile of 3.5 ms (3.3 to 4.7 over five runs), a slowest frame
> of 5.7 ms, 171.9 MB of RSS, 87.8 MB of models on the GPU; at 2560×1440: 319 fps and 4.1 ms.
> The official bodies of before the campaign against today's, a hundred in view: 2.03 against
> 2.63 ms a frame. The windowed run on the reference iGPU is still pending.

**Measured 2026-10-01, at the ceiling of 3,500 triangles,** on the reference machine (Ryzen 7 4800U, Radeon Vega iGPU, RADV;
1280 × 720; PLAN.md 11.10 has the full list):

| | Offline, 100 avatars | Online, 100 avatars + viewer |
|---|---|---|
| Frame rate, average | 564–678 fps over eight runs (uncapped) | 242 fps (the client's 250 fps cap) |
| Frame time, 99th percentile | 2.0–2.6 ms | 6.1–6.2 ms |
| Client peak RSS | 141 MB | 146–148 MB |
| Triangles per frame, draw calls | 348,600 in 102 calls | 349,384 in 103 calls |
| Model memory on the GPU | 78.0 MB (779,628 bytes each) | the same |
| Fetched | 38,159,385 bytes (381,594 each) | the same, from the hub |
| Cache directory, largest seen (cap 33,554,432) | 33,218,927 bytes | 33,295,020 bytes |
| Zone → client, per player (20 Hz, 101 in view) | | 4.0–5.8 KB/s (13.4 KB/s at 64 Hz) |

## 12. Deliberately absent

No animations, morphs or shaders in uploads. No blended transparency. No per-model hitbox. No
re-posing of A-pose uploads yet (ingestion can learn it without touching the format). No
public model library (PLAN.md 7: we never supply or promote presets we did not make). No
revocation list for caches that were offline: a revoked id is never announced again, so a stale
file is never drawn and ages out of the LRU. No change of model while in a zone. No showing a
pending model to its owner in the world (`gm-client --avatar FILE` previews one offline).

## 13. Proposed numbers and review log

**Proposed (director to confirm):** the envelope (head pivot ±8%, highest vertex 0.90–1.15 h,
box 2.5 r × 0.70 h, coverage 50–150% of the mannequin, limbs within 15° of the T-pose); 4 model
slots per account; trust tier 2 skips the queue; 3 strikes; 10 uploads per hour and 3 pending;
the 8 MiB upload cap; the 256 MiB GPU cache; who receives `upload_privileges` (today: a
moderator grants it).

**2026-10-01, v1 draft reviewed by Gemini 3.1 Pro** (independent review before implementation;
verdicts are ours):
- Accepted: the hub inherited the zones' fixed 64 KiB congestion window, which caps a download
  at 640 KB/s on a 100 ms path (the hub endpoint uses Cubic); a taken-down upload could come
  back by naming another frame, because the frame byte changes the id (status now belongs to
  the uploaded file, across frames); `ModelDrop` freed a slot without taking the model off the
  account's characters; "a model in view is never unloaded" let a hundred uncompressed atlases
  pass the GPU cap on a device without BC (the cap is hard, nearest wearers win, and the
  uncompressed path drops the largest mip); a guild's pin set could outgrow the disk cap (pins
  are bounded to half of it); reinstatement returned a strike but not the privilege (the strike
  count is the bar, nothing else is flipped); two clients sharing a cache directory wrote the
  same temporary file (the name carries the process id); a model lying face down passed the
  limb checks (the body must be upright).
- Accepted in part: an infiltrator could dress as a colossus inside the old height band. The
  body height is now the head pivot within ±8% and bulk is capped at 150% of the mannequin's
  coverage; the bands of neighbouring frames still touch, as the frames themselves do
  (striker 14 × 56, caster 13 × 56).
- Accepted as a cut: re-posing A-pose uploads at ingestion (v1 refuses them; section 12).
- Rejected: dropping the coverage rule in favour of moderation (an avatar that is 30% thinner
  is a combat advantage no moderator can judge by eye, and the same rasteriser draws the
  moderation preview); dropping the trust tier (the column exists and the rule is three lines);
  dropping `gm-client --avatar` (it is also how the renderer is tested and benchmarked without
  a hub).
- Found by the author while answering the review: a custom model hides the armour-class tint
  of the mannequin, so armour class moved into the gait and aspects into a ring the client
  draws; a claim racing a takedown could re-announce the model (zones remember a revoked id for
  60 s).

**2026-10-01, the implementation reviewed by Gemini 3.1 Pro** (two rounds of three scoped
reviews: ingestion, hub, client and zone; the second round on the fixed code; verdicts are
ours, every accepted finding has a test unless noted):
- Accepted, ingestion: a mesh of three vertices and 600,000 indices instanced by 4,096 nodes
  asked the worker for 2.4 billion indices (totals are now bounded over all instances and the
  reader stops at 64 problems).
- Accepted, hub: the worker permit was held while the body was read, so two slow senders
  stopped all ingestion for 30 s at a time (a worker is taken when the body is complete; one
  upload per account, eight bodies in memory, a body deadline that scales with its length);
  the hourly token was spent on a `Busy` (refunded); two frames of one file uploaded at the
  same moment by a trusted and an untrusted account could get different statuses, and a frame
  inserted while a decision's `select ... for update` was waiting was missed by it (the
  upload's lock; no test can force the second interleaving from outside); `ModelDrop` took the
  model off a character that was in a zone without the zone hearing of it (refused while worn
  in the world; the reviewer proposed leaving it on, which would have a character wear what
  its account does not hold); a withdrawn upload left its `.glb` behind (swept, together with
  the files of an upload refused at the last step).
- Accepted, client: the fetch back-off never doubled, because the delay was read from an
  entry that had already become `Loading`; a failed model was fetched again forever after
  its wearer had left; a takedown that arrived during the download was undone by the
  download's end (the file stayed on disk, or a failure put the model back in the retry
  queue); without BC support the GPU budget counted the compressed size of a texture that is
  held uncompressed.
- Accepted, zone: `StallOpen`, `StallClose` and `Travel` each cost the hub a request per
  message (one in flight and one per second per player, the rest dropped); a player claimed
  by another zone was announced as gone twice and counted twice (Phase 4 code).
- Rejected: "two players racing for one tile get two stalls" (the hub's unique constraint
  decides, `Taken`; tested in `economy_protocol.rs` and `town.rs`); "a UV of exactly 1.0
  reads past the texture" (`bc1::texel` clamps to the edge; the reviewer had not been given
  that file). Its side remark stayed: the release profile aborts on a panic and `verify` runs
  in the hub, so `verify` is now fed 200 random containers that the strict reader accepts and
  must judge every one.
- Found by the author while measuring and reviewing: four loader threads each made room for
  one file and together took the cache **405,512 bytes past its cap** (33,959,944 against
  33,554,432 in the first capped run; insertions are one at a time and room is made before
  the write, and the gate samples the directory every 50 ms); the hub believed whatever the
  worker wrote back (`gm_ingest::verify`, section 6.2); a reliable message was dropped
  silently when a client's queue was full, so a missed `ModelRevoked` would have left a client
  drawing a model taken down (the client is disconnected instead); a market of more than about
  880 stalls would not have fitted the joiner's `Stalls` message (512 tiles per map, measured
  38,167 bytes of the 65,535; tile numbers unique across a map's grids); a loader thread waited for ever on a stalled stream.
