//! The effect recipes as the client draws by them (LOOK.md 13.14, FEEL.md 4): the
//! manifest's recipes read once (`gm_model::fx`, the reader the content check reads with),
//! resolved for the zone's pack (by its abilities' keys) and the own kit (by its slots), and
//! the interpreter that draws a beat's layers with the shapes of `FxMesh`. For each beat the
//! recipe is the one the ability's row names, else the recipe of the verb that makes the
//! beat (`verb/<verb>`, the look of before the table). A client without a manifest knows no
//! recipe and draws no ability's beat (CONTENT.md 1.4).
//!
//! The interpreter's arithmetic is the code's it replaced, operation for operation: the
//! verbs' recipes draw what `fx.rs` drew, to the bit (`fx/pin.rs`).

use glam::Vec3;
use gm_core::build::{ContentPack, Kit};
use gm_core::vocab::{DamageType, Verb};
use gm_model::fx::{Anchor, Arc, BEATS, Beat, Chosen, Inner, Layer, Row, Shape, Term, Tone};
use gm_model::manifest::Manifest;
use gm_model::sound::{VERBS, verb_index};

use super::{FxMesh, Rgba, Side};

/// The verbs, as `gm_model::sound::VERBS` counts them.
pub const MELEE: u8 = 0;
pub const PROJECTILE: u8 = 1;
pub const AREA: u8 = 2;

/// Whose a beat is: an ability of the zone's pack (`acting`: its id, from 1), a slot of the
/// own kit, a recipe by its place in the table (the offline crowd's, a test's), or nobody
/// known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Of {
    Pack(u16),
    Kit(u8),
    Recipe(u16),
    #[default]
    Unknown,
}

impl Of {
    /// A sample's `acting`: 0 is nobody.
    pub fn acting(id: u16) -> Of {
        if id == 0 { Of::Unknown } else { Of::Pack(id) }
    }
}

/// The verb a beat is drawn by when its ability's row names no recipe: the verb of the
/// thing that makes it (a blow, a bolt, an area), or the ability's own first verb (a cast,
/// the word of a hit) and this one when the ability is not known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maker {
    Verb(u8),
    First(u8),
}

/// An ink's three tones, as a vertex takes them.
type Tones = [[f32; 3]; 3];

/// Where a layer's colour comes from: an ink of the table, or one chosen by what is drawn.
#[derive(Clone, Copy, Debug)]
enum Colour {
    Fixed([f32; 3]),
    Chosen(Chosen, Tone),
}

/// A layer ready to draw.
#[derive(Clone, Debug)]
struct Drawn {
    layer: Layer,
    colour: [Colour; 2],
}

/// What a beat of a recipe draws: its layers in order, and a moment's time.
#[derive(Clone, Debug, Default)]
struct Look {
    layers: Vec<Drawn>,
    lasts: Option<Term>,
}

/// What the client knows of an ability of the zone's pack: its row's own recipe, the verb
/// of its first step, the kind of its first damage, and its bolt's size.
#[derive(Clone, Copy, Debug)]
struct Known {
    recipe: Option<u16>,
    verb: u8,
    damage: Option<DamageType>,
    radius: f32,
}

/// What a beat is drawn for: whose it is, whether its area hurts, the kind of its damage
/// (none: the ability is not known).
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    pub side: Side,
    pub harmful: bool,
    pub damage: Option<DamageType>,
}

/// Where a beat's layers stand: the acting body (its feet, how far over them its chest is,
/// its facing), or a point (a bolt, where one ended or an area lies, where a blow landed)
/// with a bolt's way and how far it has flown.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub feet: Vec3,
    pub chest: f32,
    pub yaw: f32,
    pub at: Vec3,
    pub vel: Vec3,
    pub flown: f32,
}

