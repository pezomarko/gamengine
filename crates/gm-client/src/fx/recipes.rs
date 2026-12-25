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
use gm_model::fx::{
    Anchor, Arc, BEATS, Beat, Chosen, EYE_UP, Inner, Layer, OVER_UP, Row, SPAWN_OFF, Shape, Term,
    Tone,
};
use gm_model::manifest::Manifest;
use gm_model::sound::{VERBS, verb_index};

use super::{FxMesh, Rgba, Side};

/// The verbs, as `gm_model::sound::VERBS` counts them.
pub const MELEE: u8 = 0;
pub const PROJECTILE: u8 = 1;
pub const AREA: u8 = 2;
pub const GUARD: u8 = 5;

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
    /// The first ink's edge tone: a tongue's dark copy.
    dark: Colour,
    /// The point of the pose it stands on (`Book::points`' place), when it stands on one.
    pose: Option<u8>,
}

/// Which of a beat's layers a call draws: those that stand on the body itself or on a
/// place (drawn when the frame hands the thing over), or those that stand on its pose
/// (drawn once the bodies are posed: the points as the drawn pose has them, in
/// `Book::points`' order; none: at rest). The second says the pose is the own body's in
/// the first person, where there is no body and the points are of what the view shows:
/// those layers take the first person's form (`FIRST_SCALE`, `FIRST_MOST`).
#[derive(Clone, Copy, Debug)]
pub enum Pass<'a> {
    Unposed,
    Posed(Option<&'a [Vec3]>, bool),
}

/// The first person's form of what stands on the own pose (SORCERESS-KIT.md 4.1): a third
/// of its size, about its anchor, and no larger than 60 pixels of a 1080-line frame, which
/// at the frame's 75 degrees is this share of its distance from the eye. The free hand's
/// glow is not drawn: the view shows no free hand.
const FIRST_SCALE: f32 = 1.0 / 3.0;
const FIRST_MOST: f32 = 60.0 / 704.0;

/// Where the area a body casts will land (`fx::aim`): not told, where the body's feet
/// stand in; nowhere now, where nothing is drawn at the aim; or a place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Lands {
    #[default]
    Untold,
    Nowhere,
    At(Vec3),
}

/// How fast an ember falls behind a bolt: half of 120 units a second squared
/// (SORCERESS-KIT.md 0.6).
const EMBER_FALL: f32 = 60.0;

/// The palms at rest in the body's frame (forward, left, up from the feet), where no pose
/// is drawn: the strike's (SORCERESS-KIT.md 0.3, as built).
const PALM_REST: [f32; 3] = [18.6, 3.6, 46.7];

/// What a beat of a recipe draws: its layers in order, and a moment's time.
#[derive(Clone, Debug, Default)]
struct Look {
    layers: Vec<Drawn>,
    lasts: Option<Term>,
}

/// What the client knows of an ability of the zone's pack: its row's own recipe, the verb
/// of its first step, the kind of its first damage, its bolt's size, and the area its cast
/// makes (a cone's length and whole angle, a disc's radius; `fx::aim::shape_of`), which a
/// bolt makes where it bursts.
#[derive(Clone, Copy, Debug)]
struct Known {
    recipe: Option<u16>,
    verb: u8,
    damage: Option<DamageType>,
    radius: f32,
    area: Option<(f32, f32, f32)>,
}

/// What a beat is drawn for: whose it is, whether its area hurts, the kind of its damage
/// (none: the ability is not known), and whether it is the own body's in the first
/// person, where there is no body to see.
#[derive(Clone, Copy, Debug)]
pub struct Ctx {
    pub side: Side,
    pub harmful: bool,
    pub damage: Option<DamageType>,
    pub first: bool,
}

