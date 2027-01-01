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
use gm_core::vocab::{DamageType, Origin, Projectile, Status, StatusTarget, Trigger, Verb};
use gm_model::fx::{
    Anchor, Arc, BEATS, Beat, Chosen, EYE_UP, Inner, Layer, OVER_UP, Row, SPAWN_OFF, Shape, Term,
    Tone,
};
use gm_model::manifest::Manifest;
use gm_model::sound::{VERBS, verb_index};

use super::moves::Does;
use super::swath::{KEPT_SECS, Swath, Swung, drawn};
use super::{FxMesh, Rgba, Side};

/// The verbs, as `gm_model::sound::VERBS` counts them.
pub const MELEE: u8 = 0;
pub const PROJECTILE: u8 = 1;
pub const AREA: u8 = 2;
pub const STATUS: u8 = 3;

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
pub(super) struct Drawn {
    pub(super) layer: Layer,
    colour: [Colour; 2],
    /// The first ink's edge tone: a tongue's dark copy.
    dark: Colour,
    /// The second ink's main and edge tones: what a swath cools to.
    cool: [Colour; 2],
    /// The point of the pose it stands on (`Book::points`' place), when it stands on one;
    /// `BETWEEN` for the middle between the two palms.
    pose: Option<u8>,
    /// Which of the book's ways through the air a swath lies in (`Book::swept`).
    swept: u8,
}

impl Drawn {
    /// Whether it waits for the body to be posed: it stands on a point of the pose, or is there
    /// only where the pose's hand is bare.
    fn of_the_pose(&self) -> bool {
        self.pose.is_some() || self.layer.bare
    }
}

/// A layer's `pose` that is no point of its own: between the palms (`at = "hands"`).
const BETWEEN: u8 = u8::MAX;
/// The points every pose has before the table's: the palms, and the far end of what the
/// right hand holds.
const OWN_POINTS: usize = 3;
pub const TIP: usize = 2;
/// Where that end is at rest, in the body's frame: over the right shoulder.
const TIP_REST: [f32; 3] = [-6.0, -10.0, 74.0];

/// Which of a beat's layers a call draws: those that stand on the body itself or on a
/// place (drawn when the frame hands the thing over), or those that stand on its pose
/// (drawn once the bodies are posed: the points as the drawn pose has them, in
/// `Book::points`' order; none: at rest).
#[derive(Clone, Copy, Debug)]
pub enum Pass<'a> {
    Unposed,
    Posed(Option<&'a [Vec3]>),
}

/// From how far on a blow's mark on whom it met is as large as its recipe says, in units: the
/// Action camera's distance and more.
const HIT_NEAR: f32 = 150.0;

/// How far apart the streaks of a `link` land on whom they strike, in units.
const LINK_WIDE: f32 = 26.0;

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
/// of its first step, the kind of its first damage, its bolt's size, and the whole angle
/// of its area where that is a cone (360 for every other).
#[derive(Clone, Copy, Debug)]
struct Known {
    recipe: Option<u16>,
    verb: u8,
    damage: Option<DamageType>,
    /// The kind of its first blow's damage.
    blow: Option<DamageType>,
    radius: f32,
    /// How many bolts it lets go at once.
    count: u32,
    /// How fast it flies.
    speed: f32,
    arc_deg: f32,
    /// Its area goes out from the body itself (`self_feet`, `self_eyes`, a weapon's place),
    /// not from where it is aimed or where something struck.
    afoot: bool,
    /// All it does lands on its caster alone (`Ability::on_the_caster_alone`).
    own: bool,
    /// How far before the body's feet its area lies (`ahead`), else 0.
    ahead: f32,
    /// Its area is laid where its caster aims.
    aimed: bool,
    /// The statuses its areas put on whom they catch, a bit each.
    lays: u32,
    /// Every how many ticks an area of it that lies a while pulses; 0 for one that does not.
    every: u32,
    /// Its areas take the banes off whom they catch.
    washes: bool,
    /// It puts its caster elsewhere at once (`blink`).
    blinks: bool,
    /// Its bolt goes to one of the caster's side or stays with him (`Projectile::a_gift`).
    gift: bool,
    /// Its bolt takes the boons off whom it meets.
    strips: bool,
    /// How many ticks after it is let go its area, laid where the caster aims, begins.
    delay: u32,
    /// Its bolt lays an area where it ends: that area makes the `impact`.
    bursts: bool,
    /// Its moves and its guards (`fx/moves.rs`).
    does: Does,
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
    /// Whether it is a body's (its feet, its chest, its facing are there) or a point's.
    pub body: bool,
    pub feet: Vec3,
    pub chest: f32,
    pub yaw: f32,
    pub at: Vec3,
    pub vel: Vec3,
    pub flown: f32,
    /// The row's `reach` is counted from the feet (an area the body lets go: the zone
    /// measures it on the floor plan from there), so a layer that stands before the feet
    /// has that much less of it to go, and ends where the area ends.
    pub afoot: bool,
    /// How much of it has gone, 0 to 1: an area that is over goes on being drawn while its
    /// `ends` lasts, thinner and sunk by this.
    pub gone: f32,
    /// The own body in the first person with a weapon in its view: no pose says what it holds.
    pub armed: bool,
    /// Of a hit: the way the head of the weapon that struck was moving (zero: nobody knows).
    pub blade: Vec3,
    /// The chest of whoever struck the blow that landed here, where the frame knows him: where
    /// a `link` comes from.
    pub whence: Option<Vec3>,
}

/// The way a thing at a place goes: a bolt's, the way a blow came where one landed, else the
/// facing of the body.
fn way_of(place: &Place, fwd: Vec3) -> Vec3 {
    if place.vel.length_squared() > 1e-6 {
        place.vel.normalize()
    } else {
        fwd
    }
}