/// The recipes a client knows, and what it knows of the pack and its own kit.
#[derive(Clone, Debug, Default)]
pub struct Book {
    /// Every beat of every recipe that has layers.
    looks: Vec<Look>,
    /// Every recipe's beats, its own and those of the recipes it is like: a place in `looks`.
    recipes: Vec<[Option<u16>; BEATS]>,
    keys: Vec<String>,
    /// The recipe of each verb (`verb/<verb>`).
    verbs: [Option<u16>; VERBS.len()],
    /// The inks that are chosen, by `Chosen` and its case.
    chosen: [Vec<Tones>; 4],
    /// The zone's pack, by `acting - 1`.
    pack: Vec<Known>,
    /// The own kit's slots: the pack's id of each.
    kit: Vec<u16>,
}

const WHITE: Tones = [[1.0; 3]; 3];

impl Book {
    /// The manifest's recipes, resolved for the zone's pack when there is one. A layer this
    /// client cannot read (a newer table's shape or field, an ink the manifest has not) is
    /// left out: it draws what it knows.
    pub fn new(manifest: Option<&Manifest>, pack: Option<&ContentPack>) -> Book {
        let mut book = Book::default();
        let Some(m) = manifest else {
            return book;
        };
        let tones = |key: &str| -> Option<Tones> {
            let ink = m.inks.iter().find(|i| i.key == key)?;
            Some([ink.core, ink.main, ink.edge])
        };
        for (i, chosen) in Chosen::ALL.into_iter().enumerate() {
            book.chosen[i] = chosen
                .inks()
                .iter()
                .map(|key| tones(key).unwrap_or(WHITE))
                .collect();
        }
        for recipe in &m.fx {
            let mut beats = [None; BEATS];
            for b in &recipe.beats {
                let Some(beat) = Beat::named(&b.beat) else {
                    continue;
                };
                let lasts = b
                    .lasts
                    .as_deref()
                    .and_then(|text| gm_model::fx::lasts(text, beat).ok());
                if lasts.is_none() != beat.lasting() {
                    continue;
                }
                let layers = b.layers.iter().filter_map(|fields| {
                    let fields: Vec<(&str, &str)> = fields
                        .iter()
                        .map(|f| (f.name.as_str(), f.value.as_str()))
                        .collect();
                    let layer = Layer::parse(&fields, beat, lasts.is_some()).ok()?;
                    let colour = |i: usize| -> Option<Colour> {
                        let ink = &layer.ink[i];
                        Some(match ink.chosen {
                            Some(chosen) => Colour::Chosen(chosen, ink.tone),
                            None => Colour::Fixed(tones(&ink.key)?[ink.tone as usize]),
                        })
                    };
                    let colour = [colour(0)?, colour(1)?];
                    Some(Drawn { layer, colour })
                });
                let look = Look {
                    layers: layers.collect(),
                    lasts,
                };
                if book.looks.len() < u16::MAX as usize {
                    beats[beat as usize] = Some(book.looks.len() as u16);
                    book.looks.push(look);
                }
            }
            book.recipes.push(beats);
            book.keys.push(recipe.key.clone());
        }
        // A recipe has the beats of the recipe it is like where it has none of its own.
        let index = |key: &str| m.fx.iter().position(|r| r.key == key);
        for i in 0..book.recipes.len() {
            let mut at = i;
            for _ in 0..4 {
                let Some(like) = m.fx[at].like.as_deref().and_then(index) else {
                    break;
                };
                for b in 0..BEATS {
                    book.recipes[i][b] = book.recipes[i][b].or(book.recipes[like][b]);
                }
                at = like;
            }
        }
        for (v, name) in VERBS.iter().enumerate() {
            book.verbs[v] = index(&format!("verb/{name}")).map(|i| i as u16);
        }
        if let Some(pack) = pack {
            book.pack = pack
                .abilities
                .iter()
                .map(|d| {
                    let verbs = || d.ability.steps.iter().map(|s| &s.verb);
                    let bolt = verbs().find_map(|v| match v {
                        Verb::Projectile(p) => Some(p),
                        _ => None,
                    });
                    Known {
                        recipe: m
                            .ability(&d.key)
                            .and_then(|a| a.fx.as_deref())
                            .and_then(index)
                            .map(|i| i as u16),
                        verb: verbs().next().map_or(PROJECTILE, |v| verb_index(v) as u8),
                        damage: bolt.map(|p| p.damage.dtype).or_else(|| {
                            verbs().find_map(|v| match v {
                                Verb::MeleeArc(arc) => Some(arc.damage.dtype),
                                Verb::AreaEffect(area) => area.damage.map(|d| d.dtype),
                                _ => None,
                            })
                        }),
                        radius: bolt.map_or(0.0, |p| p.radius),
                    }
                })
                .collect();
        }
        book
    }

