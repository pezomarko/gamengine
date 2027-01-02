//! What the content bundle holds (`manifest.gmc`, CONTENT.md 5.2): every entry by its key,
//! with the files, the icon keys and the hashes a client needs to draw the content it meets.
//! Written by `gm-tools content build`, read by the client in one call; `bitcode` because it
//! is the wire's codec and already in the client. A client looks everything up by key and
//! never by position, so a bundle older or newer than a zone's content resolves what it can.

use bitcode::{Decode, Encode};

/// The format's own version: a client refuses a manifest of another.
pub const MANIFEST_VERSION: u32 = 14;
/// The most entries any list may have: a bound before anything is allocated.
pub const MAX_ENTRIES: usize = 4096;

#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct Manifest {
    pub format: u32,
    /// The content's own version (`assets/content/VERSION`).
    pub content_version: u32,
    pub templates: Vec<TemplateEntry>,
    pub materials: Vec<MaterialEntry>,
    pub abilities: Vec<AbilityEntry>,
    pub creatures: Vec<CreatureEntry>,
    pub builds: Vec<BuildEntry>,
    pub props: Vec<PropEntry>,
    /// The official avatars (CONTENT.md 3.2), one per frame and armour class at most.
    pub avatars: Vec<AvatarEntry>,
    /// The armour overlays (CONTENT.md 3.3): a template's model per frame it was made for.
    pub overlays: Vec<OverlayEntry>,
    /// The cloth patches (CONTENT.md 3.3, LOOK.md 6.6): a template's model per official
    /// avatar it was baked for.
    pub patches: Vec<PatchEntry>,
    /// Icon keys of the statuses, by status name (`burn`, `chill`, ...).
    pub statuses: Vec<IconEntry>,
    /// The faces (CONTENT.md 5.3): one a look, by its model's key (`warden`), and the four
    /// frames' names (`striker`) for the face of what stands in for the frame. `face` picks.
    pub portraits: Vec<IconEntry>,
    /// The atlases, one per density (LOOK.md 2.2), thinnest first.
    pub atlases: Vec<AtlasEntry>,
    /// The clips of the shared animation set (MODELS.md 9.1; format 7, 2026-12-23), when
    /// the bundle has them: a client without the file plays the procedural poses.
    pub clips: Option<ClipsEntry>,
    /// The icon sheets, one per density (CONTENT.md 8; format 9, 2026-12-24), thinnest
    /// first: the pictures of abilities, statuses and the things used with a key. Art,
    /// fetched on its own after the atlas; a client without one draws the kinds' glyphs.
    pub icons: Vec<AtlasEntry>,
    /// The sound sets (CONTENT.md 3, SOUND.md 2.1; format 10, 2026-12-24; their lines'
    /// delay, reach, kind and spread by the body since format 11, 2026-12-25), as
    /// `assets/content/sounds.toml` has them: what each beat of the abilities that name a set
    /// plays (`AbilityEntry.sound`), and `verb/<verb>`, what a row without one is heard by.
    pub sounds: Vec<SoundSetEntry>,
    /// The recorded sounds the lines name (SOUND.md 2.3, `samples.toml`'s keys; format 14).
    pub samples: Vec<String>,
    /// The inks of the effects (CONTENT.md 3, LOOK.md 13.14; format 12, 2026-12-27), as
    /// `assets/content/fx.toml` has them, in linear light: what a recipe's layers are
    /// drawn in.
    pub inks: Vec<InkEntry>,
    /// The effect recipes (format 12), as the table has them: what each beat of the
    /// abilities that name one draws (`AbilityEntry.fx`), and `verb/<verb>`, what a row
    /// without one is drawn by.
    pub fx: Vec<FxEntry>,
    /// The points a recipe's layer may stand on (format 12): of what a hand holds, as the
    /// pose has it (a staff's head, a blade's tip).
    pub points: Vec<PointEntry>,
}

/// A point of what a hand holds (LOOK.md 13.14): its key, which hand, where it is in the
/// prop's own space, and where it rests in the body's frame (forward, left, up from the
/// feet) when no pose is drawn.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct PointEntry {
    pub key: String,
    pub left: bool,
    pub at: [f32; 3],
    pub rest: [f32; 3],
}