/// Whether the body a pass draws strikes with nothing in its right hand: its weapon's far end
/// is its palm. A body drawn without a pose counts as one, but for the own in the first person
/// with a weapon in its view.
fn bare_handed(pass: Pass, place: &Place) -> bool {
    match pass {
        Pass::Posed(Some(points)) if points.len() > TIP => {
            points[TIP].distance_squared(points[1]) < BARE_REACH * BARE_REACH
        }
        _ => !place.armed,
    }
}

/// A right hand that reaches no farther than this past its palm holds nothing, in units.
const BARE_REACH: f32 = 4.0;

/// The way a cut runs: the blade's, else level across the way the blow came.
fn cut_of(place: &Place, fwd: Vec3) -> Vec3 {
    let across = || Vec3::Z.cross(way_of(place, fwd)).normalize_or(Vec3::Y);
    place.blade.try_normalize().unwrap_or_else(across)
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
    /// The recipe of each kind of blow (`blow/<kind>`), in `DamageType`'s order: what draws a
    /// blow whose row names none (`common`).
    blows: [Option<u16>; gm_model::fx::KINDS],
    /// The inks that are chosen, by `Chosen` and its case.
    chosen: [Vec<Tones>; 4],
    /// The zone's pack, by `acting - 1`.
    pack: Vec<Known>,
    /// The own kit's slots: the pack's id of each.
    kit: Vec<u16>,
    /// The points of a pose the layers stand on: the left palm, the right palm, the far end
    /// of what the right hand holds, then the table's (`[[point]]`): which hand's prop, where
    /// in the prop's space, where at rest.
    points: Vec<(bool, Vec3, Vec3)>,
    /// What the swaths are swept by, each once: the point its inner side begins at and its
    /// head. The first is the right palm and the far end of what the right hand holds.
    swept: Vec<[u8; 2]>,
    /// The looks that have a layer standing on the pose.
    posed: Vec<bool>,
    /// The looks of the blows' families and of what is like them (`blow/<kind>`): what of them
    /// stands where a blow landed is drawn no larger for an eye a hand's width from it.
    of_blows: Vec<bool>,
    /// The recipe of each status (`status/<key>`), by its bit: what a body that carries it
    /// looks like.
    statuses: Vec<Option<u16>>,
}

const WHITE: Tones = [[1.0; 3]; 3];