    /// The own kit, by the pack's ids of its slots; cheap when it has not changed.
    pub fn kit(&mut self, kit: &Kit) {
        if !self
            .kit
            .iter()
            .copied()
            .eq(kit.abilities.iter().map(|a| a.id.0))
        {
            self.kit = kit.abilities.iter().map(|a| a.id.0).collect();
        }
    }

    /// A recipe by its key, as whose a beat is.
    pub fn recipe(&self, key: &str) -> Of {
        match self.keys.iter().position(|k| k == key) {
            Some(i) => Of::Recipe(i as u16),
            None => Of::Unknown,
        }
    }

    fn known(&self, of: Of) -> Option<&Known> {
        let id = match of {
            Of::Pack(id) => id,
            Of::Kit(slot) => *self.kit.get(slot as usize)?,
            Of::Recipe(_) | Of::Unknown => return None,
        };
        self.pack.get((id as usize).checked_sub(1)?)
    }

    /// The verb of an ability's first step, when the client knows the ability.
    pub fn verb(&self, of: Of) -> Option<u8> {
        self.known(of).map(|k| k.verb)
    }

    /// Whether the ability's row names a recipe of its own.
    pub fn named(&self, of: Of) -> bool {
        matches!(of, Of::Recipe(_)) || self.known(of).is_some_and(|k| k.recipe.is_some())
    }

    /// The kind of the ability's damage and its bolt's size, when the client knows them.
    pub fn bolt(&self, of: Of) -> (Option<DamageType>, f32) {
        self.known(of).map_or((None, 0.0), |k| (k.damage, k.radius))
    }

    /// What `beat` draws for `of`, as a place among the book's looks: its row's recipe's,
    /// else that of the verb that makes it; nothing where the recipe has no layers for the
    /// beat.
    pub fn find(&self, of: Of, beat: Beat, maker: Maker) -> Option<u16> {
        let known = self.known(of);
        let recipe = match (of, known.and_then(|k| k.recipe)) {
            (Of::Recipe(i), _) => i,
            (_, Some(recipe)) => recipe,
            _ => {
                let verb = match maker {
                    Maker::Verb(v) => v,
                    Maker::First(otherwise) => known.map_or(otherwise, |k| k.verb),
                };
                (*self.verbs.get(verb as usize)?)?
            }
        };
        *self.recipes.get(recipe as usize)?.get(beat as usize)?
    }

    /// How long a moment of the look stays, for the row's times.
    pub fn lasts(&self, look: u16, row: &Row) -> f32 {
        self.looks
            .get(look as usize)
            .and_then(|l| l.lasts)
            .map_or(0.0, |t| t.at(row, 0.0, 0.0))
    }