/// An ink of the effects: its key and its three tones (the core, the main ink, the edge),
/// red, green and blue in linear light, as a vertex takes them.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct InkEntry {
    pub key: String,
    pub core: [f32; 3],
    pub main: [f32; 3],
    pub edge: [f32; 3],
}

/// An effect recipe (LOOK.md 13.14): its key, the recipe whose beats it has where it names
/// none of its own, and its beats; a beat neither has draws nothing.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct FxEntry {
    pub key: String,
    pub like: Option<String>,
    pub beats: Vec<FxBeatEntry>,
}

/// One beat of a recipe: its name (`fx::Beat::name`), how long a moment's look stays (a
/// term of `fx`, in text), and its layers in the order they are drawn. A layer is its
/// fields as the table has them, a name and a value in text each (`fx::Layer::parse`
/// reads them): a client draws the layers it can read of a newer table.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct FxBeatEntry {
    pub beat: String,
    pub lasts: Option<String>,
    pub layers: Vec<Vec<FxField>>,
}

/// A field of a layer: its name and its value in text (a list's values joined by ` | `).
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct FxField {
    pub name: String,
    pub value: String,
}

/// A sound set (SOUND.md 2.1): its key and a line for each beat it is heard by; a beat it
/// has no line for is silent.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct SoundSetEntry {
    pub key: String,
    pub lines: Vec<SoundLine>,
}

/// One beat of a set: the patch it plays, at what pitch and gain, what stops it, a second
/// layer with it, how many of it at most start in one frame, and the recorded sound that is
/// played in the patch's place. In numbers since format 14 (2027-01-02): the beats, patches
/// and kinds by their places in `gm_model::sound`'s lists, the pitches, spreads and gains in
/// hundredths, as the table writes them. In names and floats a line was 50 bytes, and the
/// manifest is fetched before the first screen; a number a client does not know it leaves
/// out, as it did a name.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct SoundLine {
    /// `sound::Beat`'s number.
    pub beat: u8,
    /// `sound::Cue`'s: the patch.
    pub patch: u8,
    /// The playback step (200 an octave up and half as long), or with `charge` the patch's
    /// length over the cast's, so that it ends on the release whatever the cast's time.
    pub pitch: u16,
    pub charge: bool,
    /// Plus or minus this share of the pitch, by whose it is and how many have started.
    pub vary: u8,
    /// Times the distance's gain.
    pub gain: u8,
    /// The beats that stop it with a short fade; none: it runs out.
    pub stop: Vec<u8>,
    /// At most this many of it start in one frame, the nearest; 0: as many as the frame's.
    pub most: u8,
    /// A second patch started with it, from its place.
    pub layer: Option<SoundLayer>,
    /// The recorded sound played in place of the patch and the layer, once the bank of them
    /// has come (SOUND.md 2.3).
    pub sample: Option<SoundSample>,
    // (A beat may have several lines, each its own entry: those of its blow's kind play, each
    // after its delay.)
    /// Milliseconds after its beat that it starts; none: with it.
    pub after_ms: Option<u16>,
    /// Its reach: the units at which it is at half its gain, and the farthest it is heard;
    /// none: every sound's (256 and 2,048, SOUND.md 3.1).
    pub reach: Option<(u16, u16)>,
    /// The kind of blow it is for (its place in `sound::KINDS`); none: every blow.
    pub kind: Option<u8>,
    /// Its `vary` spreads by whose it is alone (`vary_by = "body"`), not by the count too.
    pub by_body: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct SoundLayer {
    pub patch: u8,
    pub pitch: u16,
    pub gain: u8,
}

/// A recorded sound as a line plays it: its place among `Manifest::samples`.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct SoundSample {
    pub name: u8,
    pub pitch: u16,
    pub gain: u8,
}

/// A number of a sound line, as the manifest has it in hundredths.
pub fn of_hundredths(n: impl Into<f32>) -> f32 {
    n.into() / 100.0
}

/// `clips.gmk` of the bundle (`gm_model::clips::ClipSet`).
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct ClipsEntry {
    pub file: String,
    pub sha256: [u8; 32],
    pub bytes: u32,
    /// How many clips it holds, for the report.
    pub clips: u16,
}

/// One atlas of the bundle: `ui.gma` at one texel a dot, `ui2.gma` at two, ...
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct AtlasEntry {
    pub density: u8,
    pub file: String,
    pub sha256: [u8; 32],
    pub bytes: u32,
}