impl Book {
    /// The manifest's recipes, resolved for the zone's pack when there is one. A layer this
    /// client cannot read (a newer table's shape or field, an ink the manifest has not) is
    /// left out: it draws what it knows.
    pub fn new(manifest: Option<&Manifest>, pack: Option<&ContentPack>) -> Book {
        let mut book = Book {
            swept: vec![[1, TIP as u8]],
            ..Book::default()
        };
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
                    let cool = |tone: Tone| match layer.ink[1].chosen {
                        Some(chosen) => Some(Colour::Chosen(chosen, tone)),
                        None => Some(Colour::Fixed(tones(&layer.ink[1].key)?[tone as usize])),
                    };
                    let cool = [cool(Tone::Main)?, cool(Tone::Edge)?];
                    let stands = |at: &Anchor| match at {
                        Anchor::PalmL => Some(Some(0)),
                        Anchor::PalmR => Some(Some(1)),
                        Anchor::Hands => Some(Some(BETWEEN)),
                        Anchor::Tip => Some(Some(TIP as u8)),
                        Anchor::Point(key) => {
                            let i = m.points.iter().position(|p| &p.key == key)?;
                            Some(Some((OWN_POINTS + i) as u8))
                        }
                        _ => Some(None),
                    };
                    let pose = match layer.shape {
                        Shape::Ghost => Some(BETWEEN),
                        _ => stands(&layer.at)?,
                    };
                    let root = match &layer.root {
                        Some(at) => stands(at)??,
                        None => 1,
                    };
                    let swept = match (layer.shape, pose) {
                        (Shape::Swath, Some(head)) => book.sweeper([root, head]),
                        _ => 0,
                    };
                    Some(Drawn {
                        layer,
                        colour,
                        dark,
                        cool,
                        pose,
                        swept,
                    })
                });
                let look = Look {
                    layers: layers.collect(),
                    lasts,
                };
                book.posed.push(look.layers.iter().any(|d| d.of_the_pose()));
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
        book.of_blows = vec![false; book.looks.len()];
        for (i, beats) in book.recipes.iter().enumerate() {
            // (By the whole chain of what it is like, which is four long at most.)
            let like = |at: &usize| m.fx[*at].like.as_deref().and_then(index);
            let chain = std::iter::successors(Some(i), like).take(5);
            if chain
                .into_iter()
                .any(|at| m.fx[at].key.starts_with("blow/"))
            {
                for look in beats.iter().flatten() {
                    book.of_blows[*look as usize] = true;
                }
            }
        }
        for (v, name) in VERBS.iter().enumerate() {
            book.verbs[v] = index(&format!("verb/{name}")).map(|i| i as u16);
        }
        for (kind, name) in gm_model::fx::DAMAGES[..gm_model::fx::KINDS]
            .iter()
            .enumerate()
        {
            book.blows[kind] = index(&format!("blow/{name}")).map(|i| i as u16);
        }
        book.statuses = Status::ALL
            .iter()
            .map(|s| index(&format!("status/{}", s.name())).map(|i| i as u16))
            .collect();
        let rest = Vec3::from(PALM_REST);
        book.points = vec![
            (true, Vec3::ZERO, rest),
            (false, Vec3::ZERO, rest * Vec3::new(1.0, -1.0, 1.0)),
            (false, Vec3::ZERO, Vec3::from(TIP_REST)),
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
                        does: Does::of(&d.ability),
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
                        blow: verbs().find_map(|v| match v {
                            Verb::MeleeArc(arc) => Some(arc.damage.dtype),
                            _ => None,
                        }),
                        radius: bolt.map_or(0.0, |p| p.radius),
                        count: bolt.map_or(1, |p| p.count.max(1) as u32),
                        speed: bolt.map_or(0.0, |p| p.speed),
                        arc_deg: verbs()
                            .find_map(|v| match v {
                                Verb::AreaEffect(area) => match area.shape {
                                    gm_core::vocab::Shape::Cone { half_angle_deg, .. } => {
                                        Some(half_angle_deg * 2.0)
                                    }
                                    _ => None,
                                },
                                _ => None,
                            })
                            .unwrap_or(360.0),
                        afoot: verbs()
                            .any(|v| matches!(v, Verb::AreaEffect(area) if area.from_the_body())),
                        own: d.ability.on_the_caster_alone(),
                        ahead: verbs()
                            .find_map(|v| match v {
                                Verb::AreaEffect(area) => match area.origin {
                                    Origin::Ahead { distance } => Some(distance),
                                    _ => None,
                                },
                                _ => None,
                            })
                            .unwrap_or(0.0),
                        aimed: verbs().any(|v| {
                            matches!(v, Verb::AreaEffect(area)
                                if matches!(area.origin, Origin::Aim { .. }))
                        }),
                        lays: verbs()
                            .filter_map(|v| match v {
                                Verb::AreaEffect(area) => Some(&area.effects),
                                _ => None,
                            })
                            .flatten()
                            .filter(|s| s.target != StatusTarget::Actor)
                            .fold(0, |mask, s| mask | 1 << s.status.index()),
                        every: verbs()
                            .find_map(|v| match v {
                                Verb::AreaEffect(area) if area.duration > 0 => Some(area.interval),
                                _ => None,
                            })
                            .unwrap_or(0),
                        washes: verbs().any(|v| {
                            matches!(v, Verb::AreaEffect(area)
                                if area.effects.iter().any(|s| s.status == Status::Cleanse
                                    && s.target != StatusTarget::Actor))
                        }),
                        blinks: verbs().any(|v| {
                            matches!(v, Verb::MoveSelf(m)
                                if matches!(m.kind, gm_core::vocab::MoveKind::Blink { .. }))
                        }),
                        gift: bolt.is_some_and(Projectile::a_gift),
                        strips: bolt.is_some_and(|p| {
                            (p.on_hit.iter()).any(|t| {
                                matches!(t, Trigger::Status(s)
                                if s.status == Status::Dispel && s.target == StatusTarget::Hit)
                            })
                        }),
                        bursts: bolt.is_some_and(|p| {
                            let mut ends = p.on_hit.iter().chain(&p.on_expire);
                            ends.any(|t| matches!(t, Trigger::Area(_)))
                        }),
                        delay: verbs()
                            .find_map(|v| match v {
                                Verb::AreaEffect(area)
                                    if matches!(area.origin, Origin::Aim { .. }) =>
                                {
                                    Some(area.delay)
                                }
                                _ => None,
                            })
                            .unwrap_or(0),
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
        self.pack.get((self.id_of(of)? as usize).checked_sub(1)?)
    }

    /// The ability by the pack's id (its place in the pack and one).
    pub fn id_of(&self, of: Of) -> Option<u16> {
        match of {
            Of::Pack(id) => Some(id),
            Of::Kit(slot) => self.kit.get(slot as usize).copied(),
            Of::Recipe(_) | Of::Unknown => None,
        }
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

    /// How many bolts the ability lets go at once.
    pub(super) fn count(&self, of: Of) -> u32 {
        self.known(of).map_or(1, |k| k.count)
    }

    /// Whether the ability shoots a ball out of a barrel.
    pub(super) fn a_gun(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.speed >= super::BULLET)
    }

    /// The whole angle of the ability's area: its cone's, where the client knows the
    /// ability and its area is one; else all round.
    pub fn arc(&self, of: Of) -> f32 {
        self.known(of).map_or(360.0, |k| k.arc_deg)
    }

    /// Whether the ability's area goes out from the body that lets it go: a breath, a
    /// burst round the feet. What the client knows of the row; no for one it does not know.
    pub fn afoot(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.afoot)
    }

    /// How far before the feet of the body the ability's area lies, when it goes out there.
    pub fn ahead(&self, of: Of) -> f32 {
        self.known(of).map_or(0.0, |k| k.ahead)
    }

    /// Whether the ability's area is laid where its caster aims, away from the body.
    pub fn aimed(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.aimed)
    }

    /// Whether all the ability does lands on its caster alone; no for one the client does not
    /// know.
    pub fn own(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.own)
    }

    /// The statuses its areas put on whom they catch, a bit each.
    pub fn lays(&self, of: Of) -> u32 {
        self.known(of).map_or(0, |k| k.lays)
    }

    /// Every how many ticks the ability's area pulses while it lies (0: it does not).
    pub fn every(&self, of: Of) -> u32 {
        self.known(of).map_or(0, |k| k.every)
    }

    /// Whether the ability's area takes the banes off whom it catches.
    pub fn washes(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.washes)
    }

    /// Whether the ability puts its caster elsewhere at once.
    pub fn blinks(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.blinks)
    }

    /// Whether the ability's bolt is a gift (`fx/gift.rs`).
    pub fn gift(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.gift)
    }

    /// Whether the ability's bolt takes the boons off whom it meets.
    pub fn strips(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.strips)
    }

    /// Whether the bolt of `of` lays an area where it ends.
    pub fn bursts(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.bursts)
    }

    /// How many ticks what carries the ability's area to its place flies (`fx/wake.rs`): the
    /// row's delay, where its own recipe has a `travel`; 0 for an area that nothing carries.
    pub fn carried(&self, of: Of) -> u32 {
        let known = self.known(of).filter(|k| k.recipe.is_some());
        let flies = |_: &&Known| self.find(of, Beat::Travel, Maker::Verb(AREA)).is_some();
        known.filter(flies).map_or(0, |k| k.delay)
    }

    /// How many ticks the ability's area lies where it was aimed before it strikes, and warns;
    /// 0 for one that strikes at once or that something carries there.
    pub fn warns(&self, of: Of) -> u32 {
        let waits = self.known(of).map_or(0, |k| k.delay);
        waits - self.carried(of)
    }

    /// Whether what stands of the ability's area is a warning: some of it is `sudden`.
    pub fn warned(&self, of: Of) -> bool {
        let look = self.find(of, Beat::Stands, Maker::Verb(AREA));
        look.is_some_and(|look| self.layers(look).any(|d| d.layer.sudden))
    }

    /// The layers of a look.
    pub(super) fn layers(&self, look: u16) -> impl Iterator<Item = &Drawn> {
        let look = self.looks.get(look as usize);
        look.into_iter().flat_map(|l| &l.layers)
    }

    /// A layer's first or second colour, for what is drawn.
    pub(super) fn rgb(&self, d: &Drawn, i: usize, ctx: &Ctx) -> [f32; 3] {
        match d.colour[i] {
            Colour::Fixed(rgb) => rgb,
            Colour::Chosen(chosen, tone) => self.tones(chosen, ctx)[tone as usize],
        }
    }

    /// The recipe of the status whose bit is `bit`, if it has one.
    pub fn status(&self, bit: u8) -> Option<Of> {
        (*self.statuses.get(bit as usize)?).map(Of::Recipe)
    }

    /// Whether the look shows an emblem: what stands for the ability goes with its body.
    pub fn stands_for(&self, look: u16) -> bool {
        let layers = self.looks.get(look as usize).map(|l| &l.layers);
        layers.is_some_and(|l| l.iter().any(|d| d.layer.shape == Shape::Emblem))
    }

    /// Whether the look leaves something where it was made (its layers at `impact`): the smoke
    /// of one who hides.
    pub fn left_there(&self, look: u16) -> bool {
        let layers = self.looks.get(look as usize).map(|l| &l.layers);
        layers.is_some_and(|l| l.iter().any(|d| d.layer.at == Anchor::Impact))
    }

    /// Whether the look shows a knife or an arrow: where one struck a body it sticks in it, and
    /// goes with it.
    pub fn sticks(&self, look: u16) -> bool {
        self.shows(look, Shape::Knife) || self.shows(look, Shape::Arrow)
    }

    /// Whether the look has a layer of that shape.
    pub fn shows(&self, look: u16, shape: Shape) -> bool {
        self.layers(look).any(|d| d.layer.shape == shape)
    }

    /// What the `tint` layers of a look multiply the colours of its body by, at the beat's
    /// time `t`.
    pub fn tint(&self, look: u16, t: f32, own: f32, ctx: &Ctx) -> [f32; 3] {
        let mut all = [1.0; 3];
        let layers = self.looks.get(look as usize).map(|l| &l.layers);
        for d in layers.into_iter().flatten() {
            if d.layer.shape != Shape::Tint || d.layer.sides & ctx.side.bit() == 0 {
                continue;
            }
            let rgb = match d.colour[0] {
                Colour::Fixed(rgb) => rgb,
                Colour::Chosen(chosen, tone) => self.tones(chosen, ctx)[tone as usize],
            };
            let fade = d.layer.fade.map_or(1.0, |f| f.at(&Row::default(), t, own));
            for (a, k) in all.iter_mut().zip(d.layer.tinted(rgb, fade)) {
                *a *= k;
            }
        }
        all
    }

    /// The share of the player's own body a look's `tint` layers leave to be seen (`thin`).
    pub fn drawn(&self, look: u16, t: f32) -> f32 {
        let layers = self.looks.get(look as usize).map(|l| &l.layers);
        let own = Side::Own.bit();
        layers
            .into_iter()
            .flatten()
            .filter(|d| d.layer.shape == Shape::Tint && d.layer.sides & own != 0)
            .map(|d| 1.0 - d.layer.thin.at(&Row::default(), t, 0.0))
            .product()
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
                self.common(verb, known)?
            }
        };
        *self.recipes.get(recipe as usize)?.get(beat as usize)?
    }

    /// The recipe of a beat of a verb whose row names none: `verb/<verb>`; but a blow's is its
    /// kind's, `blow/<kind>` by the damage of the row's first blow (one of an element, and one
    /// of a row nobody knows, falls dully: `blow/blunt`, which `verb/melee_arc` is like).
    fn common(&self, verb: u8, known: Option<&Known>) -> Option<u16> {
        let kind = known.filter(|_| verb == MELEE).and_then(|k| k.blow);
        let blow = kind.map(|d| (d as usize).min(DamageType::Blunt as usize));
        blow.and_then(|k| self.blows[k])
            .or(*self.verbs.get(verb as usize)?)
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

    /// The place among what the swaths are swept by of this one, taken up if it is new.
    fn sweeper(&mut self, by: [u8; 2]) -> u8 {
        let at = self.swept.iter().position(|s| *s == by);
        at.unwrap_or_else(|| {
            self.swept.push(by);
            self.swept.len() - 1
        }) as u8
    }

    /// Where the inner side and the head of each swath are on this pose, in the order of its
    /// layers' `swept`. A hand that holds nothing has no blade: both are its palm.
    pub fn sweepers<'a>(&'a self, points: &'a [Vec3]) -> impl Iterator<Item = [Vec3; 2]> + 'a {
        let palm = points[1];
        let bare = points[TIP].distance_squared(palm) < BARE_REACH * BARE_REACH;
        let at = move |i: u8| match points.get(i as usize) {
            Some(p) if !bare => *p,
            _ => palm,
        };
        let own = std::iter::once([palm, points[TIP]]);
        own.chain(self.swept.iter().skip(1).map(move |by| by.map(at)))
    }

    /// How large a hit of the look is drawn so far from the eye: the blows' own shrink as they
    /// come near it, so that a blow struck in the first person does not fill the frame.
    pub fn near(&self, look: u16, far: f32) -> f32 {
        let of_a_blow = self.of_blows.get(look as usize).copied().unwrap_or(false);
        if of_a_blow {
            (far / HIT_NEAR).clamp(0.2, 1.0)
        } else {
            1.0
        }
    }

    /// Where a right palm is in the body's frame when no pose is drawn.
    pub fn palm(&self) -> Vec3 {
        self.points.get(1).map_or(Vec3::ZERO, |p| p.2)
    }

    /// Whether the look has a swath: the frame remembers where the weapon was.
    pub fn sweeps(&self, look: u16) -> bool {
        let look = self.looks.get(look as usize);
        look.is_some_and(|l| l.layers.iter().any(|d| d.layer.shape == Shape::Swath))
    }

    /// Whether the strike of `of` has a swath that shows some of the way before it began
    /// (`lead`): the frame remembers the weapon from the wind-up on.
    pub fn leads(&self, of: Of) -> bool {
        let look = self.find(of, Beat::Strike, Maker::Verb(MELEE));
        look.is_some_and(|l| self.led(l))
    }

    /// Whether the look has a swath with a `lead`.
    pub fn led(&self, look: u16) -> bool {
        self.layers(look).any(|d| d.layer.lead > 0.0)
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

    /// The swaths of a beat, through where the weapon has been (`swung`: for each of what they
    /// are swept by, oldest first): what `draw` leaves to this, for it alone needs more than the
    /// frame's pose. Its band is `slender` of its breadth.
    pub fn swaths(
        &self,
        look: u16,
        (row, t, own): (&Row, f32, f32),
        ctx: &Ctx,
        eye: Vec3,
        (swung, slender): (&[&[Swung]], f32),
        mesh: &mut FxMesh,
    ) {
        let layers = self.looks.get(look as usize).map(|l| &l.layers);
        for d in layers.into_iter().flatten() {
            let l = &d.layer;
            let whole = l.fade.map_or(1.0, |f| f.at(row, t, own));
            if l.shape != Shape::Swath || whole <= 0.0 {
                continue;
            }
            let rgb = |colour: Colour| match colour {
                Colour::Fixed(rgb) => rgb,
                Colour::Chosen(chosen, tone) => self.tones(chosen, ctx)[tone as usize],
            };
            let ink = |i: usize| -> Rgba {
                let c = rgb(d.colour[i]);
                [c[0], c[1], c[2], (whole * l.alpha[i]).clamp(0.0, 1.0)]
            };
            let how = Swath {
                life: l.life.at(row, 0.0, 0.0).clamp(1e-3, KEPT_SECS),
                half: l.half.at(row, t, own) * slender,
                from: 1.0 - (1.0 - l.from) * slender,
                narrows: l.narrows,
                pointed: l.pointed,
                slim: l.slim,
                keen: l.keen,
                swells: l.swells,
                cools: (l.cools > 0.0).then(|| (l.cools, d.cool.map(rgb))),
            };
            let swung = swung.get(d.swept as usize).copied().unwrap_or_default();
            mesh.swath(drawn(swung, t, l.lead), &how, eye, [ink(0), ink(1)]);
        }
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
        let side = ctx.side.bit();
        let Some(look) = self.looks.get(look as usize) else {
            return;
        };
        for d in &look.layers {
            let l = &d.layer;
            if l.sides & side == 0 || d.of_the_pose() != matches!(pass, Pass::Posed(_)) {
                continue;
            }
            if l.bare && !bare_handed(pass, place) {
                continue;
            }
            // (What a bolt leaves behind it is `left_behind`'s, and so is a bolt that is a line.)
            if l.behind || (l.shape == Shape::Link && l.at == Anchor::Bolt) {
                continue;
            }
            // (A release is made at a place or by a body: each draws the layers it has.)
            if (l.at.subject() == gm_model::fx::Subject::Body) != place.body {
                continue;
            }
            // (A particle's fade runs over its own life: `particles::draw` asks for it.)
            let fade = match l.shape {
                Shape::Particles => None,
                _ if place.gone > 0.0 => {
                    Some(l.fade.map_or(1.0, |f| f.at(row, t, own)) * (1.0 - place.gone))
                }
                _ => l.fade.map(|f| f.at(row, t, own)),
            };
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
            let (fwd, left) = match (&l.at, place.vel.try_normalize()) {
                // (A bolt's frame is its own way: a tail of flames lies behind it.)
                // (And a body's that lets one go, the way of its shot: `fx/shot.rs`.)
                (at, Some(way)) if *at == Anchor::Bolt || place.body => {
                    (way, Vec3::Z.cross(way).normalize_or(Vec3::Y))
                }
                _ => (Vec3::new(cos, sin, 0.0), Vec3::new(-sin, cos, 0.0)),
            };
            let framed = |v: Vec3| place.feet + fwd * v.x + left * v.y + Vec3::Z * v.z;
            let rest = |i: u8| self.points.get(i as usize).map_or(Vec3::ZERO, |p| p.2);
            let anchor = match (&l.at, d.pose, pass) {
                (_, Some(BETWEEN), Pass::Posed(Some(points))) if points.len() >= 2 => {
                    (points[0] + points[1]) * 0.5
                }
                (_, Some(BETWEEN), _) => framed((rest(0) + rest(1)) * 0.5),
                (_, Some(i), Pass::Posed(Some(points))) if (i as usize) < points.len() => {
                    points[i as usize]
                }
                (_, Some(i), _) => framed(rest(i)),
                (Anchor::Feet, ..) => place.feet,
                (Anchor::Chest, ..) => place.feet + Vec3::Z * place.chest,
                (Anchor::Over, ..) => place.feet + Vec3::Z * OVER_UP,
                (Anchor::Eye, ..) => place.feet + Vec3::Z * EYE_UP,
                (Anchor::Spawn, ..) => framed(Vec3::from(SPAWN_OFF) + Vec3::Z * EYE_UP),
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
            // (An area's reach is the zone's, from the feet: see `Place::afoot`.)
            let ahead = (anchor - place.feet).dot(fwd);
            let nearer = Row {
                reach: (row.reach - ahead).max(0.0),
                ..*row
            };
            let row = if place.afoot && ahead > 0.0 {
                &nearer
            } else {
                row
            };
            let value = |term: &Term| term.at(row, t, own);
            let half = row.arc_deg * 0.5;
            let facing = place.yaw + l.turn.to_degrees();
            let angles = || match (l.arc, &l.sweep) {
                (Arc::Round, _) => (0.0, 360.0),
                (Arc::Row, None) => (facing - half, facing + half),
                (Arc::Row, Some(sweep)) if l.leftward => {
                    (facing + half - row.arc_deg * value(sweep), facing + half)
                }
                (Arc::Row, Some(sweep)) => {
                    (facing - half, facing - half + row.arc_deg * value(sweep))
                }
            };
            // Where a copy stands, and which way is out from the anchor there: the copies
            // go round the anchor in the plane facing the eye, or on the floor.
            let tau = std::f32::consts::TAU;
            let alone = l.n <= 1 && l.out.is_constant() && value(&l.out) == 0.0;
            let copy = |k: u8| -> (Vec3, Vec3) {
                if alone {
                    return (centre, Vec3::Z);
                }
                let a = k as f32 * tau / l.n as f32 + l.turn + l.spin * tau * t;
                let dir = if l.floor {
                    fwd * a.cos() + left * a.sin()
                } else {
                    let to = (eye - centre).normalize_or(Vec3::X);
                    let right = to.cross(Vec3::Z).normalize_or(Vec3::Y);
                    right * a.cos() + right.cross(to) * a.sin()
                };
                (centre + dir * value(&l.out), dir)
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
                Shape::Glint => {
                    for k in 0..l.n {
                        mesh.glint(copy(k).0, value(&l.r), eye, ink(0, whole));
                    }
                }
                Shape::Trail => {
                    let speed = place.vel.length();
                    let length = value(&l.length).min(place.flown);
                    if speed > 1.0 && length > 1.0 {
                        let tail = centre - place.vel / speed * length;
                        let (tail_ink, head_ink) = (ink(0, whole), ink(1, whole));
                        match speed >= super::BULLET {
                            true => {
                                let inks = (tail_ink, head_ink);
                                mesh.bullet_line((tail, centre), value(&l.half), eye, inks);
                            }
                            false => {
                                let inks = (tail_ink, head_ink);
                                mesh.trail_line((tail, centre), value(&l.half), eye, inks);
                            }
                        }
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
                        let (base, out) = copy(k);
                        let mut height = value(&l.height);
                        if l.height.flicker {
                            height *= Term::flickers(t, k);
                        }
                        let up = if alone {
                            Vec3::Z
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
                Shape::Particles => {
                    let (fwd, left) = match l.blade {
                        true => {
                            let way = cut_of(place, fwd);
                            (way, Vec3::Z.cross(way).normalize_or(left))
                        }
                        false => (fwd, left),
                    };
                    let from = super::particles::From {
                        at: centre,
                        fwd,
                        left,
                        eye,
                        gone: place.gone.clamp(0.0, 1.0),
                        path: None,
                        flies: place.vel,
                    };
                    super::particles::draw(mesh, l, row, t, &from, [rgb(0), rgb(1)]);
                }
                Shape::Link => {
                    let Some(from) = place.whence else { continue };
                    let bent = (t / gm_model::fx::BOLT_LAG) as u32 + 1;
                    for k in 0..l.n {
                        let lots = |i: u8| gm_model::fx::lot(l.seed, k, bent, 32 + i);
                        let aside = Vec3::new(lots(30) - 0.5, lots(31) - 0.5, lots(32) - 0.5);
                        let ends = (from, centre + aside * LINK_WIDE);
                        mesh.bolt(
                            ends,
                            value(&l.half),
                            eye,
                            [ink(0, whole), ink(1, whole)],
                            lots,
                        );
                    }
                }
                // (The body's, not the mesh's: `Book::tint`.)
                Shape::Tint => {}
                Shape::Emblem => {
                    let centre = centre + fwd * value(&l.ahead);
                    let toward = (eye - centre).normalize_or(Vec3::X) * value(&l.out);
                    let at = centre + toward + Vec3::Z * value(&l.height);
                    let inks = [ink(0, whole), ink(1, whole)];
                    let how = (l.flashes(t), value(&l.apart));
                    mesh.emblem(l.picture, at, value(&l.r), eye, inks, how);
                }
                // (`swaths`: through the frames before this one.)
                Shape::Swath => {}
                Shape::Crescent => {
                    let moon = super::blade::Moon {
                        at: centre,
                        way: way_of(place, fwd),
                        span: value(&l.r),
                        thick: value(&l.half),
                        behind: value(&l.length),
                        roll: l.turn,
                        lean: l.lean.to_radians(),
                        swept: l.sweep.as_ref().map_or(1.0, &value),
                    };
                    mesh.crescent(&moon, eye, [ink(0, whole), ink(1, whole)]);
                }
                Shape::Knife => {
                    let (long, half) = (value(&l.length), value(&l.half));
                    let turn = (l.spin != 0.0).then_some(l.spin * tau * t);
                    let inks = [ink(0, whole), ink(1, whole)];
                    mesh.knife(centre, way_of(place, fwd), (long, half), turn, eye, inks);
                }
                Shape::Cut => {
                    let cut = super::cut::Cut {
                        at: centre + (eye - centre).normalize_or(Vec3::X) * value(&l.out),
                        way: cut_of(place, fwd),
                        long: value(&l.length),
                        half: value(&l.half),
                        turn: l.turn,
                        swept: l.sweep.as_ref().map_or(1.0, &value),
                    };
                    mesh.cut(&cut, eye, [ink(0, whole), ink(1, whole)]);
                }
                Shape::Arrow => {
                    let steel = match d.dark {
                        Colour::Fixed(rgb) => rgb,
                        Colour::Chosen(chosen, tone) => self.tones(chosen, ctx)[tone as usize],
                    };
                    let wood = ink(0, whole);
                    let inks = [wood, ink(1, whole), [steel[0], steel[1], steel[2], wood[3]]];
                    let measure = super::arrow::Measure {
                        long: value(&l.length),
                        half: value(&l.half),
                        vane: value(&l.width),
                    };
                    let stuck = l.at != Anchor::Bolt;
                    let way = way_of(place, fwd);
                    let way = if stuck {
                        super::arrow::quivers(way, l.sway, t)
                    } else {
                        way
                    };
                    mesh.shot_arrow((centre, way), measure, stuck, eye, inks);
                }
                Shape::Ghost => {
                    if let Pass::Posed(Some(points)) = pass
                        && let Some(joints) = points.get(self.points.len()..)
                    {
                        mesh.ghost(joints, eye, [ink(0, whole), ink(1, whole)]);
                    }
                }
            }
        }
    }
}

impl Book {
    /// What an ability does with its body: its moves, its guards.
    pub fn does(&self, of: Of) -> Does {
        self.known(of).map_or_else(Does::default, |k| k.does)
    }

    /// The ability of the pack that `fits` best by `off` (the least).
    fn nearest(&self, off: impl Fn(&Does) -> Option<f32>) -> Of {
        let all = self.pack.iter().enumerate();
        let rated = all.filter_map(|(i, k)| Some((off(&k.does)?, i)));
        let best = rated.min_by(|a, b| a.0.total_cmp(&b.0));
        best.map_or(Of::Unknown, |(_, i)| Of::Pack(i as u16 + 1))
    }

    /// The dash or the charge of the pack that carries a body at `speed`.
    pub fn goes_at(&self, speed: f32) -> Of {
        self.nearest(|d| (d.speed > 0.0).then_some((d.speed - speed).abs()))
    }

    /// The block of the pack that takes `share` of a blow.
    pub fn block_of(&self, share: f32) -> Of {
        self.nearest(|d| (d.takes > 0.0).then_some((d.takes - share).abs()))
    }

    /// The parry of the pack.
    pub fn parry(&self) -> Of {
        self.nearest(|d| d.parries.then_some(0.0))
    }

    /// The own kit's block.
    pub fn own_guard(&self) -> Option<Of> {
        let kit = 0..self.kit.len() as u8;
        kit.map(Of::Kit).find(|&of| self.does(of).takes > 0.0)
    }

    /// Whether what a blow of `of` leaves on whom it hits is drawn the way the blow went.
    pub fn shows_the_way(&self, of: Of) -> bool {
        let look = self.find(of, Beat::Hit, Maker::First(MELEE));
        let layers = look.map(|l| &self.looks[l as usize].layers);
        layers.is_some_and(|l| l.iter().any(|d| d.layer.toward.is_some()))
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

/// The repository's content, for tests: the rows the committed bundle was built of.
#[cfg(test)]
pub fn shipped_pack() -> ContentPack {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    let rate = gm_core::tick::TickRate::COMBAT;
    gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content")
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
    pub(crate) fn ink_of(damage: usize, tone: usize) -> [f32; 3] {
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
        // (A test names the points it needs.)
        m.points.clear();
        // (In place of those the finished rows' recipes name already.)
        m.inks
            .retain(|i| !gm_model::fx::DAMAGES.contains(&i.key.as_str()));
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
        for (key, recipe) in [
            ("sword", Some("test/blade")),
            ("firebolt", Some("test/bolt")),
            ("hammer", None),
        ] {
            m.abilities
                .iter_mut()
                .find(|a| a.key == key)
                .expect("a row of the content")
                .fx = recipe.map(Into::into);
        }
        m
    }

    const SWORD: Swing = Swing {
        reach: 72.0,
        arc_deg: 90.0,
        windup: 0.15,
        active: 0.06,
    };
    pub(crate) const EYE: Vec3 = Vec3::new(0.0, -300.0, 60.0);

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

    /// LOOK.md 13.14, the blows (2027-01-01): a blow whose row names no recipe is drawn by its
    /// first blow's kind, `blow/<kind>`, dully where that is an element or not known; the sword's
    /// own are its own; and every one of them shrinks as it comes near the eye, no other hit.
    /// (Since the second half was joined every row of the table names a recipe, so the rows
    /// without one are made up here: a copy of a real blow of each kind under a key no recipe
    /// is named for, as a row a later table adds would be.)
    #[test]
    fn a_blow_without_a_recipe_is_drawn_by_its_kind() {
        let mut pack = shipped_pack();
        for (made, of) in [
            ("made_up_slash", "sword"),
            ("made_up_pierce", "thrust"),
            ("made_up_thud", "staff"),
        ] {
            let mut row = pack.abilities[pack.find(of).expect(of) as usize].clone();
            row.key = made.into();
            pack.abilities.push(row);
        }
        let (m, book) = (shipped_manifest(), Book::shipped(Some(&pack)));
        assert!(m.ability("made_up_slash").is_none());
        let of = |key: &str| Of::Pack(pack.find(key).expect(key) + 1);
        let look = |of: Of, beat: Beat| book.find(of, beat, Maker::First(MELEE));
        let named = |key: &str, beat: Beat| {
            let i = m.fx.iter().position(|r| r.key == key).expect(key);
            look(Of::Recipe(i as u16), beat)
        };
        for (key, recipe) in [
            ("made_up_slash", "blow/slash"),
            ("made_up_pierce", "blow/pierce"),
            ("made_up_thud", "blow/blunt"),
            ("staff", "staff"),
            ("knife_hands", "dagger"),
            ("sword", "blow/slash"),
            ("thrust", "blow/pierce"),
            ("sword_3", "sword_3"),
        ] {
            for beat in [Beat::Strike, Beat::Hit] {
                let drawn = look(of(key), beat).expect(key);
                assert_eq!(Some(drawn), named(recipe, beat), "{key} {beat:?}");
                assert!(beat == Beat::Strike || book.near(drawn, 30.0) < 0.5);
                assert_eq!(book.near(drawn, 400.0), 1.0);
            }
            assert_eq!(look(of(key), Beat::Windup), None, "{key}");
        }
        for beat in [Beat::Strike, Beat::Hit] {
            assert_eq!(look(Of::Unknown, beat), named("blow/blunt", beat));
        }
        // Of a word nobody's blow is known for, a pulse of a harm: the plain spark.
        let plain = book.find(Of::Unknown, Beat::Hit, Maker::First(STATUS));
        assert_eq!(plain, named("base", Beat::Hit));
        assert_eq!(book.near(plain.expect("a spark"), 30.0), 1.0);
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
            "0.5 s at 64 frames a second, after the strike's own, which is a frame old"
        );
        // The Hammer names none: its kind's shows no wind-up (`blow/blunt`, LOOK.md 13.14).
        let windup = frame(
            &mut fx,
            &body(3, anim::WINDUP, Some(SWORD)),
            id("hammer"),
            0.0,
        );
        assert!(windup.is_empty());
        // The word of the Sword's hit: the recipe's small glint; of the Hammer's, its
        // kind's thud, about where it landed.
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
        let thud = hit(&mut plain, 3);
        assert!(thud.len() > 100 && reach_of(&thud, chest) < 20.0);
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
        let mut grown = Vec::new();
        for _ in 0..16 {
            last = frame(
                &mut caster,
                &body(4, anim::CAST, None),
                id("firebolt"),
                cast,
            );
            grown.push(if last.is_empty() {
                0.0
            } else {
                reach_of(&last, chest)
            });
        }
        // (To its release and no longer: a body its row holds in the cast after it, by
        // `recovery_ms`, gathers nothing more.)
        let at_most = grown.iter().copied().fold(0.0, f32::max);
        assert!(
            (5.5..=6.0).contains(&at_most),
            "grown by its release: {grown:?}"
        );
        assert!(
            grown.windows(2).all(|w| w[1] > w[0] || w[1] == 0.0) && grown[15] == 0.0,
            "and gone after it: {grown:?}"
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
    pub(crate) fn book_of(
        name: &str,
        lasts: Option<&str>,
        layers: &[&[(&str, &str)]],
    ) -> (Book, u16) {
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

    pub(crate) const ROW: Row = Row {
        reach: 72.0,
        arc_deg: 90.0,
        radius: 96.0,
        speed: 0.0,
        windup: 0.2,
        active: 0.06,
        cast: 0.4,
        delay: 0.5,
    };

    pub(crate) fn place() -> Place {
        Place {
            body: true,
            feet: Vec3::new(100.0, 50.0, 0.0),
            chest: 32.0,
            yaw: 90.0,
            at: Vec3::new(10.0, 20.0, 30.0),
            ..Place::default()
        }
    }

    pub(crate) fn drawn(book: &Book, look: u16, t: f32, own: f32, pass: Pass) -> Vec<FxVertex> {
        let ctx = Ctx {
            side: Side::Foe,
            harmful: true,
            damage: Some(DamageType::Fire),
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

    pub(crate) fn at(v: &FxVertex) -> Vec3 {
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
        assert_eq!(
            book.points().len(),
            4,
            "the palms, the tip, the table's point"
        );
        assert_eq!(book.points()[3], (false, Vec3::new(22.9, -7.9, 0.0)));
        let middles = |v: &[FxVertex]| -> Vec<Vec3> { v.chunks(12).map(|g| at(&g[0])).collect() };
        // When the frame hands the body over: what stands on the body alone.
        let unposed = drawn(&book, look, 0.0, 0.4, Pass::Unposed);
        assert_eq!(middles(&unposed), [place().feet]);
        // Posed: at the points the pose gives, in the book's order.
        let points = [
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(4.0, 5.0, 6.0),
            Vec3::ZERO,
            Vec3::new(7.0, 8.0, 9.0),
        ];
        let posed = drawn(&book, look, 0.0, 0.4, Pass::Posed(Some(&points)));
        assert_eq!(middles(&posed), [points[3], points[0]]);
        // No pose: at rest in the body's frame (it faces +Y: forward +Y, left -X).
        let rest = drawn(&book, look, 0.0, 0.4, Pass::Posed(None));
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
        fx.posed(4, Some(&points), EYE, &mut mesh);
        assert_eq!(middles(&mesh.verts), [points[3]]);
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
        fx.posed(4, Some(&points), EYE, &mut made);
        assert_eq!(middles(&made.verts), [points[3]]);
        fx.begin(DT);
        let elsewhere = [Vec3::ZERO; 4];
        let mut later = FxMesh::default();
        assert_eq!(fx.posing(), [4]);
        fx.posed(4, Some(&elsewhere), EYE, &mut later);
        assert_eq!(middles(&later.verts), [points[3]], "where it was made");
    }
}