    /// The tones of an ink chosen by what is drawn.
    fn tones(&self, chosen: Chosen, ctx: &Ctx) -> &Tones {
        let case = match chosen {
            Chosen::Side => match ctx.side {
                Side::Own => 0,
                Side::Friend => 1,
                Side::Foe => 2,
            },
            Chosen::Intent => usize::from(!ctx.harmful),
            // The elements in `DamageType`'s order after the three kinds of a blow; then
            // steel for a blow, then the bolt of which nothing is known.
            Chosen::Aspect => match ctx.damage {
                Some(d) if (d as usize) >= gm_model::fx::KINDS => d as usize - gm_model::fx::KINDS,
                Some(_) => 6,
                None => 7,
            },
            Chosen::Element => ctx.damage.map_or(0, |d| d as usize),
        };
        self.chosen[chosen as usize].get(case).unwrap_or(&WHITE)
    }

    /// The recipes of the committed bundle, for tests: what a client reads at start.
    #[cfg(test)]
    pub fn shipped(pack: Option<&ContentPack>) -> Book {
        Book::new(Some(&shipped_manifest()), pack)
    }

    /// One beat drawn: its layers in order, for the row's numbers, at the beat's time `t`
    /// (`own`: the beat's own span, in seconds).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        look: u16,
        place: &Place,
        row: &Row,
        t: f32,
        own: f32,
        ctx: &Ctx,
        eye: Vec3,
        mesh: &mut FxMesh,
    ) {
        let side = 1
            << match ctx.side {
                Side::Own => 0,
                Side::Friend => 1,
                Side::Foe => 2,
            };
        let Some(look) = self.looks.get(look as usize) else {
            return;
        };
        for d in &look.layers {
            let l = &d.layer;
            if l.sides & side == 0 {
                continue;
            }
            let fade = l.fade.map(|f| f.at(row, t, own));
            if fade.is_some_and(|f| f <= 0.0) {
                continue;
            }
            let rgb = |i: usize| -> [f32; 3] {
                match d.colour[i] {
                    Colour::Fixed(rgb) => rgb,
                    Colour::Chosen(chosen, tone) => self.tones(chosen, ctx)[tone as usize],
                }
            };
            // A colour of the layer at so much of its strength (`taper * fade`, 1 without).
            let ink = |i: usize, k: f32| -> Rgba {
                let c = rgb(i);
                [c[0], c[1], c[2], (k * l.alpha[i]).clamp(0.0, 1.0)]
            };
            let whole = fade.unwrap_or(1.0);
            let anchor = match l.at {
                Anchor::Feet => place.feet,
                Anchor::Chest => place.feet + Vec3::Z * place.chest,
                Anchor::Bolt | Anchor::Impact | Anchor::Hit => place.at,
            };
            let at = if l.lift[0] != 0.0 {
                anchor + Vec3::Z * l.lift[0]
            } else {
                anchor
            };
            let centre = if l.lift[1] != 0.0 {
                at + Vec3::Z * l.lift[1]
            } else {
                at
            };
            let value = |term: &Term| term.at(row, t, own);
            let half = row.arc_deg * 0.5;
            let angles = || match (l.arc, &l.sweep) {
                (Arc::Round, _) => (0.0, 360.0),
                (Arc::Row, None) => (place.yaw - half, place.yaw + half),
                (Arc::Row, Some(sweep)) => (
                    place.yaw - half,
                    place.yaw - half + row.arc_deg * value(sweep),
                ),
            };
            match l.shape {
                Shape::Sector => {
                    let r = value(&l.r);
                    let r0 = match &l.inner {
                        Inner::Centre => 0.0,
                        Inner::Radius(r0) => value(r0),
                        Inner::Width(width) => (r - value(width)).max(0.0),
                    };
                    match l.taper {
                        None => {
                            mesh.sector(centre, angles(), (r0, r), ink(0, whole), ink(1, whole))
                        }
                        Some([lo, hi]) => mesh.sector_with(centre, angles(), (r0, r), |u| {
                            let k = (lo + hi * u * u) * whole;
                            (ink(0, k), ink(1, k))
                        }),
                    }
                }
                Shape::Band => {
                    let (r, z) = (value(&l.r), (value(&l.z[0]), value(&l.z[1])));
                    let [lo, hi] = l.taper.unwrap_or([1.0, 0.0]);
                    mesh.band_with(centre, angles(), r, z, |u| {
                        let k = if l.taper.is_some() {
                            (lo + hi * u * u) * whole
                        } else {
                            whole
                        };
                        (ink(0, k), ink(1, k))
                    });
                }
                Shape::Edges => {
                    let (len, width, colour) = (value(&l.r), value(&l.width), ink(0, whole));
                    for a in [place.yaw - half, place.yaw + half] {
                        let (sin, cos) = a.to_radians().sin_cos();
                        mesh.line(
                            centre,
                            at + Vec3::new(cos * len, sin * len, l.lift[1]),
                            width,
                            colour,
                        );
                    }
                }
                Shape::Wall => mesh.wall(
                    centre,
                    value(&l.r),
                    value(&l.height),
                    ink(0, whole),
                    ink(1, whole),
                ),
                Shape::Glint => mesh.glint(centre, value(&l.r), eye, ink(0, whole)),
                Shape::Trail => {
                    let speed = place.vel.length();
                    let length = value(&l.length).min(place.flown);
                    if speed > 1.0 && length > 1.0 {
                        let tail = centre - place.vel / speed * length;
                        mesh.streak(
                            tail,
                            centre,
                            value(&l.half),
                            eye,
                            ink(0, whole),
                            ink(1, whole),
                        );
                    }
                }
                Shape::Rays => {
                    let (r, half) = (value(&l.r), value(&l.half));
                    for k in 0..l.n {
                        let a = k as f32 * std::f32::consts::TAU / l.n as f32 + l.turn;
                        let to = (eye - centre).normalize_or(Vec3::X);
                        let right = to.cross(Vec3::Z).normalize_or(Vec3::Y);
                        let up = right.cross(to);
                        let dir = right * a.cos() + up * a.sin();
                        mesh.streak(
                            centre + dir * r * l.from,
                            centre + dir * r,
                            half,
                            eye,
                            ink(0, whole),
                            ink(1, whole),
                        );
                    }
                }
            }
        }
    }
}