/// Which hand (CONTENT.md 3): `right`, `left`, `back`, `either` (the right, or the left
/// beside another).
pub const HELD_RIGHT: u8 = 0;
pub const HELD_LEFT: u8 = 1;
pub const HELD_BACK: u8 = 2;
pub const HELD_EITHER: u8 = 3;
/// Both hands (EQUIPMENT.md 3): worn, it takes the left hand too.
pub const HELD_TWO: u8 = 4;

#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct TemplateEntry {
    pub key: String,
    /// `weapon` or `armour`.
    pub kind: String,
    /// The prop key of its model, when it has one.
    pub model: Option<String>,
    /// The icon's key in the atlas, when it has one (given or baked).
    pub icon: Option<String>,
    pub held: u8,
    /// An armour: the standard bones whose part of the body its overlay covers
    /// (CONTENT.md 3.3), a bit per bone; the body hides those under it.
    pub covers: u32,
    /// An armour seen as a patch on the body's atlas (LOOK.md 6.6), not as an overlay:
    /// its model key names `patches`, not `overlays`.
    pub patch: bool,
    pub retired: bool,
}

/// A cloth patch (CONTENT.md 3.3): pixels of one official avatar's atlas, laid over the
/// body's own when the armour is worn, so the dressed body is one draw with one texture.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct PatchEntry {
    /// The template's model key (`models/armour/<key>_<body>.png` in the sources).
    pub key: String,
    /// `rig::frame_index` of the body.
    pub frame: u8,
    /// The official avatar's key it was baked for (`AvatarEntry.key`): it fits no other.
    pub body: String,
    /// The file under the bundle: `armour/<key>_<body>.gmp`.
    pub file: String,
    pub sha256: [u8; 32],
    pub bytes: u32,
    /// Blocks of the atlas it touches, every level together.
    pub blocks: u32,
}

/// An armour overlay (CONTENT.md 3.3): a skinned piece on the standard rig, made for one
/// frame or for one official avatar, drawn over a body of that frame (or that look) with
/// the body's pose when the armour is worn.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct OverlayEntry {
    /// The template's model key (`models/armour/<key>_<frame>.glb` in the sources, or
    /// `<key>_<avatar key>.glb` for one cut for an official avatar).
    pub key: String,
    /// `rig::frame_index`.
    pub frame: u8,
    /// The official avatar's key it was cut for (`AvatarEntry.key`, 2026-10-23): a body
    /// wearing that look wears this cut before the frame's; `None` for the frame's cut.
    pub body: Option<String>,
    /// The file under the bundle: `armour/<key>_<frame>.gmm`, or `<key>_<avatar key>.gmm`.
    pub file: String,
    pub sha256: [u8; 32],
    pub bytes: u32,
    pub triangles: u32,
    /// The ETC2 variant beside it, when the model has one.
    pub etc2: Option<Variant>,
}

#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct MaterialEntry {
    pub key: String,
    pub layer: String,
    pub icon: Option<String>,
    pub tint: Option<[f32; 3]>,
}