/// Where a beat's layers stand: the acting body (its feet, how far over them its chest is,
/// its facing), or a point (a bolt, where one ended or an area lies, where a blow landed)
/// with a bolt's way and how far it has flown.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    /// Whether it is a body's (its feet, its chest, its facing are there) or a point's.
    pub body: bool,
    pub feet: Vec3,
    pub chest: f32,
    pub yaw: f32,
    pub at: Vec3,
    pub vel: Vec3,
    pub flown: f32,
    /// Where the area the body casts will land (`Anchor::Aim`).
    pub lands: Lands,
    /// The facing of the surface a thing met there (a mark lies on it); none: the floor's.
    pub normal: Vec3,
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
    /// The points of a pose the layers stand on: the left palm, the right palm, then the
    /// table's (`[[point]]`): which hand's prop, where in the prop's space, where at rest.
    points: Vec<(bool, Vec3, Vec3)>,
    /// The looks that have a layer standing on the pose.
    posed: Vec<bool>,
    /// The pack's parry (its first ability whose first step is one): what a body's guard
    /// is drawn by, since the stance names no ability.
    parry: Option<u16>,
    /// The area a cast of a recipe by its key makes (the offline crowd's, which acts
    /// recipes of no row): what its telegraph is drawn from.
    bench: Option<(f32, f32, f32)>,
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
                    let dark = match layer.ink[0].chosen {
                        Some(chosen) => Colour::Chosen(chosen, Tone::Edge),
                        None => Colour::Fixed(tones(&layer.ink[0].key)?[Tone::Edge as usize]),
                    };
                    let pose = match &layer.at {
                        Anchor::PalmL => Some(0),
                        Anchor::PalmR => Some(1),
                        Anchor::Point(key) => {
                            Some(2 + m.points.iter().position(|p| &p.key == key)? as u8)
                        }
                        _ => None,
                    };
                    Some(Drawn {
                        layer,
                        colour,
                        dark,
                        pose,
                    })
                });
                let look = Look {
                    layers: layers.collect(),
                    lasts,
                };
                book.posed
                    .push(look.layers.iter().any(|d| d.pose.is_some()));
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
        let rest = Vec3::from(PALM_REST);
        book.points = vec![
            (true, Vec3::ZERO, rest),
            (false, Vec3::ZERO, rest * Vec3::new(1.0, -1.0, 1.0)),
        ];
        let table = m.points.iter().take(64);
        book.points
            .extend(table.map(|p| (p.left, Vec3::from(p.at), Vec3::from(p.rest))));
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
                        area: super::aim::area_of(&d.ability).map(super::aim::shape_of),
                    }
                })
                .collect();
            let parries = |d: &gm_core::build::AbilityDef| {
                matches!(
                    d.ability.steps.first().map(|s| &s.verb),
                    Some(Verb::Guard(gm_core::vocab::Guard::Parry(_)))
                )
            };
            book.parry = pack
                .abilities
                .iter()
                .position(parries)
                .map(|i| i as u16 + 1);
        }
        book
    }

    /// The pack's parry, as whose a body's guard is.
    pub fn parry(&self) -> Of {
        self.parry.map_or(Of::Unknown, Of::Pack)
    }

    /// The area the ability's cast makes: a cone's length and whole angle, a disc's radius.
    pub fn area(&self, of: Of) -> Option<(f32, f32, f32)> {
        match of {
            Of::Recipe(_) => self.bench,
            _ => self.known(of).and_then(|k| k.area),
        }
    }

    /// The area a cast of a recipe by its key makes: the offline crowd's own.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bench_area(&mut self, area: (f32, f32, f32)) {
        self.bench = Some(area);
    }

    /// Whether the ability catches bodies in an area: its first step is one, or its bolt
    /// bursts in one.
    pub fn catches(&self, of: Of) -> bool {
        self.area(of).is_some()
    }

    /// Whether the ability is a bolt that bursts in an area where it meets something.
    pub fn bursts(&self, of: Of) -> bool {
        self.known(of)
            .is_some_and(|k| k.verb == PROJECTILE && k.area.is_some())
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

    /// Whether the look has a layer that stands on the pose.
    pub fn posed(&self, look: u16) -> bool {
        self.posed.get(look as usize).copied().unwrap_or(false)
    }

    /// The points of a pose the layers stand on: which hand's prop each is of (the first
    /// two are the palms themselves) and where it is in the prop's space.
    pub fn points(&self) -> Vec<(bool, Vec3)> {
        self.points
            .iter()
            .map(|(left, at, _)| (*left, *at))
            .collect()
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
        pass: Pass,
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
        let first = matches!(pass, Pass::Posed(_, true));
        for d in &look.layers {
            let l = &d.layer;
            if l.sides & side == 0 || d.pose.is_some() != matches!(pass, Pass::Posed(..)) {
                continue;
            }
            // (A release is made at a place or by a body: each draws the layers it has.)
            if (l.at.subject() == gm_model::fx::Subject::Body) != place.body {
                continue;
            }
            // (The first person shows no free hand, and no body for a thing to stand round.)
            if (first && l.at == Anchor::PalmL) || (ctx.first && l.outside) {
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
            // The body's frame: forward and left of its facing.
            let (sin, cos) = place.yaw.to_radians().sin_cos();
            let (fwd, left) = (Vec3::new(cos, sin, 0.0), Vec3::new(-sin, cos, 0.0));
            let framed = |v: Vec3| place.feet + fwd * v.x + left * v.y + Vec3::Z * v.z;
            let anchor = match (&l.at, d.pose, pass) {
                (_, Some(i), Pass::Posed(Some(points), _)) if (i as usize) < points.len() => {
                    points[i as usize]
                }
                (_, Some(i), _) => framed(self.points.get(i as usize).map_or(Vec3::ZERO, |p| p.2)),
                (Anchor::Feet, ..) => place.feet,
                (Anchor::Chest, ..) => place.feet + Vec3::Z * place.chest,
                (Anchor::Over, ..) => place.feet + Vec3::Z * OVER_UP,
                (Anchor::Eye, ..) => place.feet + Vec3::Z * EYE_UP,
                (Anchor::Spawn, ..) => framed(Vec3::from(SPAWN_OFF) + Vec3::Z * EYE_UP),
                (Anchor::Aim, ..) => match place.lands {
                    Lands::At(at) => at,
                    Lands::Untold => place.feet,
                    Lands::Nowhere => continue,
                },
                _ => place.at,
            };
            let anchor = if l.off != [0.0; 3] {
                anchor + fwd * l.off[0] + left * l.off[1] + Vec3::Z * l.off[2]
            } else {
                anchor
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
            // (A glow on a thing's surface stands before the thing, toward the eye.)
            let centre = if l.fore > 0.0 {
                let fore = if first { l.fore * FIRST_SCALE } else { l.fore };
                centre + (eye - centre).normalize_or_zero() * fore
            } else {
                centre
            };
            let begun = mesh.verts.len();
            let value = |term: &Term| term.at(row, t, own);
            let half = row.arc_deg * 0.5;
            // The arc's two ends: the row's own or so many degrees, about the facing; all
            // round, from the bearing that points back at the body when it is swept.
            let angles = || match (l.arc, &l.sweep) {
                (Arc::Round, None) => (0.0, 360.0),
                (Arc::Round, Some(sweep)) => {
                    let back = (place.feet - centre).truncate();
                    let from = if back.length_squared() > 1.0 {
                        back.y.atan2(back.x).to_degrees()
                    } else {
                        place.yaw + 180.0
                    };
                    (from, from + 360.0 * value(sweep))
                }
                (Arc::Row, None) => (place.yaw - half, place.yaw + half),
                (Arc::Row, Some(sweep)) if l.leftward => (
                    place.yaw + half - row.arc_deg * value(sweep),
                    place.yaw + half,
                ),
                (Arc::Row, Some(sweep)) => (
                    place.yaw - half,
                    place.yaw - half + row.arc_deg * value(sweep),
                ),
                (Arc::Deg(deg), sweep) => {
                    let share = sweep.as_ref().map_or(1.0, &value);
                    match l.leftward {
                        true => (place.yaw + deg * 0.5 - deg * share, place.yaw + deg * 0.5),
                        false => (place.yaw - deg * 0.5, place.yaw - deg * 0.5 + deg * share),
                    }
                }
            };
            // Where a copy stands, and which way is out from the anchor there: the copies
            // go round the anchor in the plane facing the eye, or on the floor (over an
            // arc about the facing, when the layer says one); behind a bolt, at its past
            // places or along its way; risen and flung as the layer says.
            let tau = std::f32::consts::TAU;
            let moved = l.rise.is_some() || l.fling.is_some() || l.back > 0.0 || l.behind > 0.0;
            let alone = l.n <= 1 && l.out.is_constant() && value(&l.out) == 0.0 && !moved;
            let way = place.vel.normalize_or_zero();
            let copy = |k: u8| -> Option<(Vec3, Vec3)> {
                if alone {
                    return Some((centre, Vec3::Z));
                }
                if l.back > 0.0 {
                    let ago = (k + 1) as f32 * l.back;
                    let behind = place.vel * ago;
                    let fallen = Vec3::Z * (EMBER_FALL * ago * ago);
                    return (behind.length() <= place.flown)
                        .then(|| (centre - behind - fallen, Vec3::Z));
                }
                if l.behind > 0.0 {
                    let behind = (k + 1) as f32 * l.behind;
                    return (behind <= place.flown).then(|| (centre - way * behind, -way));
                }
                let spread = match l.arc {
                    Arc::Round => None,
                    Arc::Row => Some(row.arc_deg),
                    Arc::Deg(deg) => Some(deg),
                };
                let a = match spread.filter(|_| l.floor) {
                    Some(deg) if l.n > 1 => {
                        (k as f32 / (l.n - 1) as f32 - 0.5) * deg.to_radians() + l.turn
                    }
                    Some(_) => l.turn,
                    None => k as f32 * tau / l.n as f32 + l.turn + l.spin * tau * t,
                };
                let dir = if l.floor {
                    fwd * a.cos() + left * a.sin()
                } else {
                    let to = (eye - centre).normalize_or(Vec3::X);
                    let right = to.cross(Vec3::Z).normalize_or(Vec3::Y);
                    right * a.cos() + right.cross(to) * a.sin()
                };
                let mut at = centre + dir * value(&l.out);
                if let Some(rise) = &l.rise {
                    // (Each copy of a loop a share of the loop after the one before.)
                    let later = if rise.rate > 0.0 {
                        k as f32 / (l.n as f32 * rise.rate)
                    } else {
                        0.0
                    };
                    at += Vec3::Z * rise.at(row, t + later, own);
                }
                if let Some([out, up, fall]) = l.fling {
                    at += dir * (out * t) + Vec3::Z * (up * t - 0.5 * fall * t * t);
                }
                Some((at, dir))
            };
            // A copy at a bolt's past place is thinner with its age.
            let aged = |k: u8| match l.back > 0.0 {
                true => 1.0 - (k + 1) as f32 / (l.n + 1) as f32,
                false => 1.0,
            };
            // A layer's strength along a swept arc: its taper, from the tail to the lead.
            let tapered = |u: f32| {
                let u = if l.leftward { 1.0 - u } else { u };
                let k = match l.taper {
                    Some([lo, hi]) => (lo + hi * u * u) * whole,
                    None => whole,
                };
                (ink(0, k), ink(1, k))
            };
            // A standing strip's pieces along `len` units of edge: whole, in dashes (each
            // piece in the middle of its share), or as teeth; `(from, to, tooth)` as
            // shares of the edge.
            let pieces = |len: f32| -> Vec<(f32, f32, bool)> {
                if let Some([on, off]) = l.dash {
                    let n = (len / (on + off)).round().max(1.0);
                    let (share, gap) = (on / (on + off) / n, off / (on + off) / n * 0.5);
                    (0..n as usize)
                        .map(|k| {
                            let from = k as f32 / n + gap;
                            (from, from + share, false)
                        })
                        .collect()
                } else if l.teeth > 0.0 {
                    let n = (len / l.teeth).round().max(1.0);
                    (0..n as usize)
                        .map(|k| (k as f32 / n, (k + 1) as f32 / n, true))
                        .collect()
                } else {
                    vec![(0.0, 1.0, false)]
                }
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
                        _ if l.step != 7.5 => {
                            mesh.sector_step(centre, angles(), (r0, r), l.step, tapered)
                        }
                        None => {
                            mesh.sector(centre, angles(), (r0, r), ink(0, whole), ink(1, whole))
                        }
                        Some(_) => mesh.sector_with(centre, angles(), (r0, r), tapered),
                    }
                }
                Shape::Band if l.dash.is_some() || l.teeth > 0.0 => {
                    let (r, (a0, a1)) = (value(&l.r), angles());
                    let z = (value(&l.z[0]), value(&l.z[1]));
                    let on = |u: f32, z: f32| {
                        let (sin, cos) = (a0 + (a1 - a0) * u).to_radians().sin_cos();
                        centre + Vec3::new(cos * r, sin * r, z)
                    };
                    let (foot, top) = (ink(0, whole), ink(1, whole));
                    for (u0, u1, tooth) in pieces(r * (a1 - a0).to_radians()) {
                        if tooth {
                            let tip = on((u0 + u1) * 0.5, z.1);
                            mesh.tri((on(u0, z.0), foot), (on(u1, z.0), foot), (tip, top));
                        } else {
                            let piece = (a0 + (a1 - a0) * u0, a0 + (a1 - a0) * u1);
                            mesh.band_along(centre, piece, r, l.step, |_| z, |_| (foot, top));
                        }
                    }
                }
                Shape::Band => {
                    let r = value(&l.r);
                    let plain = l.step == 7.5
                        && !l.leftward
                        && l.tip == 0.0
                        && !l.z[0].along
                        && !l.z[1].along;
                    if plain {
                        let z = (value(&l.z[0]), value(&l.z[1]));
                        mesh.band_with(centre, angles(), r, z, tapered);
                    } else {
                        let (a0, a1) = angles();
                        let share = l.sweep.as_ref().map_or(1.0, &value);
                        let z = |u: f32| {
                            // The place along the whole arc, from the edge the sweep began at.
                            let w = if l.leftward {
                                (1.0 - u) * share
                            } else {
                                u * share
                            };
                            let foot = l.z[0].along(row, t, own, w);
                            let top = l.z[1].along(row, t, own, w);
                            if l.tip > 0.0 {
                                let k = (u.min(1.0 - u) * (a1 - a0) / l.tip).clamp(0.0, 1.0);
                                let (mid, thick) = ((foot + top) * 0.5, (top - foot) * 0.5 * k);
                                (mid - thick, mid + thick)
                            } else {
                                (foot, top)
                            }
                        };
                        mesh.band_along(centre, (a0, a1), r, l.step, z, tapered);
                    }
                }
                Shape::Edges => {
                    let len = value(&l.r);
                    // The two straight sides; of a swept arc, its leading side alone.
                    let (a0, a1) = angles();
                    let sides = match (&l.sweep, l.leftward) {
                        (None, _) => [Some(a0), Some(a1)],
                        (Some(_), true) => [Some(a0), None],
                        (Some(_), false) => [None, Some(a1)],
                    };
                    for a in sides.into_iter().flatten() {
                        let (sin, cos) = a.to_radians().sin_cos();
                        if !l.standing {
                            mesh.line(
                                centre,
                                at + Vec3::new(cos * len, sin * len, l.lift[1]),
                                value(&l.width),
                                ink(0, whole),
                            );
                            continue;
                        }
                        let z = (value(&l.z[0]), value(&l.z[1]));
                        let on =
                            |u: f32, z: f32| centre + Vec3::new(cos * len * u, sin * len * u, z);
                        let (foot, top) = (ink(0, whole), ink(1, whole));
                        for (u0, u1, tooth) in pieces(len) {
                            if tooth {
                                let tip = on((u0 + u1) * 0.5, z.1);
                                mesh.tri((on(u0, z.0), foot), (on(u1, z.0), foot), (tip, top));
                            } else {
                                mesh.quad(
                                    (on(u0, z.0), foot),
                                    (on(u1, z.0), foot),
                                    (on(u1, z.1), top),
                                    (on(u0, z.1), top),
                                );
                            }
                        }
                    }
                }
                Shape::Wall => {
                    let foot = match &l.rise {
                        Some(rise) => centre + Vec3::Z * value(rise),
                        None => centre,
                    };
                    mesh.wall(
                        foot,
                        value(&l.r),
                        value(&l.height),
                        ink(0, whole),
                        ink(1, whole),
                    )
                }
                Shape::Glint => {
                    for k in 0..l.n {
                        if let Some((at, _)) = copy(k) {
                            mesh.glint(at, value(&l.r), eye, ink(0, whole * aged(k)));
                        }
                    }
                }
                Shape::Trail => {
                    let speed = place.vel.length();
                    let length = value(&l.length).min(place.flown);
                    if speed > 1.0 && length > 1.0 {
                        let tail = centre - place.vel / speed * length;
                        let (tail_ink, head_ink) = (ink(0, whole), ink(1, whole));
                        mesh.streak(tail, centre, value(&l.half), eye, tail_ink, head_ink);
                    }
                }
                Shape::Rays => {
                    let (r, half, length) = (value(&l.r), value(&l.half), value(&l.length));
                    for k in 0..l.n {
                        let a = k as f32 * tau / l.n as f32 + l.turn;
                        let to = (eye - centre).normalize_or(Vec3::X);
                        let right = to.cross(Vec3::Z).normalize_or(Vec3::Y);
                        let up = right.cross(to);
                        let dir = right * a.cos() + up * a.sin();
                        // From a share of its length out, or (a stroke of a length) so far
                        // behind its head.
                        let tail = if length > 0.0 {
                            centre + dir * (r - length).max(0.0)
                        } else {
                            centre + dir * r * l.from
                        };
                        let (tail_ink, head_ink) = (ink(0, whole), ink(1, whole));
                        mesh.streak(tail, centre + dir * r, half, eye, tail_ink, head_ink);
                    }
                }
                Shape::Tongue => {
                    let (half, lean) = (value(&l.half), l.lean.to_radians());
                    for k in 0..l.n {
                        let Some((base, out)) = copy(k) else {
                            continue;
                        };
                        let mut height = value(&l.height);
                        if l.height.flicker {
                            height *= Term::flickers(t, k);
                        }
                        // Upright, leaning out from its anchor; behind a bolt, lying back
                        // along its way.
                        let up = if alone {
                            Vec3::Z
                        } else if l.behind > 0.0 {
                            out
                        } else {
                            Vec3::Z * lean.cos() + out * lean.sin()
                        };
                        if l.dark > 0.0 {
                            let c = match d.dark {
                                Colour::Fixed(rgb) => rgb,
                                Colour::Chosen(chosen, tone) => {
                                    self.tones(chosen, ctx)[tone as usize]
                                }
                            };
                            let dark = [c[0], c[1], c[2], (whole * l.dark).clamp(0.0, 1.0)];
                            let tip = base + up * (height * 1.25);
                            mesh.tongue(base, tip, half * 1.25, eye, dark, dark);
                        }
                        let (base_ink, tip_ink) = (ink(0, whole), ink(1, whole));
                        mesh.tongue(base, base + up * height, half, eye, base_ink, tip_ink);
                    }
                }
                Shape::Ring => {
                    let (r, half) = (value(&l.r), value(&l.half));
                    let to = (eye - centre).normalize_or(Vec3::X);
                    let right = to.cross(Vec3::Z).normalize_or(Vec3::Y);
                    let up = right.cross(to);
                    let point = |k: u8| {
                        let a = k as f32 * tau / l.n as f32 + l.turn;
                        centre + (right * a.cos() + up * a.sin()) * r
                    };
                    for k in (0..l.n).filter(|k| l.skip & (1 << k) == 0) {
                        let (tail_ink, head_ink) = (ink(0, whole), ink(1, whole));
                        mesh.streak(point(k), point(k + 1), half, eye, tail_ink, head_ink);
                    }
                }
                Shape::Disc => mesh.disc(centre, place.normal, value(&l.r), ink(0, whole)),
            }
            // The first person's form: what the layer drew, a third of its size about its
            // anchor and no larger on the frame than `FIRST_MOST` of its distance.
            if first {
                let most = mesh.verts[begun..]
                    .iter()
                    .map(|v| (Vec3::from(v.pos) - centre).length())
                    .fold(0.0, f32::max);
                if most > 0.0 {
                    let far = (centre - eye).length();
                    let by = FIRST_SCALE.min(FIRST_MOST * far / most);
                    for v in &mut mesh.verts[begun..] {
                        v.pos = (centre + (Vec3::from(v.pos) - centre) * by).to_array();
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
        // (The test's own inks and point, whatever the bundle has of those keys.)
        m.inks
            .retain(|i| !gm_model::fx::DAMAGES.contains(&i.key.as_str()));
        m.points.clear();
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
            frames, 30,
            "0.5 s at 64 frames a second, a frame old in the strike's own"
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
    /// A book of one recipe whose `name` beat draws `layers`, with the test's inks and one
    /// point of the table (a staff's head, in the right hand); and that beat's look.
    fn book_of(name: &str, lasts: Option<&str>, layers: &[&[(&str, &str)]]) -> (Book, u16) {
        let mut m = own_recipes();
        m.points.push(gm_model::manifest::PointEntry {
            key: "staff_head".into(),
            left: false,
            at: [22.9, -7.9, 0.0],
            rest: [15.8, -4.2, 44.0],
        });
        m.fx.push(FxEntry {
            key: "t".into(),
            like: None,
            beats: vec![beat(name, lasts, layers)],
        });
        let book = Book::new(Some(&m), None);
        let beat = Beat::named(name).unwrap();
        let look = book.find(book.recipe("t"), beat, Maker::Verb(MELEE));
        (book, look.expect("the layers read"))
    }

    const ROW: Row = Row {
        reach: 72.0,
        arc_deg: 90.0,
        radius: 96.0,
        speed: 0.0,
        windup: 0.2,
        active: 0.06,
        cast: 0.4,
    };

    fn place() -> Place {
        Place {
            body: true,
            feet: Vec3::new(100.0, 50.0, 0.0),
            chest: 32.0,
            yaw: 90.0,
            at: Vec3::new(10.0, 20.0, 30.0),
            ..Place::default()
        }
    }

    fn drawn(book: &Book, look: u16, t: f32, own: f32, pass: Pass) -> Vec<FxVertex> {
        let ctx = Ctx {
            side: Side::Foe,
            harmful: true,
            damage: Some(DamageType::Fire),
            first: false,
        };
        // (A body's place for the layers that stand on a body, a point's for the others.)
        let layers = &book.looks[look as usize].layers;
        let body = layers
            .iter()
            .any(|d| d.layer.at.subject() == gm_model::fx::Subject::Body);
        let place = Place { body, ..place() };
        let mut mesh = FxMesh::default();
        book.draw(look, &place, &ROW, t, own, &ctx, EYE, pass, &mut mesh);
        mesh.verts
    }

    fn at(v: &FxVertex) -> Vec3 {
        Vec3::from(v.pos)
    }

    /// SORCERESS-KIT.md 0.5: a tongue is one triangle facing the eye, its base on its
    /// anchor in its first colour, its apex its height up in its second, over a dark copy
    /// a quarter larger in its ink's edge tone: two triangles. Its height flickers by a
    /// fifth either way, ten times a second, no two copies in step.
    #[test]
    fn a_tongue_stands_on_its_base_over_its_dark_copy() {
        let layer: &[(&str, &str)] = &[
            ("shape", "tongue"),
            ("at", "hit"),
            ("height", "4 -> 9 in"),
            ("half", "1.5"),
            ("ink", "fire.C | fire"),
            ("alpha", "0.95 | 0"),
            ("dark", "0.5"),
        ];
        let (book, look) = book_of("hit", Some("0.2"), &[layer]);
        let base = place().at;
        for (t, height) in [(0.0, 4.0), (0.1, 5.25), (0.2, 9.0)] {
            let v = drawn(&book, look, t, 0.2, Pass::Unposed);
            assert_eq!(v.len(), 6, "two triangles");
            // The dark copy first, a quarter larger, in the edge tone at its own alpha.
            assert_eq!(v[0].color, [0.3, 0.5, 0.5, 0.5]);
            assert!(((at(&v[2]) - base).length() - height * 1.25).abs() < 1e-3);
            assert!(((at(&v[0]) - at(&v[1])).length() - 2.0 * 1.5 * 1.25).abs() < 1e-3);
            // Then itself: its base either side of the anchor, its apex straight up.
            assert!(((at(&v[3]) + at(&v[4])) * 0.5 - base).length() < 1e-3);
            assert!(((at(&v[3]) - at(&v[4])).length() - 3.0).abs() < 1e-3);
            assert!(
                (at(&v[5]) - (base + Vec3::Z * height)).length() < 1e-3,
                "t {t}"
            );
            assert_eq!((v[3].color, v[5].color[3]), ([0.3, 0.0, 0.5, 0.95], 0.0));
            // Its base lies across the line to the eye: it faces it.
            assert!((at(&v[4]) - at(&v[3])).dot(EYE - base).abs() < 1e-2);
        }
        // Flickering, round its anchor on the floor, leaning out.
        let fan: &[(&str, &str)] = &[
            ("shape", "tongue"),
            ("at", "feet"),
            ("n", "5"),
            ("round", "floor"),
            ("out", "60"),
            ("lean", "25"),
            ("height", "24 flicker"),
            ("half", "5"),
            ("ink", "fire.C | fire"),
        ];
        let (book, look) = book_of("windup", None, &[fan]);
        let mut heights = Vec::new();
        for n in 0..20 {
            let v = drawn(&book, look, n as f32 * 0.013, 0.2, Pass::Unposed);
            assert_eq!(v.len(), 5 * 3, "no dark copy unless it says so");
            for tongue in v.chunks(3) {
                let base = (at(&tongue[0]) + at(&tongue[1])) * 0.5;
                let (foot, tip) = (base - place().feet, at(&tongue[2]) - base);
                assert!((foot.truncate().length() - 60.0).abs() < 1e-2 && foot.z.abs() < 1e-3);
                let lean = tip.truncate().length().atan2(tip.z).to_degrees();
                assert!((lean - 25.0).abs() < 0.01, "leaning {lean}");
                assert!(
                    tip.truncate().dot(foot.truncate()) > 0.0,
                    "out from the anchor"
                );
                heights.push(tip.length());
            }
        }
        let (least, most) = heights
            .iter()
            .fold((f32::MAX, 0.0_f32), |(lo, hi), h| (lo.min(*h), hi.max(*h)));
        assert!(
            least >= 24.0 * 0.6 - 1e-3 && most <= 24.0 + 1e-3,
            "{least} to {most}"
        );
        assert!(most - least > 6.0, "it flickers");
    }

    /// SORCERESS-KIT.md 0.5: a ring facing the eye is `n` streaks end to end at its radius,
    /// two triangles each; the pieces it leaves out are gaps (the broken ring of a mark).
    #[test]
    fn a_ring_faces_the_eye_at_its_radius() {
        let ring = |skip: &'static str| -> Vec<FxVertex> {
            let mut layer = vec![
                ("shape", "ring"),
                ("at", "hit"),
                ("n", "8"),
                ("r", "4 -> 18 out over 0.15"),
                ("half", "1.6"),
                ("ink", "blunt.C"),
                ("alpha", "0.85"),
                ("fade", "1 -> 0"),
            ];
            if !skip.is_empty() {
                layer.push(("skip", skip));
            }
            let (book, look) = book_of("hit", Some("0.2"), &[&layer]);
            drawn(&book, look, 0.15, 0.2, Pass::Unposed)
        };
        let whole = ring("");
        assert_eq!(whole.len(), 8 * 6, "two triangles a piece");
        let centre = place().at;
        let to = (EYE - centre).normalize();
        for v in &whole {
            let p = at(v) - centre;
            // In the plane facing the eye (each ribbon faces it from its own head), between
            // the corners' radius and the ribbon's edge.
            assert!(p.dot(to).abs() < 0.2, "{p:?}");
            assert!((16.0..=19.7).contains(&p.length()), "{}", p.length());
            assert!(
                (v.color[3] - 0.85 * 0.25).abs() < 1e-4,
                "faded by a quarter left"
            );
        }
        assert_eq!(ring("1").len(), 7 * 6);
        assert_eq!(ring("0 | 3 | 7").len(), 5 * 6);
    }

    /// SORCERESS-KIT.md 6 #3: a large circle in segments of 15 degrees is half the triangles
    /// of 7.5, and lies where the finer one lies.
    #[test]
    fn a_coarser_step_halves_a_circle_s_triangles() {
        let disc = |step: &'static str| -> Vec<FxVertex> {
            let mut layer = vec![
                ("shape", "sector"),
                ("at", "impact"),
                ("arc", "round"),
                ("r", "radius"),
                ("width", "4"),
                ("ink", "fire"),
            ];
            if !step.is_empty() {
                layer.push(("step", step));
            }
            let (book, look) = book_of("stands", None, &[&layer]);
            drawn(&book, look, 0.0, 0.0, Pass::Unposed)
        };
        let (fine, coarse) = (disc(""), disc("15"));
        assert_eq!((fine.len(), coarse.len()), (96 * 3, 48 * 3));
        for v in &coarse {
            let r = (at(v) - place().at).truncate().length();
            assert!((91.99..=96.01).contains(&r), "{r}");
        }
        assert_eq!(disc("7.5"), fine);
    }

    /// SOLDIER-KIT.md 2.2: a blade's way made the blow's own. Swept from the left it covers
    /// the arc from its left edge; its height follows the arc from where the sweep begins
    /// to where it ends; it is thinned to a point at both ends; all of it at the reach.
    #[test]
    fn a_band_sweeps_either_way_at_the_blade_s_height() {
        let band = |more: &[(&'static str, &'static str)], t: f32| -> Vec<FxVertex> {
            let mut layer = vec![
                ("shape", "band"),
                ("at", "feet"),
                ("arc", "row"),
                ("r", "reach"),
                ("sweep", "0 -> 1 over sweep"),
                ("ink", "slash.C"),
            ];
            layer.extend(more.iter().copied());
            let (book, look) = book_of("strike", Some("0.36"), &[&layer]);
            drawn(&book, look, t, 0.36, Pass::Unposed)
        };
        let bearing = |v: &FxVertex| {
            let p = at(v) - place().feet;
            p.y.atan2(p.x).to_degrees() - 90.0
        };
        let span = |verts: &[FxVertex]| {
            let b = verts.iter().map(bearing);
            (
                b.clone().fold(f32::MAX, f32::min),
                b.fold(f32::MIN, f32::max),
            )
        };
        let reach = |verts: &[FxVertex]| {
            for v in verts {
                let r = (at(v) - place().feet).truncate().length();
                assert!((r - 72.0).abs() < 0.01, "at the reach: {r}");
            }
        };
        // Half way through its sweep: the right half of the arc, or from the left, the left.
        let z = ("z", "9 -> 47 along | 19 -> 57 along");
        let (right, left) = (band(&[z], 0.05), band(&[z, ("sweeps", "left")], 0.05));
        reach(&right);
        reach(&left);
        let ((r0, r1), (l0, l1)) = (span(&right), span(&left));
        assert!((r0 + 45.0).abs() < 0.01 && r1.abs() < 0.01, "{r0} to {r1}");
        assert!(l0.abs() < 0.01 && (l1 - 45.0).abs() < 0.01, "{l0} to {l1}");
        // Rising along the arc from the edge the sweep began at: the right's from its right
        // edge, the left's from its left; each half way up at the middle of the arc.
        let foot_at = |verts: &[FxVertex], b: f32| {
            let near = verts.iter().filter(|v| (bearing(v) - b).abs() < 0.01);
            near.map(|v| v.pos[2]).fold(f32::MAX, f32::min)
        };
        assert!((foot_at(&right, -45.0) - 9.0).abs() < 0.01);
        assert!((foot_at(&right, 0.0) - 28.0).abs() < 0.01);
        assert!((foot_at(&left, 45.0) - 9.0).abs() < 0.01);
        assert!((foot_at(&left, 0.0) - 28.0).abs() < 0.01);
        // Whole, with pointed ends: nothing thick at either end, ten units in the middle.
        let pointed = band(&[z, ("tip", "10")], 0.2);
        let thick_at = |b: f32| {
            let near = pointed.iter().filter(|v| (bearing(v) - b).abs() < 0.01);
            let z = near.map(|v| v.pos[2]);
            z.clone().fold(f32::MIN, f32::max) - z.fold(f32::MAX, f32::min)
        };
        assert!(thick_at(-45.0).abs() < 1e-3 && thick_at(45.0).abs() < 1e-3);
        assert!((thick_at(0.0) - 10.0).abs() < 0.01);
        assert!(
            (thick_at(-37.5) - 7.5).abs() < 0.01,
            "three quarters at 7.5 of 10 degrees"
        );
        // In coarser segments: half the triangles.
        let fine = band(&[("z", "0 | 8")], 0.2);
        let coarse = band(&[("z", "0 | 8"), ("step", "15")], 0.2);
        assert_eq!((fine.len(), coarse.len()), (12 * 6, 6 * 6));
    }

    /// LOOK.md 13.14: copies of a glint go round their anchor, in the plane facing the eye
    /// or on the floor, so far out, and round with time; the body's own anchors are where
    /// the body is (over its head, at its eye, where its bolts begin), and `off` moves a
    /// layer in the body's frame.
    #[test]
    fn copies_go_round_their_anchor_and_anchors_follow_the_body() {
        let glint = |more: &[(&'static str, &'static str)], t: f32| -> Vec<Vec3> {
            let mut layer = vec![("shape", "glint"), ("r", "1.5"), ("ink", "fire")];
            layer.extend(more.iter().copied());
            let (book, look) = book_of("cast", None, &[&layer]);
            let v = drawn(&book, look, t, 0.4, Pass::Unposed);
            // (A glint's first vertex is its middle.)
            v.chunks(12).map(|g| at(&g[0])).collect()
        };
        let feet = place().feet;
        // The body faces +Y: forward is +Y, left is -X.
        assert_eq!(glint(&[("at", "over")], 0.0), [feet + Vec3::Z * 66.0]);
        assert_eq!(glint(&[("at", "eye")], 0.0), [feet + Vec3::Z * 46.0]);
        let spawn = glint(&[("at", "spawn")], 0.0)[0] - feet;
        assert!(
            (spawn - Vec3::new(4.0, 16.0, 44.0)).length() < 1e-3,
            "{spawn:?}"
        );
        let moved = glint(&[("at", "feet"), ("off", "26 | 0 | 36")], 0.0)[0] - feet;
        assert!(
            (moved - Vec3::new(0.0, 26.0, 36.0)).length() < 1e-3,
            "{moved:?}"
        );
        // Four round the eye's plane at 8 units, a turn in 0.4 s: a quarter on in 0.1 s.
        let orbit: &[(&str, &str)] = &[("at", "chest"), ("n", "4"), ("out", "8"), ("spin", "2.5")];
        let (was, is) = (glint(orbit, 0.0), glint(orbit, 0.1));
        let chest = feet + Vec3::Z * 32.0;
        let to = (EYE - chest).normalize();
        for (k, p) in was.iter().enumerate() {
            assert!(
                ((*p - chest).length() - 8.0).abs() < 1e-3 && (*p - chest).dot(to).abs() < 1e-3
            );
            assert!(
                (is[k] - was[(k + 1) % 4]).length() < 1e-2,
                "a quarter turn on"
            );
        }
        // Six round the feet on the floor at 16.
        let round = glint(
            &[
                ("at", "feet"),
                ("n", "6"),
                ("round", "floor"),
                ("out", "16"),
            ],
            0.0,
        );
        assert_eq!(round.len(), 6);
        for p in &round {
            let d = *p - feet;
            assert!((d.truncate().length() - 16.0).abs() < 1e-3 && d.z.abs() < 1e-4);
        }
    }

    /// LOOK.md 13.14, MODELS.md 9: a layer that stands on the pose (a palm, a point of
    /// what a hand holds) is drawn when the body is posed, where the pose has the point;
    /// where no pose is drawn, at the point's rest in the body's frame. A moment keeps the
    /// points it was made on.
    #[test]
    fn a_layer_on_the_pose_is_drawn_where_the_pose_has_it() {
        let head: &[(&str, &str)] = &[
            ("shape", "glint"),
            ("at", "staff_head"),
            ("r", "6"),
            ("ink", "fire"),
        ];
        let palm: &[(&str, &str)] = &[
            ("shape", "glint"),
            ("at", "palm_l"),
            ("r", "3"),
            ("ink", "fire"),
        ];
        let floor: &[(&str, &str)] = &[
            ("shape", "glint"),
            ("at", "feet"),
            ("r", "2"),
            ("ink", "fire"),
        ];
        let (book, look) = book_of("cast", None, &[head, palm, floor]);
        assert!(book.posed(look));
        assert_eq!(book.points().len(), 3, "the palms and the table's point");
        assert_eq!(book.points()[2], (false, Vec3::new(22.9, -7.9, 0.0)));
        let middles = |v: &[FxVertex]| -> Vec<Vec3> { v.chunks(12).map(|g| at(&g[0])).collect() };
        // When the frame hands the body over: what stands on the body alone.
        let unposed = drawn(&book, look, 0.0, 0.4, Pass::Unposed);
        assert_eq!(middles(&unposed), [place().feet]);
        // Posed: at the points the pose gives, in the book's order.
        let points = [
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(4.0, 5.0, 6.0),
            Vec3::new(7.0, 8.0, 9.0),
        ];
        let posed = drawn(&book, look, 0.0, 0.4, Pass::Posed(Some(&points), false));
        assert_eq!(middles(&posed), [points[2], points[0]]);
        // No pose: at rest in the body's frame (it faces +Y: forward +Y, left -X).
        let rest = drawn(&book, look, 0.0, 0.4, Pass::Posed(None, false));
        let feet = place().feet;
        let want = [
            feet + Vec3::new(4.2, 15.8, 44.0),
            feet + Vec3::new(-3.6, 18.6, 46.7),
        ];
        for (got, want) in middles(&rest).iter().zip(want) {
            assert!((*got - want).length() < 1e-3, "{got:?} for {want:?}");
        }
        // Through the effects: a cast's glow waits for the frame to pose its body.
        let mut m = own_recipes();
        m.points.push(gm_model::manifest::PointEntry {
            key: "staff_head".into(),
            left: false,
            at: [22.9, -7.9, 0.0],
            rest: [15.8, -4.2, 44.0],
        });
        m.fx.push(FxEntry {
            key: "t".into(),
            like: None,
            beats: vec![
                beat("cast", None, &[head]),
                beat("strike", Some("0.5"), &[head]),
            ],
        });
        let mut fx = Effects::default();
        fx.know(Some(&m), None);
        let of = fx.book.recipe("t");
        let mut mesh = FxMesh::default();
        fx.begin(DT);
        fx.acting(4, of, 0.4);
        fx.fighter(&body(4, anim::CAST, None), &mut mesh);
        fx.draw(EYE, &mut mesh);
        fx.end();
        assert!(mesh.verts.is_empty() && fx.posing() == [4]);
        fx.posed(4, Some(&points), false, EYE, &mut mesh);
        assert_eq!(middles(&mesh.verts), [points[2]]);
        // A moment (its strike) is made on the pose of its frame, and stays there.
        fx.begin(DT);
        fx.acting(4, of, 0.0);
        fx.fighter(&body(4, anim::WINDUP, Some(SWORD)), &mut mesh);
        fx.end();
        fx.begin(DT);
        fx.acting(4, of, 0.0);
        fx.fighter(&body(4, anim::SWING, Some(SWORD)), &mut mesh);
        fx.end();
        let mut made = FxMesh::default();
        fx.posed(4, Some(&points), false, EYE, &mut made);
        assert_eq!(middles(&made.verts), [points[2]]);
        fx.begin(DT);
        let elsewhere = [Vec3::ZERO; 3];
        let mut later = FxMesh::default();
        assert_eq!(fx.posing(), [4]);
        fx.posed(4, Some(&elsewhere), false, EYE, &mut later);
        assert_eq!(middles(&later.verts), [points[2]], "where it was made");
    }

    /// A beat's layers drawn for a place of the test's own.
    fn drawn_at(book: &Book, look: u16, place: &Place, t: f32, own: f32) -> Vec<FxVertex> {
        let ctx = Ctx {
            side: Side::Foe,
            harmful: true,
            damage: Some(DamageType::Fire),
            first: false,
        };
        let mut mesh = FxMesh::default();
        book.draw(
            look,
            place,
            &ROW,
            t,
            own,
            &ctx,
            EYE,
            Pass::Unposed,
            &mut mesh,
        );
        mesh.verts
    }

    /// The bearing of `p` from `from`, in degrees from `zero`, 0 to 360.
    fn bearing(p: Vec3, from: Vec3, zero: f32) -> f32 {
        let d = (p - from).truncate();
        (d.y.atan2(d.x).to_degrees() - zero).rem_euclid(360.0)
    }

    /// FEEL.md 1.1, LOOK.md 13.15: a telegraph is the row's own shape and reach on the
    /// floor where it will land. A cone is the row's sector about the facing, its front a
    /// ring at the share of the reach the cast has run; a disc lies at the aim (at the
    /// feet when no aim is told, nowhere when the aim is nowhere); a rim stands whole, in
    /// dashes or in teeth, and a cone's sides stand with it; a disc is swept from the
    /// bearing that points back at the body, its hand the sweep's leading edge.
    #[test]
    fn a_telegraph_is_the_row_s_shape_where_it_will_land() {
        let feet = place().feet;
        let one = |layer: &[(&str, &str)]| book_of("cast", None, &[layer]);
        let (book, look) = one(&[
            ("shape", "sector"),
            ("at", "feet"),
            ("lift", "0.6"),
            ("arc", "row"),
            ("r", "reach"),
            ("ink", "fire"),
        ]);
        let cone = drawn(&book, look, 0.0, 0.4, Pass::Unposed);
        let far = |v: &[FxVertex], from: Vec3| {
            let d = v.iter().map(|v| (at(v) - from).truncate().length());
            d.fold(0.0, f32::max)
        };
        assert!((far(&cone, feet) - ROW.reach).abs() < 1e-3);
        for p in cone.iter().map(at) {
            let off = bearing(p, feet, 90.0 - 45.0);
            let apex = (p - feet).truncate().length() < 1e-3;
            assert!(apex || off <= 90.01 || off >= 359.99, "{p:?}");
            assert!((p.z - 0.6).abs() < 1e-4);
        }
        let (book, look) = one(&[
            ("shape", "sector"),
            ("at", "feet"),
            ("arc", "row"),
            ("r", "0 -> reach"),
            ("width", "4"),
            ("ink", "fire.C"),
        ]);
        let front = drawn(&book, look, 0.2, 0.4, Pass::Unposed);
        for p in front.iter().map(at) {
            let r = (p - feet).truncate().length();
            assert!((r - 32.0).abs() < 1e-3 || (r - 36.0).abs() < 1e-3, "{r}");
        }
        // A disc at the aim, in segments of 15 degrees.
        let (book, look) = one(&[
            ("shape", "sector"),
            ("at", "aim"),
            ("arc", "round"),
            ("r", "radius"),
            ("step", "15"),
            ("ink", "fire"),
        ]);
        let aim = Vec3::new(300.0, 80.0, 4.0);
        let there = Place {
            lands: Lands::At(aim),
            ..place()
        };
        let disc = drawn_at(&book, look, &there, 0.0, 0.4);
        assert_eq!(disc.len(), 24 * 6);
        assert!((far(&disc, aim) - ROW.radius).abs() < 1e-3);
        assert!(disc.iter().all(|v| v.pos[2] == aim.z));
        let untold = drawn_at(&book, look, &place(), 0.0, 0.4);
        assert!(
            (far(&untold, feet) - ROW.radius).abs() < 1e-3,
            "at the feet"
        );
        let nowhere = Place {
            lands: Lands::Nowhere,
            ..place()
        };
        assert!(drawn_at(&book, look, &nowhere, 0.0, 0.4).is_empty());
        // Its rim: 603 units of edge. In teeth 16 wide: 38, each a triangle with its apex 8
        // up. In dashes of 40 with 24 between: nine, each 25 degrees in four segments.
        let rim = |name: &'static str, value: &'static str| {
            let (book, look) = one(&[
                ("shape", "band"),
                ("at", "aim"),
                ("arc", "round"),
                ("r", "radius"),
                ("z", "0 | 8"),
                ("ink", "fire.E | fire.C"),
                (name, value),
            ]);
            drawn_at(&book, look, &there, 0.0, 0.4)
        };
        let teeth = rim("teeth", "16");
        assert_eq!(teeth.len(), 38 * 3);
        for tooth in teeth.chunks(3) {
            let (a, b, tip) = (at(&tooth[0]), at(&tooth[1]), at(&tooth[2]));
            assert!(a.z == aim.z && b.z == aim.z && (tip.z - aim.z - 8.0).abs() < 1e-4);
            assert!(
                ((a - b).length() - 15.86).abs() < 0.05,
                "{}",
                (a - b).length()
            );
        }
        let dashes = rim("dash", "40 | 24");
        assert_eq!(dashes.len(), 9 * 4 * 6);
        // A cone's sides stand with its rim: a quad each, or teeth (72 units: five each).
        let sides = |teeth: Option<&'static str>| {
            let mut layer = vec![
                ("shape", "edges"),
                ("at", "feet"),
                ("r", "reach"),
                ("z", "0 | 8"),
                ("ink", "fire.E | fire.C"),
            ];
            layer.extend(teeth.map(|t| ("teeth", t)));
            let (book, look) = one(&layer);
            drawn(&book, look, 0.0, 0.4, Pass::Unposed)
        };
        let whole = sides(None);
        assert_eq!(whole.len(), 2 * 6);
        for p in whole.iter().map(at) {
            let off = bearing(p, feet, 45.0);
            let apex = (p - feet).truncate().length() < 1e-3;
            assert!(apex || off < 0.01 || (off - 90.0).abs() < 0.01, "{off}");
            assert!(p.z == 0.0 || p.z == 8.0);
        }
        assert_eq!(sides(Some("16")).len(), 2 * 5 * 3);
        // Swept: a quarter of the cast, a quarter of the disc from the bearing back at
        // the body; the hand is the one line at the sweep's lead.
        let back = bearing(feet, aim, 0.0);
        let (book, look) = one(&[
            ("shape", "sector"),
            ("at", "aim"),
            ("arc", "round"),
            ("sweep", "0 -> 1"),
            ("r", "radius"),
            ("ink", "fire"),
        ]);
        let swept = drawn_at(&book, look, &there, 0.1, 0.4);
        assert!(!swept.is_empty());
        for p in swept.iter().map(at) {
            let centre = (p - aim).truncate().length() < 1e-3;
            let turned = bearing(p, aim, back);
            assert!(centre || turned <= 90.01 || turned >= 359.99, "{turned}");
        }
        let (book, look) = one(&[
            ("shape", "edges"),
            ("at", "aim"),
            ("arc", "round"),
            ("sweep", "0 -> 1"),
            ("r", "radius"),
            ("width", "3"),
            ("ink", "fire.C"),
        ]);
        let hand = drawn_at(&book, look, &there, 0.1, 0.4);
        assert_eq!(hand.len(), 6, "one line");
        let tip = hand.iter().map(at).fold(aim, |far, p| {
            match (p - aim).length() > (far - aim).length() {
                true => p,
                false => far,
            }
        });
        assert!(
            (bearing(tip, aim, back) - 90.0).abs() < 1.5,
            "at the sweep's lead"
        );
        // An arc of its own, in degrees about the facing: a guard's band.
        let (book, look) = book_of(
            "open",
            None,
            &[&[
                ("shape", "band"),
                ("at", "feet"),
                ("arc", "90"),
                ("r", "26"),
                ("z", "30 | 44"),
                ("ink", "fire"),
            ]],
        );
        let band = drawn(&book, look, 0.0, 0.0, Pass::Unposed);
        assert!(!band.is_empty());
        for p in band.iter().map(at) {
            let off = bearing(p, feet, 45.0);
            assert!(off <= 90.01 || off >= 359.99, "{off}");
            assert!(((p - feet).truncate().length() - 26.0).abs() < 1e-3);
        }
    }

    /// LOOK.md 13.15: copies move by themselves, in closed form (nothing is kept): they
    /// rise (a loop's copies a share of the loop apart), are flung out and up and fall,
    /// stand at a bolt's past places (fallen, thinner with age, none further back than it
    /// has flown) and lie back along its way; copies on the floor may be laid over an arc
    /// about the facing.
    #[test]
    fn copies_rise_are_flung_and_trail_a_bolt() {
        let middles = |v: &[FxVertex]| -> Vec<Vec3> { v.chunks(12).map(|g| at(&g[0])).collect() };
        let chest = place().feet + Vec3::Z * 32.0;
        let (book, look) = book_of(
            "cast",
            None,
            &[&[
                ("shape", "glint"),
                ("at", "chest"),
                ("n", "2"),
                ("rise", "0 -> 12 loop 2"),
                ("r", "1"),
                ("ink", "fire"),
            ]],
        );
        let risen = middles(&drawn(&book, look, 0.1, 0.4, Pass::Unposed));
        for (p, up) in risen.iter().zip([2.4, 8.4]) {
            assert!((*p - chest - Vec3::Z * up).length() < 1e-3, "{p:?}");
        }
        let (book, look) = book_of(
            "hit",
            Some("0.4"),
            &[&[
                ("shape", "glint"),
                ("at", "hit"),
                ("n", "3"),
                ("round", "floor"),
                ("fling", "60 | 80 | 120"),
                ("r", "1.5"),
                ("ink", "fire"),
            ]],
        );
        let hit = place().at;
        let flung = middles(&drawn(&book, look, 0.2, 0.4, Pass::Unposed));
        assert_eq!(flung.len(), 3);
        for p in &flung {
            let d = *p - hit;
            assert!((d.truncate().length() - 12.0).abs() < 1e-3, "{d:?}");
            assert!((d.z - 13.6).abs() < 1e-3, "{d:?}");
        }
        // Behind a bolt that has flown 120 units at 1,000 a second.
        let bolt = Place {
            at: Vec3::new(500.0, 0.0, 40.0),
            vel: Vec3::X * 1000.0,
            flown: 120.0,
            ..Place::default()
        };
        let (book, look) = book_of(
            "travel",
            None,
            &[&[
                ("shape", "glint"),
                ("at", "bolt"),
                ("n", "3"),
                ("back", "0.05"),
                ("r", "1.5"),
                ("ink", "fire"),
            ]],
        );
        let embers = drawn_at(&book, look, &bolt, 0.3, 0.0);
        assert_eq!(
            embers.len(),
            2 * 12,
            "the third is further back than it has flown"
        );
        for (k, p) in middles(&embers).iter().enumerate() {
            let ago = (k + 1) as f32 * 0.05;
            let want = bolt.at - Vec3::X * (1000.0 * ago) - Vec3::Z * (60.0 * ago * ago);
            assert!((*p - want).length() < 1e-3, "{p:?}");
            let alpha = embers[k * 12].color[3];
            assert!(
                (alpha - (1.0 - (k + 1) as f32 / 4.0)).abs() < 1e-5,
                "{alpha}"
            );
        }
        let (book, look) = book_of(
            "travel",
            None,
            &[&[
                ("shape", "tongue"),
                ("at", "bolt"),
                ("n", "4"),
                ("behind", "9"),
                ("height", "8"),
                ("half", "2"),
                ("ink", "fire.C | fire"),
            ]],
        );
        let lying = drawn_at(&book, look, &bolt, 0.3, 0.0);
        assert_eq!(lying.len(), 4 * 3);
        for (k, tongue) in lying.chunks(3).enumerate() {
            let base = (at(&tongue[0]) + at(&tongue[1])) * 0.5;
            let behind = (k + 1) as f32 * 9.0;
            assert!((base - (bolt.at - Vec3::X * behind)).length() < 1e-3);
            assert!((at(&tongue[2]) - (bolt.at - Vec3::X * (behind + 8.0))).length() < 1e-3);
        }
        // A fan on the floor: five over 48 degrees about the facing (+Y), 60 out.
        let (book, look) = book_of(
            "release",
            Some("0.35"),
            &[&[
                ("shape", "glint"),
                ("at", "feet"),
                ("n", "5"),
                ("round", "floor"),
                ("arc", "48"),
                ("out", "60"),
                ("r", "2"),
                ("ink", "fire"),
            ]],
        );
        let fan = middles(&drawn(&book, look, 0.0, 0.35, Pass::Unposed));
        assert_eq!(fan.len(), 5);
        for (k, p) in fan.iter().enumerate() {
            let off = bearing(*p, place().feet, 90.0 - 24.0);
            assert!((off - k as f32 * 12.0).abs() < 0.01, "{off}");
            assert!(((*p - place().feet).length() - 60.0).abs() < 1e-3);
        }
    }

    /// FEEL.md 6, SORCERESS-KIT.md 4.1: the first person's form of what stands on the own
    /// pose: a third of its size about its anchor, never larger on the frame than 60
    /// pixels of 1080 lines, and no glow of the free hand, which the view does not show.
    #[test]
    fn the_first_person_s_form_is_a_third_and_at_most_sixty_pixels() {
        let head: &[(&str, &str)] = &[
            ("shape", "glint"),
            ("at", "staff_head"),
            ("r", "12"),
            ("ink", "fire"),
        ];
        let palm: &[(&str, &str)] = &[
            ("shape", "glint"),
            ("at", "palm_l"),
            ("r", "3"),
            ("ink", "fire"),
        ];
        let (book, look) = book_of("cast", None, &[head, palm]);
        let size = |v: &[FxVertex], about: Vec3| {
            let d = v.iter().map(|v| (at(v) - about).length());
            d.fold(0.0, f32::max)
        };
        for (far, want) in [(51.0, 4.0), (16.5, 60.0 / 704.0 * 16.5)] {
            let p = EYE + Vec3::X * far;
            let points = [Vec3::ZERO, Vec3::ZERO, p];
            let first = drawn(&book, look, 0.0, 0.4, Pass::Posed(Some(&points), true));
            assert_eq!(first.len(), 12, "the head's glow alone");
            assert!((size(&first, p) - want).abs() < 1e-3, "{}", size(&first, p));
            assert_eq!(at(&first[0]), p, "about its anchor");
            let third = drawn(&book, look, 0.0, 0.4, Pass::Posed(Some(&points), false));
            assert_eq!(third.len(), 24);
            assert!((size(&third[..12], p) - 12.0).abs() < 1e-3);
        }
    }

    /// FEEL.md 2, LOOK.md 13.15: the moments of a kit, made from what a client receives. A
    /// cast that ran its time is let go (its `release` on the body) and one that ended
    /// sooner is cut; a bolt that ends has its `impact_body` on a body and its `impact` on
    /// the world; a bolt that bursts has one burst at its area's size, and the zone's area
    /// of it makes no second; a word of a hit by an ability that has just made an area is
    /// a body it `caught`; a beat with no layers of its own draws nothing, whatever the
    /// recipe is like; a guard is `open` while it is up, a `whiff` after a quarter of a
    /// second, and one that came down sooner was `parried`.
    #[test]
    fn the_moments_of_a_kit_are_made_from_what_a_client_receives() {
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| Of::acting(pack.find(key).expect("in the test pack") + 1);
        let mut m = own_recipes();
        let glint = |at: &'static str, r: &'static str| {
            vec![("shape", "glint"), ("at", at), ("r", r), ("ink", "fire")]
        };
        m.fx.push(FxEntry {
            key: "test/kit".into(),
            like: Some("verb/projectile".into()),
            beats: vec![
                beat("release", Some("0.12"), &[&glint("spawn", "14")]),
                beat("cut", Some("0.3"), &[&glint("chest", "6")]),
                beat("impact", Some("0.3"), &[&glint("impact", "radius")]),
                beat("impact_body", Some("0.3"), &[&glint("impact", "16")]),
                beat("caught", Some("0.3"), &[&glint("hit", "5")]),
                beat("hit", Some("0.1"), &[]),
                beat(
                    "open",
                    None,
                    &[&[
                        ("shape", "band"),
                        ("at", "feet"),
                        ("arc", "90"),
                        ("r", "26"),
                        ("z", "30 | 44"),
                        ("ink", "fire"),
                    ]],
                ),
                beat("whiff", Some("0.4"), &[&glint("chest", "3")]),
                beat("parried", Some("0.3"), &[&glint("chest", "9")]),
            ],
        });
        for key in ["firebolt", "fireball", "parry"] {
            let row = m.abilities.iter_mut().find(|a| a.key == key);
            row.expect("a row of the content").fx = Some("test/kit".into());
        }
        let mut fx = Effects::default();
        fx.know(Some(&m), Some(&pack));
        // The radius of the one glint a frame draws, about its middle.
        let drew = |verts: &[FxVertex]| -> Vec<f32> {
            let glints = verts.chunks(12);
            glints.map(|g| (at(&g[1]) - at(&g[0])).length()).collect()
        };
        let near = |got: &[f32], want: &[f32]| {
            got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-2)
        };
        let has = |v: &[FxVertex], want: f32| drew(v).iter().any(|r| (r - want).abs() < 1e-2);
        // A Firebolt cast for its 0.2 s, then let go: the release, for its 0.12 s.
        for _ in 0..13 {
            frame(&mut fx, &body(2, anim::CAST, None), id("firebolt"), 0.2);
        }
        let released = frame(&mut fx, &body(2, anim::IDLE, None), Of::Unknown, 0.0);
        assert!(near(&drew(&released), &[14.0]), "{:?}", drew(&released));
        // Cut after five frames: no release, the cut.
        for _ in 0..20 {
            frame(&mut fx, &body(2, anim::IDLE, None), Of::Unknown, 0.0);
        }
        for _ in 0..5 {
            frame(&mut fx, &body(2, anim::CAST, None), id("firebolt"), 0.2);
        }
        let cut = frame(&mut fx, &body(2, anim::STAGGER, None), Of::Unknown, 0.0);
        assert!(near(&drew(&cut), &[6.0]), "{:?}", drew(&cut));
        for _ in 0..30 {
            frame(&mut fx, &body(2, anim::IDLE, None), Of::Unknown, 0.0);
        }
        // An own Firebolt that ends on a body, and one that ends on the floor.
        let world = gm_core::collide::BoxWorld::floor();
        let shot = |of: Of, vel: Vec3| super::super::Shot {
            tick: 9,
            from: Vec3::new(0.0, 0.0, 40.0),
            vel,
            fall: 0.0,
            radius: 4.0,
            life: 3.0,
            pierce: 0,
            ink: super::super::By {
                of,
                damage: Some(DamageType::Fire),
                side: Side::Own,
            },
        };
        let flown = |fx: &mut Effects, bodies: &[(u32, gm_core::geom::Capsule)]| {
            let mut all = Vec::new();
            for _ in 0..40 {
                let mut mesh = FxMesh::default();
                fx.begin(DT);
                fx.fly(&world, bodies);
                fx.draw(EYE, &mut mesh);
                fx.end();
                all.push(mesh.verts);
            }
            all
        };
        let dummy = gm_core::geom::Capsule::upright(Vec3::new(200.0, 0.0, 0.0), 14.0, 56.0);
        fx.launch(shot(id("firebolt"), Vec3::X * 1400.0));
        let frames = flown(&mut fx, &[(5, dummy)]);
        assert!(frames.iter().any(|v| has(v, 16.0)), "on a body");
        assert!(frames.iter().all(|v| !has(v, 4.0)), "not the world's");
        fx.launch(shot(id("firebolt"), Vec3::new(1000.0, 0.0, -400.0)));
        let frames = flown(&mut fx, &[]);
        assert!(
            frames.iter().any(|v| near(&drew(v), &[4.0])),
            "on the world"
        );
        // A Fireball bursts once, at its area's size (the test pack's), and the zone's
        // area of it adds no burst; a hit told then is a body the area caught.
        let (_, _, radius) = fx.book.area(id("fireball")).expect("it bursts");
        fx.launch(shot(id("fireball"), Vec3::X * 900.0));
        let frames = flown(&mut fx, &[(5, dummy)]);
        let bursts = frames.iter().filter(|v| has(v, radius)).count();
        assert!(bursts > 0 && frames.iter().all(|v| !has(v, 16.0)));
        fx.launch(shot(id("fireball"), Vec3::X * 900.0));
        flown(&mut fx, &[(5, dummy)]);
        let mut mesh = FxMesh::default();
        fx.begin(DT);
        fx.area(
            77,
            Vec3::new(186.0, 0.0, 0.0),
            radius,
            true,
            id("fireball"),
            &mut mesh,
        );
        fx.hit_as(id("fireball"));
        fx.seen_hit(Vec3::new(200.0, 0.0, 30.0), 5, 3);
        mesh.clear();
        fx.draw(EYE, &mut mesh);
        fx.end();
        let radii = drew(&mesh.verts);
        let burst = |radii: &[f32]| radii.iter().any(|r| (r - radius).abs() < 1e-2);
        assert!(!burst(&radii), "no second burst: {radii:?}");
        assert!(
            radii.iter().any(|r| (r - 5.0).abs() < 1e-2),
            "caught: {radii:?}"
        );
        // (An area of it that comes when no bolt of it has just burst makes its burst.)
        for _ in 0..80 {
            fx.begin(DT);
            fx.end();
        }
        let mut mesh = FxMesh::default();
        fx.begin(DT);
        fx.area(
            78,
            Vec3::new(186.0, 0.0, 0.0),
            radius,
            true,
            id("fireball"),
            &mut mesh,
        );
        mesh.clear();
        fx.draw(EYE, &mut mesh);
        fx.end();
        assert!(burst(&drew(&mesh.verts)), "{:?}", drew(&mesh.verts));
        // The Firebolt's hit has no layers of its own: no spark, whatever it is like.
        for _ in 0..80 {
            fx.begin(DT);
            fx.end();
        }
        let mut mesh = FxMesh::default();
        fx.begin(DT);
        fx.hit_as(id("firebolt"));
        fx.seen_hit(Vec3::new(200.0, 0.0, 30.0), 5, 6);
        fx.draw(EYE, &mut mesh);
        fx.end();
        assert!(mesh.verts.is_empty(), "{:?}", drew(&mesh.verts));
        // The own body's aimed area lands where it was aimed as its cast is let go, by
        // the prediction, and the zone's area of it adds no second strike; another body's
        // is made when the zone's area comes.
        let own = super::super::super::avatars::OWN;
        let aimed = Vec3::new(400.0, 50.0, 0.0);
        m.fx.push(FxEntry {
            key: "test/seal".into(),
            like: Some("verb/area_effect".into()),
            beats: vec![beat("release", Some("0.35"), &[&glint("impact", "radius")])],
        });
        let row = m.abilities.iter_mut().find(|a| a.key == "seal_of_silence");
        row.expect("a row of the content").fx = Some("test/seal".into());
        let mut fx = Effects::default();
        fx.know(Some(&m), Some(&pack));
        let (_, _, disc) = fx.book.area(id("seal_of_silence")).expect("an area");
        let strikes = |fx: &mut Effects, key: u32| {
            for _ in 0..27 {
                let mut mesh = FxMesh::default();
                fx.begin(DT);
                fx.acting(key, id("seal_of_silence"), 0.4);
                fx.aimed(key, Some(aimed));
                fx.fighter(&body(key, anim::CAST, None), &mut mesh);
                fx.end();
            }
            frame(fx, &body(key, anim::IDLE, None), Of::Unknown, 0.0)
        };
        let let_go = strikes(&mut fx, own);
        assert!(has(&let_go, disc), "the own strike, at its release");
        assert!(
            (at(&let_go[0]) - aimed).length() < 1e-3,
            "where it was aimed"
        );
        let mut mesh = FxMesh::default();
        fx.begin(DT);
        let made = fx.moments[2].len();
        fx.area(90, aimed, disc, true, id("seal_of_silence"), &mut mesh);
        assert_eq!(fx.moments[2].len(), made, "the zone's area adds none");
        fx.end();
        for _ in 0..80 {
            fx.begin(DT);
            fx.end();
        }
        let another = strikes(&mut fx, 6);
        assert!(!has(&another, disc), "another's waits for the zone's area");
        // A guard: open while it is up; its whiff once it is still up a quarter of a
        // second on; one that came down sooner met a blow.
        let open = frame(&mut fx, &body(3, anim::PARRY, None), Of::Unknown, 0.0);
        assert!(!open.is_empty() && open.iter().all(|v| v.pos[2] >= 30.0));
        let mut whiffs = 0;
        for _ in 0..40 {
            let v = frame(&mut fx, &body(3, anim::PARRY, None), Of::Unknown, 0.0);
            whiffs += usize::from(has(&v[v.len() - 12..], 3.0));
        }
        assert!(whiffs > 0 && whiffs <= 26, "for its 0.4 s: {whiffs}");
        for _ in 0..40 {
            frame(&mut fx, &body(3, anim::IDLE, None), Of::Unknown, 0.0);
        }
        for _ in 0..6 {
            frame(&mut fx, &body(3, anim::PARRY, None), Of::Unknown, 0.0);
        }
        let met = frame(&mut fx, &body(3, anim::IDLE, None), Of::Unknown, 0.0);
        assert!(near(&drew(&met), &[9.0]), "{:?}", drew(&met));
    }

    /// LOOK.md 13.15: a glow on a thing's surface stands before the thing, toward the eye
    /// (`fore`), and a layer said `seen = "outside"` is not drawn for the own body in the
    /// first person, where there is no body for it to stand round.
    #[test]
    fn a_glow_stands_before_its_anchor_and_a_ring_is_seen_from_outside() {
        let glow: &[(&str, &str)] = &[
            ("shape", "glint"),
            ("at", "chest"),
            ("fore", "8"),
            ("r", "6"),
            ("ink", "fire"),
        ];
        let ring: &[(&str, &str)] = &[
            ("shape", "wall"),
            ("at", "feet"),
            ("r", "20"),
            ("height", "6"),
            ("seen", "outside"),
            ("ink", "fire"),
        ];
        let (book, look) = book_of("cast", None, &[glow, ring]);
        let chest = place().feet + Vec3::Z * 32.0;
        let draw = |first: bool| {
            let ctx = Ctx {
                side: Side::Own,
                harmful: true,
                damage: Some(DamageType::Fire),
                first,
            };
            let mut mesh = FxMesh::default();
            book.draw(
                look,
                &place(),
                &ROW,
                0.0,
                0.4,
                &ctx,
                EYE,
                Pass::Unposed,
                &mut mesh,
            );
            mesh.verts
        };
        let outside = draw(false);
        assert_eq!(outside.len(), 12 + 144, "the glow and the ring");
        let toward = (EYE - chest).normalize();
        assert!((at(&outside[0]) - (chest + toward * 8.0)).length() < 1e-3);
        let first = draw(true);
        assert_eq!(first.len(), 12, "the glow alone");
    }
}