/// The committed bundle's manifest, for tests.
#[cfg(test)]
pub fn shipped_manifest() -> Manifest {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/built/content/manifest.gmc"
    );
    let bytes = std::fs::read(path).expect("the committed bundle's manifest");
    Manifest::decode(&bytes).expect("a manifest this client reads")
}

#[cfg(test)]
pub(crate) mod tests {
    use gm_core::sim::{anim, test_content};
    use gm_core::tick::TickRate;
    use gm_model::manifest::{FxBeatEntry, FxEntry, FxField, InkEntry};

    use super::super::{Effects, Fighter, FxVertex, Swing};
    use super::*;

    const DT: f32 = 1.0 / 64.0;

    fn beat(name: &str, lasts: Option<&str>, layers: &[&[(&str, &str)]]) -> FxBeatEntry {
        let field = |(name, value): &(&str, &str)| FxField {
            name: name.to_string(),
            value: value.to_string(),
        };
        FxBeatEntry {
            beat: name.into(),
            lasts: lasts.map(str::to_string),
            layers: layers
                .iter()
                .map(|l| l.iter().map(field).collect())
                .collect(),
        }
    }

    /// The ink a test recipe is drawn in for a kind of damage: its place in `DAMAGES`.
    fn ink_of(damage: usize, tone: usize) -> [f32; 3] {
        [damage as f32 / 10.0, tone as f32 / 4.0, 0.5]
    }