#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct AbilityEntry {
    pub key: String,
    pub icon: Option<String>,
    pub prop: Option<String>,
    pub sound: Option<String>,
    /// Its effect recipe (`FxEntry.key`), when its row names one.
    pub fx: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct CreatureEntry {
    pub key: String,
    /// The official look it is drawn in (`AvatarEntry.key`), when its row names one; the
    /// zone says the same with every body (`Look.body`).
    pub model: Option<String>,
    pub icon: Option<String>,
    /// How large it is drawn, and whether it is a thing and no person (CONTENT.md 3.2).
    pub scale: f32,
    pub rigid: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct BuildEntry {
    pub name: String,
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct PropEntry {
    pub key: String,
    /// The file under the bundle: `props/<key>.gmm`.
    pub file: String,
    pub sha256: [u8; 32],
    pub bytes: u32,
    pub triangles: u32,
    /// The ETC2 variant beside it (`props/<key>.etc.gmm`), when the model has one.
    pub etc2: Option<Variant>,
}

/// A derived file beside a model's (MODELS.md 5.2): what a client without BC fetches
/// instead, named by the hash of its bytes so that the fetch is checked as any other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Encode, Decode)]
pub struct Variant {
    pub sha256: [u8; 32],
    pub bytes: u32,
}

/// An official avatar: the look of a frame, worn by every character of that frame without
/// a model of its own (MODELS.md 1, CONTENT.md 3.2); or, since 2026-10-23, the look of a
/// body (BODIES.md 3.1), worn by every character of that body the same way, before the
/// frame's.
#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct AvatarEntry {
    /// `rig::frame_index`.
    pub frame: u8,
    /// The model's key (`models/avatars/<key>.glb` in the sources).
    pub key: String,
    /// The body's key (`bodies.toml`) when this is a body's look; `None` for a frame's.
    pub body: Option<String>,
    /// A look worn by whoever names it (a creature, a preset) and by nobody else: made
    /// from `models/creatures/<key>.glb`, it stands in for no frame.
    pub named: bool,
    /// The file under the bundle: `avatars/<frame>.gmm`, or `avatars/<body>.gmm`, or
    /// `avatars/<key>.gmm` for a named one.
    pub file: String,
    pub sha256: [u8; 32],
    pub bytes: u32,
    pub triangles: u32,
    /// The ETC2 variant beside it, when the model has one.
    pub etc2: Option<Variant>,
}

#[derive(Clone, Debug, Default, PartialEq, Encode, Decode)]
pub struct IconEntry {
    pub key: String,
    pub icon: String,
}

/// Whose face `Manifest::face` is asked for: what is known of them, in the order it counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Who<'a> {
    /// The official look the zone names for them (`AvatarEntry.key`): a creature's, a lent
    /// companion's, a trader's.
    pub look: Option<&'a str>,
    /// The kind of creature they are (`CreatureEntry.key`).
    pub creature: Option<&'a str>,
    /// The body they are (`bodies.toml`), for a character.
    pub body: Option<&'a str>,
    /// Their frame (`rig::frame_index`).
    pub frame: Option<u8>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ManifestError {
    #[error("not a manifest")]
    Decode,
    #[error("manifest format {0}; this client reads {MANIFEST_VERSION}")]
    Version(u32),
    #[error("a list is too long")]
    TooMany,
}

impl Manifest {
    pub fn encode(&self) -> Vec<u8> {
        bitcode::encode(self)
    }

    /// The format's number of a manifest's bytes, read without the rest of it (CONTENT.md
    /// 5.2). It is the record's first field in every format, and `bitcode` writes a record
    /// field by field, so the bytes begin with that number as it is written by itself (two,
    /// three or five bytes): the shortest head of the bytes that reads as a number is it.
    fn format_of(bytes: &[u8]) -> Option<u32> {
        (1..=bytes.len().min(5)).find_map(|n| bitcode::decode(&bytes[..n]).ok())
    }

    pub fn decode(bytes: &[u8]) -> Result<Manifest, ManifestError> {
        // The number first: the record of another format is another shape, and read as
        // this format's it is no manifest at all, whatever its number says.
        let format = Self::format_of(bytes).ok_or(ManifestError::Decode)?;
        if format != MANIFEST_VERSION {
            return Err(ManifestError::Version(format));
        }
        let m: Manifest = bitcode::decode(bytes).map_err(|_| ManifestError::Decode)?;
        if [
            m.templates.len(),
            m.materials.len(),
            m.abilities.len(),
            m.creatures.len(),
            m.builds.len(),
            m.props.len(),
            m.avatars.len(),
            m.overlays.len(),
            m.patches.len(),
            m.statuses.len(),
            m.portraits.len(),
            m.atlases.len(),
            m.icons.len(),
            m.sounds.len(),
            m.samples.len(),
            m.inks.len(),
            m.fx.len(),
            m.points.len(),
        ]
        .iter()
        .any(|n| *n > MAX_ENTRIES)
            || m.sounds.iter().any(|s| s.lines.len() > MAX_ENTRIES)
            || m.fx.iter().flat_map(|r| &r.beats).any(|b| {
                b.layers.len() > MAX_ENTRIES || b.layers.iter().any(|l| l.len() > MAX_ENTRIES)
            })
            || m.fx.iter().any(|r| r.beats.len() > MAX_ENTRIES)
        {
            return Err(ManifestError::TooMany);
        }
        Ok(m)
    }

    /// The atlas to draw with at `scale` pixels a dot: the one of that density, else the
    /// densest one under it, else the thinnest there is.
    pub fn atlas(&self, scale: u8) -> Option<&AtlasEntry> {
        self.atlases
            .iter()
            .filter(|a| a.density <= scale.max(1))
            .max_by_key(|a| a.density)
            .or_else(|| self.atlases.iter().min_by_key(|a| a.density))
    }

    /// The icon sheet of `density` texels a dot: that one, else the densest under it, else
    /// the thinnest there is; none in a bundle without pictures.
    pub fn icon_sheet(&self, density: u8) -> Option<&AtlasEntry> {
        self.icons
            .iter()
            .filter(|a| a.density <= density.max(1))
            .max_by_key(|a| a.density)
            .or_else(|| self.icons.iter().min_by_key(|a| a.density))
    }

    pub fn template(&self, key: &str) -> Option<&TemplateEntry> {
        self.templates.iter().find(|t| t.key == key)
    }

    pub fn ability(&self, key: &str) -> Option<&AbilityEntry> {
        self.abilities.iter().find(|a| a.key == key)
    }

    /// A sound set by its key (`AbilityEntry.sound`, or `verb/<verb>`).
    pub fn sound_set(&self, key: &str) -> Option<&SoundSetEntry> {
        self.sounds.iter().find(|s| s.key == key)
    }

    /// An effect recipe by its key (`AbilityEntry.fx`, or `verb/<verb>`).
    pub fn recipe(&self, key: &str) -> Option<&FxEntry> {
        self.fx.iter().find(|r| r.key == key)
    }

    pub fn material(&self, key: &str) -> Option<&MaterialEntry> {
        self.materials.iter().find(|m| m.key == key)
    }

    pub fn prop(&self, key: &str) -> Option<&PropEntry> {
        self.props.iter().find(|p| p.key == key)
    }

    /// The official avatar of a frame (`rig::frame_index`), CONTENT.md 3.2: worn by every
    /// body of the frame without a model of its own, whatever it wears (no armour class
    /// since GEAR.md 12, 2026-10-17).
    pub fn avatar(&self, frame: u8) -> Option<&AvatarEntry> {
        self.avatars
            .iter()
            .find(|a| a.body.is_none() && !a.named && a.frame == frame)
    }

    /// The official avatar a body wears (BODIES.md 3.1, 2026-10-23): its body's look when
    /// the bundle has one, else what stands in for its frame.
    pub fn avatar_of(&self, body: Option<&str>, frame: u8) -> Option<&AvatarEntry> {
        body.and_then(|b| self.avatars.iter().find(|a| a.body.as_deref() == Some(b)))
            .or_else(|| self.stand_in(frame))
    }

    /// The look of a body of this frame that names no other (a creature, a stall's keeper,
    /// a bot without a body): the frame's own row, else its first body's (2026-12-23: a
    /// frame without a row was the grey mannequin's until then).
    pub fn stand_in(&self, frame: u8) -> Option<&AvatarEntry> {
        self.avatar(frame)
            .or_else(|| self.avatars.iter().find(|a| !a.named && a.frame == frame))
    }

    /// An official avatar by its model key (`AvatarEntry.key`).
    pub fn avatar_by_key(&self, key: &str) -> Option<&AvatarEntry> {
        self.avatars.iter().find(|a| a.key == key)
    }

    /// The overlay of an armour's model for a frame (`rig::frame_index`): the frame's cut.
    pub fn overlay(&self, key: &str, frame: u8) -> Option<&OverlayEntry> {
        self.overlays
            .iter()
            .find(|o| o.key == key && o.body.is_none() && o.frame == frame)
    }

    /// The overlay of an armour's model on a body wearing an official avatar (its key):
    /// the cut for that look when the bundle has one, else the frame's.
    pub fn overlay_of(&self, key: &str, body: Option<&str>, frame: u8) -> Option<&OverlayEntry> {
        body.and_then(|b| {
            self.overlays
                .iter()
                .find(|o| o.key == key && o.body.as_deref() == Some(b))
        })
        .or_else(|| self.overlay(key, frame))
    }

    /// The patch of an armour's model for an official avatar (`AvatarEntry.key`).
    pub fn patch(&self, key: &str, body: &str) -> Option<&PatchEntry> {
        self.patches.iter().find(|p| p.key == key && p.body == body)
    }

    pub fn creature(&self, key: &str) -> Option<&CreatureEntry> {
        self.creatures.iter().find(|c| c.key == key)
    }

    pub fn portrait(&self, key: &str) -> Option<&str> {
        self.portraits
            .iter()
            .find(|p| p.key == key)
            .map(|p| p.icon.as_str())
    }

    /// The one rule of whose face is shown (CONTENT.md 5.3, 2026-12-24): the picture of
    /// what stands there as it is drawn, asked in the order it is drawn in. The picture a
    /// creature's row gives; the look the zone names; the creature's own model; the look
    /// of the body; what stands in for the frame. A key the bundle does not know falls
    /// through to the next, as the drawing does. Nothing where nothing is known.
    pub fn face(&self, who: Who<'_>) -> Option<&str> {
        let row = who.creature.and_then(|key| self.creature(key));
        let worn = |key: Option<&str>| self.portrait(key?);
        row.and_then(|c| c.icon.as_deref())
            .or_else(|| worn(who.look))
            .or_else(|| worn(row?.model.as_deref()))
            .or_else(|| worn(Some(&self.avatar_of(who.body, who.frame?)?.key)))
            .or_else(|| {
                let frame = crate::rig::frame_from_index(who.frame?)?;
                worn(Some(crate::rig::frame_name(frame)))
            })
    }

    pub fn status_icon(&self, key: &str) -> Option<&str> {
        self.statuses
            .iter()
            .find(|p| p.key == key)
            .map(|p| p.icon.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::{Beat, Cue};

    #[test]
    fn round_trip_and_the_version_is_checked() {
        let m = Manifest {
            format: MANIFEST_VERSION,
            content_version: 3,
            templates: vec![TemplateEntry {
                key: "sword".into(),
                kind: "weapon".into(),
                model: Some("sword_iron".into()),
                icon: Some("sword".into()),
                held: HELD_RIGHT,
                covers: 0,
                patch: false,
                retired: false,
            }],
            patches: vec![PatchEntry {
                key: "trousers".into(),
                frame: 1,
                body: "striker_mail".into(),
                file: "armour/trousers_striker_mail.gmp".into(),
                sha256: [4; 32],
                bytes: 40_000,
                blocks: 3000,
            }],
            overlays: vec![OverlayEntry {
                key: "cuirass".into(),
                frame: 1,
                body: None,
                file: "armour/cuirass_striker.gmm".into(),
                sha256: [3; 32],
                bytes: 90_000,
                triangles: 1200,
                etc2: None,
            }],
            props: vec![PropEntry {
                key: "sword_iron".into(),
                file: "props/sword_iron.gmm".into(),
                sha256: [7; 32],
                bytes: 1234,
                triangles: 48,
                etc2: None,
            }],
            avatars: vec![
                AvatarEntry {
                    frame: 1,
                    key: "striker_mail".into(),
                    body: None,
                    named: false,
                    file: "avatars/striker.gmm".into(),
                    sha256: [9; 32],
                    bytes: 415_970,
                    triangles: 2946,
                    etc2: None,
                },
                AvatarEntry {
                    frame: 0,
                    key: "warden".into(),
                    named: true,
                    file: "avatars/warden.gmm".into(),
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        let m = Manifest {
            sounds: vec![SoundSetEntry {
                key: "verb/melee_arc".into(),
                lines: vec![SoundLine {
                    beat: Beat::Strike as u8,
                    patch: Cue::Swing as u8,
                    pitch: 100,
                    vary: 8,
                    gain: 100,
                    stop: vec![Beat::Cut as u8],
                    layer: Some(SoundLayer {
                        patch: Cue::Dash as u8,
                        pitch: 80,
                        gain: 45,
                    }),
                    sample: Some(SoundSample {
                        name: 0,
                        pitch: 110,
                        gain: 40,
                    }),
                    ..Default::default()
                }],
            }],
            samples: vec!["sword_swing".into()],
            ..m
        };
        let m = Manifest {
            inks: vec![InkEntry {
                key: "fire".into(),
                core: [1.0, 0.716, 0.262],
                main: [0.871, 0.141, 0.010],
                edge: [0.262, 0.013, 0.003],
            }],
            fx: vec![FxEntry {
                key: "firebolt".into(),
                like: Some("verb/projectile".into()),
                beats: vec![FxBeatEntry {
                    beat: "impact".into(),
                    lasts: Some("0.3".into()),
                    layers: vec![vec![
                        FxField {
                            name: "shape".into(),
                            value: "glint".into(),
                        },
                        FxField {
                            name: "ink".into(),
                            value: "fire.C".into(),
                        },
                    ]],
                }],
            }],
            ..m
        };
        let bytes = m.encode();
        assert_eq!(Manifest::decode(&bytes).unwrap(), m);
        assert_eq!(
            m.recipe("firebolt").map(|r| r.beats[0].layers[0].len()),
            Some(2)
        );
        assert!(m.recipe("fireball").is_none());
        assert_eq!(
            m.sound_set("verb/melee_arc").map(|s| s.lines[0].vary),
            Some(8)
        );
        assert!(m.sound_set("firebolt").is_none());
        assert_eq!(
            m.template("sword").unwrap().model.as_deref(),
            Some("sword_iron")
        );
        assert!(m.template("axe").is_none());
        assert_eq!(
            m.avatar(1).map(|a| a.file.as_str()),
            Some("avatars/striker.gmm")
        );
        assert!(m.avatar(2).is_none());
        // A named look is whoever's names it, and stands in for nobody of its frame.
        assert!(m.avatar(0).is_none() && m.stand_in(0).is_none());
        assert!(m.avatar_by_key("warden").is_some());
        assert_eq!(
            m.overlay("cuirass", 1).map(|o| o.file.as_str()),
            Some("armour/cuirass_striker.gmm")
        );
        assert!(m.overlay("cuirass", 0).is_none() && m.overlay("robe", 1).is_none());
        assert_eq!(
            m.patch("trousers", "striker_mail").map(|p| p.file.as_str()),
            Some("armour/trousers_striker_mail.gmp")
        );
        assert!(m.patch("trousers", "caster_cloth").is_none());
        let old = Manifest {
            format: 0,
            ..m.clone()
        };
        assert_eq!(
            Manifest::decode(&old.encode()),
            Err(ManifestError::Version(0))
        );
        assert_eq!(Manifest::decode(b"junk"), Err(ManifestError::Decode));
    }

    /// The manifest as format 9 had it (before the sound sets): every list but `sounds`.
    #[derive(Encode)]
    struct Manifest9 {
        format: u32,
        content_version: u32,
        templates: Vec<TemplateEntry>,
        materials: Vec<MaterialEntry>,
        abilities: Vec<AbilityEntry>,
        creatures: Vec<CreatureEntry>,
        builds: Vec<BuildEntry>,
        props: Vec<PropEntry>,
        avatars: Vec<AvatarEntry>,
        overlays: Vec<OverlayEntry>,
        patches: Vec<PatchEntry>,
        statuses: Vec<IconEntry>,
        portraits: Vec<IconEntry>,
        atlases: Vec<AtlasEntry>,
        clips: Option<ClipsEntry>,
        icons: Vec<AtlasEntry>,
    }

    /// CONTENT.md 5.2 (the first review's M2, 2026-12-24): a manifest of another format is
    /// refused as that, by its number and this client's, whatever the rest of it is: the
    /// number is read before the record is. It was "not a manifest": the whole record was
    /// read as this format's first, which a file of another shape never is.
    #[test]
    fn a_manifest_of_another_format_says_which() {
        let m = Manifest {
            format: MANIFEST_VERSION,
            content_version: 59,
            templates: vec![TemplateEntry {
                key: "sword".into(),
                ..Default::default()
            }],
            statuses: vec![IconEntry {
                key: "burn".into(),
                icon: "status/burn".into(),
            }],
            sounds: vec![SoundSetEntry {
                key: "verb/melee_arc".into(),
                lines: vec![SoundLine::default()],
            }],
            ..Default::default()
        };
        assert_eq!(Manifest::decode(&m.encode()).as_ref(), Ok(&m));
        // The format before: the same content without the sounds.
        let nine = Manifest9 {
            format: 9,
            content_version: m.content_version,
            templates: m.templates.clone(),
            materials: m.materials.clone(),
            abilities: m.abilities.clone(),
            creatures: m.creatures.clone(),
            builds: m.builds.clone(),
            props: m.props.clone(),
            avatars: m.avatars.clone(),
            overlays: m.overlays.clone(),
            patches: m.patches.clone(),
            statuses: m.statuses.clone(),
            portraits: m.portraits.clone(),
            atlases: m.atlases.clone(),
            clips: m.clips.clone(),
            icons: m.icons.clone(),
        };
        let refused = Manifest::decode(&bitcode::encode(&nine));
        assert_eq!(refused, Err(ManifestError::Version(9)));
        let said = refused.unwrap_err().to_string();
        let this = MANIFEST_VERSION.to_string();
        assert!(said.contains('9') && said.contains(&this), "{said}");
        // A format to come: this one's record and one more table after the sounds.
        let next = Manifest {
            format: MANIFEST_VERSION + 1,
            ..m.clone()
        };
        let after = bitcode::encode(&(next, m.sounds.clone()));
        assert_eq!(
            Manifest::decode(&after),
            Err(ManifestError::Version(MANIFEST_VERSION + 1))
        );
        // A number of any size is read: bitcode writes it in one, two or four bytes.
        for format in [0, 255, 256, 65_535, 65_536, u32::MAX] {
            let other = bitcode::encode(&(format, m.sounds.clone()));
            assert_eq!(
                Manifest::decode(&other),
                Err(ManifestError::Version(format))
            );
        }
        // No number at its head, or this format's number and not its record: no manifest.
        assert_eq!(Manifest::decode(b""), Err(ManifestError::Decode));
        assert_eq!(Manifest::decode(b"junk"), Err(ManifestError::Decode));
        let cut = &m.encode()[..8];
        assert_eq!(Manifest::decode(cut), Err(ManifestError::Decode));
    }

    /// CONTENT.md 5.3: the face is that of what stands there as it is drawn. The boss of
    /// the review of 2026-12-24 was a colossus of no body, so he had the brute's.
    #[test]
    fn a_face_is_the_look_s_then_the_creature_s_then_the_body_s_then_the_frame_s() {
        let look = |frame, key: &str, body: Option<&str>, named| AvatarEntry {
            frame,
            key: key.into(),
            body: body.map(str::to_string),
            named,
            ..Default::default()
        };
        let row = |key: &str, model: Option<&str>, icon: Option<&str>| CreatureEntry {
            key: key.into(),
            model: model.map(str::to_string),
            icon: icon.map(str::to_string),
            ..Default::default()
        };
        let portrait = |key: &str| IconEntry {
            key: key.into(),
            icon: format!("portrait/{key}"),
        };
        let m = Manifest {
            avatars: vec![
                look(1, "striker_mail", None, false),
                look(0, "brute", Some("brute"), false),
                look(1, "huntress", Some("huntress"), false),
                look(0, "warden", None, true),
                look(1, "armourer", None, true),
            ],
            creatures: vec![
                row("warden", Some("warden"), None),
                row("wolf", Some("warden"), Some("wolf_face")),
                row("ghost", None, None),
            ],
            portraits: ["striker_mail", "brute", "huntress", "warden", "armourer"]
                .map(portrait)
                .into_iter()
                .chain([IconEntry {
                    key: "caster".into(),
                    icon: "portrait/caster".into(),
                }])
                .collect(),
            ..Default::default()
        };
        let who = |look, creature, body, frame| {
            m.face(Who {
                look,
                creature,
                body,
                frame: Some(frame),
            })
        };
        // The Warden, by the look the zone names and by his kind alone.
        assert_eq!(
            who(Some("warden"), Some("warden"), None, 0),
            Some("portrait/warden")
        );
        assert_eq!(who(None, Some("warden"), None, 0), Some("portrait/warden"));
        // A trader: a character of a body, drawn as the look the zone says.
        assert_eq!(
            who(Some("armourer"), None, Some("brute"), 0),
            Some("portrait/armourer")
        );
        // A picture a creature's row gives is its face, whatever it is drawn in.
        assert_eq!(
            who(Some("warden"), Some("wolf"), None, 0),
            Some("wolf_face")
        );
        // A person has the face of their body; a creature of no look its frame's.
        assert_eq!(
            who(None, None, Some("huntress"), 1),
            Some("portrait/huntress")
        );
        assert_eq!(who(None, Some("ghost"), None, 0), Some("portrait/brute"));
        // A look, a kind and a body this bundle does not know fall through as the drawing.
        assert_eq!(
            who(Some("new"), Some("newer"), Some("newest"), 1),
            Some("portrait/striker_mail")
        );
        // A frame nothing stands in for: the mannequin's face, when there is one.
        assert_eq!(who(None, None, None, 2), Some("portrait/caster"));
        assert_eq!(who(None, None, None, 3), None);
        assert_eq!(m.face(Who::default()), None);
    }
}