    /// Test content (as the repository's tests make theirs, no real row changed): the
    /// committed bundle's manifest with the identity's inks named, a recipe of its own for
    /// the Sword (a glint at the chest that grows with its wind-up, a wall at its reach
    /// when it strikes, a small glint where it lands) and one for the Firebolt (a glint at
    /// the chest while it is cast, a head and nothing else in flight; a hit as its verb's),
    /// and the Hammer's none.
    pub(crate) fn own_recipes() -> Manifest {
        let mut m = shipped_manifest();
        for (i, key) in gm_model::fx::DAMAGES.into_iter().enumerate() {
            m.inks.push(InkEntry {
                key: key.into(),
                core: ink_of(i, 0),
                main: ink_of(i, 1),
                edge: ink_of(i, 2),
            });
        }
        let glint = |at: &'static str, r: &'static str, ink: &'static str| {
            vec![("shape", "glint"), ("at", at), ("r", r), ("ink", ink)]
        };
        m.fx.push(FxEntry {
            key: "test/blade".into(),
            like: None,
            beats: vec![
                beat("windup", None, &[&glint("chest", "0 -> reach", "element")]),
                beat(
                    "strike",
                    Some("0.5"),
                    &[&[
                        ("shape", "wall"),
                        ("at", "feet"),
                        ("r", "reach"),
                        ("height", "8"),
                        ("ink", "element.C"),
                    ]],
                ),
                beat("hit", Some("0.1"), &[&glint("hit", "7", "element.E")]),
            ],
        });
        m.fx.push(FxEntry {
            key: "test/bolt".into(),
            like: Some("verb/projectile".into()),
            beats: vec![
                beat("cast", None, &[&glint("chest", "2 -> 6 in", "element")]),
                beat("travel", None, &[&glint("bolt", "2 x radius", "element.C")]),
            ],
        });
        for (key, recipe) in [("sword", "test/blade"), ("firebolt", "test/bolt")] {
            m.abilities
                .iter_mut()
                .find(|a| a.key == key)
                .expect("a row of the content")
                .fx = Some(recipe.into());
        }
        m
    }

    const SWORD: Swing = Swing {
        reach: 72.0,
        arc_deg: 90.0,
        windup: 0.15,
        active: 0.06,
    };
    const EYE: Vec3 = Vec3::new(0.0, -300.0, 60.0);

    fn body(key: u32, stance: u8, swing: Option<Swing>) -> Fighter {
        Fighter {
            key,
            feet: Vec3::new(100.0, 50.0, 0.0),
            chest: 32.0,
            yaw: 90.0,
            anim: stance,
            swing,
            side: Side::Foe,
            health: None,
        }
    }

    /// One frame of a body acting `of`: what it drew.
    fn frame(fx: &mut Effects, f: &Fighter, of: Of, cast: f32) -> Vec<FxVertex> {
        let mut mesh = FxMesh::default();
        fx.begin(DT);
        fx.acting(f.key, of, cast);
        fx.fighter(f, &mut mesh);
        fx.draw(EYE, &mut mesh);
        fx.end();
        mesh.verts
    }

    /// The colour of every vertex, when they are all of one.
    fn colour(verts: &[FxVertex]) -> [f32; 3] {
        let c = verts[0].color;
        assert!(verts.iter().all(|v| v.color[..3] == c[..3]), "one ink");
        [c[0], c[1], c[2]]
    }

    /// How far the furthest vertex is from `at`.
    fn reach_of(verts: &[FxVertex], at: Vec3) -> f32 {
        let far = verts.iter().map(|v| (Vec3::from(v.pos) - at).length());
        far.fold(0.0, f32::max)
    }

    /// FEEL.md 4, LOOK.md 13.14 (AP8's proof): a row that names a recipe of its own is drawn
    /// by it, beat by beat, from the row's own numbers and in its damage's ink: another
    /// body's blow and the own body's, a cast, the bolt of whoever last cast it (in its
    /// element, where until now only one's own bolt was), the word of its hit. A row that
    /// names none (the Hammer) is drawn by its verb's recipe, as before.
    #[test]
    fn a_row_that_names_a_recipe_is_drawn_by_it() {
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| Of::acting(pack.find(key).expect("in the test pack") + 1);
        let mut fx = Effects::default();
        fx.know(Some(&own_recipes()), Some(&pack));
        let chest = Vec3::new(100.0, 50.0, 32.0);
        let (slash, fire) = (0, 3);
        // Another body's Sword: its wind-up is the recipe's glint at the chest, grown with
        // the wind-up to the row's reach, in slash's ink; nothing on the floor.
        frame(&mut fx, &body(2, anim::IDLE, None), Of::Unknown, 0.0);
        let mut last = Vec::new();
        for _ in 0..12 {
            last = frame(
                &mut fx,
                &body(2, anim::WINDUP, Some(SWORD)),
                id("sword"),
                0.0,
            );
            assert_eq!(last.len(), 12, "a glint, and no wedge");
        }
        assert_eq!(colour(&last[..1]), ink_of(slash, 1));
        assert!((reach_of(&last, chest) - SWORD.reach).abs() < 0.01);
        // Its strike: the recipe's wall at the reach, for the recipe's half second.
        let struck = frame(
            &mut fx,
            &body(2, anim::SWING, Some(SWORD)),
            id("sword"),
            0.0,
        );
        assert_eq!(struck.len(), 144, "a wall of 24 segments, and no slash");
        assert_eq!(colour(&struck), ink_of(slash, 0));
        for v in &struck {
            let p = Vec3::from(v.pos) - Vec3::new(100.0, 50.0, 0.0);
            assert!((p.truncate().length() - SWORD.reach).abs() < 0.01 && p.z <= 8.0);
        }
        let mut frames = 0;
        while !frame(&mut fx, &body(2, anim::IDLE, None), Of::Unknown, 0.0).is_empty() {
            frames += 1;
        }
        assert_eq!(
            frames, 31,
            "0.5 s at 64 frames a second, after the strike's own"
        );
        // The Hammer names none: its wind-up is the melee arc's wedge on the floor.
        let wedge = frame(
            &mut fx,
            &body(3, anim::WINDUP, Some(SWORD)),
            id("hammer"),
            0.0,
        );
        assert!(wedge.len() > 100 && wedge.iter().all(|v| v.pos[2] < 2.0));
        // The word of the Sword's hit: the recipe's small glint; of the Hammer's, the spark.
        let hit = |fx: &mut Effects, by: u32| {
            let mut mesh = FxMesh::default();
            fx.begin(DT);
            fx.hit_of(by);
            fx.seen_hit(chest, 9, 5);
            fx.draw(EYE, &mut mesh);
            fx.end();
            mesh.verts
        };
        let mut own = Effects::default();
        own.know(Some(&own_recipes()), Some(&pack));
        frame(
            &mut own,
            &body(2, anim::WINDUP, Some(SWORD)),
            id("sword"),
            0.0,
        );
        let glint = hit(&mut own, 2);
        assert_eq!((glint.len(), colour(&glint[..1])), (12, ink_of(slash, 2)));
        assert!((reach_of(&glint, chest) - 7.0).abs() < 0.01);
        let mut plain = Effects::default();
        plain.know(Some(&own_recipes()), Some(&pack));
        frame(&mut plain, &body(3, anim::IDLE, None), id("hammer"), 0.0);
        assert_eq!(
            hit(&mut plain, 3).len(),
            12 + 6 * 6,
            "the spark and its six rays"
        );
        // A caster's Firebolt: the cast's glint at the chest, growing over the cast.
        let cast = 0.2;
        let mut caster = Effects::default();
        caster.know(Some(&own_recipes()), Some(&pack));
        frame(&mut caster, &body(4, anim::IDLE, None), Of::Unknown, 0.0);
        let first = frame(
            &mut caster,
            &body(4, anim::CAST, None),
            id("firebolt"),
            cast,
        );
        assert_eq!((first.len(), colour(&first[..1])), (12, ink_of(fire, 1)));
        assert!((reach_of(&first, chest) - 2.0).abs() < 0.01);
        for _ in 0..13 {
            last = frame(
                &mut caster,
                &body(4, anim::CAST, None),
                id("firebolt"),
                cast,
            );
        }
        assert!(
            (reach_of(&last, chest) - 6.0).abs() < 0.01,
            "grown by its release"
        );
        // Its bolt, which the wire does not name: drawn by what its owner last acted, at
        // the row's own size, in fire's ink; the bolt of somebody who cast nothing known is
        // the plain one.
        let radius = match pack.abilities[pack.find("firebolt").unwrap() as usize]
            .ability
            .steps[0]
            .verb
        {
            Verb::Projectile(ref p) => p.radius,
            _ => panic!("the firebolt is a bolt"),
        };
        let (size, by) = caster.bolt_of(4, Side::Foe);
        assert_eq!(
            (size, by.of, by.damage),
            (radius, id("firebolt"), Some(DamageType::Fire))
        );
        let mut mesh = FxMesh::default();
        let at = Vec3::new(300.0, 0.0, 40.0);
        caster.begin(DT);
        caster.projectile(40, at, Vec3::X * 900.0, size, by, EYE, &mut mesh);
        caster.projectile(41, at, Vec3::X * 900.0, size, by, EYE, &mut mesh);
        assert_eq!(mesh.verts.len(), 24, "a head each, and no streak or halo");
        assert_eq!(colour(&mesh.verts[..1]), ink_of(fire, 0));
        assert!((reach_of(&mesh.verts, at) - 2.0 * radius).abs() < 0.01);
        let (size, by) = caster.bolt_of(77, Side::Foe);
        assert_eq!((size, by.of, by.damage), (3.0, Of::Unknown, None));
        // The own body's Sword, by its kit's slot: the same recipe.
        let sheet = test_content::phase2_sheet(TickRate::COMBAT);
        let slot = sheet.kit.primary.expect("a primary");
        let mut mine = Effects::default();
        mine.know(Some(&own_recipes()), Some(&pack));
        mine.kit(&sheet.kit);
        let me = Fighter {
            side: Side::Own,
            ..body(crate::avatars::OWN, anim::WINDUP, Some(SWORD))
        };
        frame(&mut mine, &me, Of::Kit(slot), 0.0);
        let drawn = frame(&mut mine, &me, Of::Kit(slot), 0.0);
        assert_eq!((drawn.len(), colour(&drawn[..1])), (12, ink_of(slash, 1)));
        // No manifest, no recipe: nothing of an ability is drawn, and nothing fails.
        let mut bare = Effects::default();
        assert!(
            frame(
                &mut bare,
                &body(2, anim::WINDUP, Some(SWORD)),
                id("sword"),
                0.0
            )
            .is_empty()
        );
    }

    /// A layer this client cannot read (a newer table's shape, an ink the manifest has not)
    /// is left out, and the rest of its beat is drawn.
    #[test]
    fn a_layer_it_cannot_read_is_left_out() {
        let mut m = own_recipes();
        let blade = m.fx.iter_mut().find(|r| r.key == "test/blade").unwrap();
        let more = beat(
            "windup",
            None,
            &[
                &[("shape", "hologram"), ("at", "chest"), ("ink", "element")],
                &[
                    ("shape", "glint"),
                    ("at", "chest"),
                    ("r", "4"),
                    ("ink", "plasma"),
                ],
                &[
                    ("shape", "glint"),
                    ("at", "chest"),
                    ("r", "4"),
                    ("ink", "fire"),
                    ("glow", "2"),
                ],
            ],
        );
        blade.beats[0].layers.extend(more.layers);
        let pack = test_content::pack(TickRate::COMBAT);
        let mut fx = Effects::default();
        fx.know(Some(&m), Some(&pack));
        let of = Of::acting(pack.find("sword").unwrap() + 1);
        let drawn = frame(&mut fx, &body(2, anim::WINDUP, Some(SWORD)), of, 0.0);
        assert_eq!(drawn.len(), 12, "the one layer it can read");
    }
}
