//! The scenes' player (docs/SCENES.md 6): what a client of the cast draws of a scene the
//! zone plays. A scene is a row of the pack's table and what the zone said when it began
//! ([`Start`]); the picture at a moment is a function of the two and the time, so that a
//! slow device skips frames and not beats, one who arrives in the middle plays from where
//! the clock is, and the bench steps it at a pace of its own.
//!
//! Nothing here decides anything: what a scene gives is the zone's, given whether or not
//! anybody watches. The eye's choice of a stand is `eye.rs`, the four effects `light.rs`,
//! the bars, the dark, the words and the way out `draw.rs`; what of the game stands still
//! while one watches is `app/moments/scene.rs`; the film of a row offline is `bench.rs`.

#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod bench;
pub(crate) mod draw;
pub(crate) mod light;

use glam::{Affine3A, Quat, Vec3};
use gm_core::scene::{
    BeatKind, Ease, Eye, Fx, FxKind, KEPT_NEAR, NO_MARK, Others, Place, SceneDef, Seat, Spot,
    Start, Thing, WordStyle,
};
use gm_core::trace::{CollisionWorld, Hull};

use crate::fx::FxMesh;

/// A cue whose moment is older than this when its frame comes is not played any more.
const CUE_STALE: f32 = 0.5;

/// A named point of the anchor fixture's model, in the anchor's frame; `None` for one
/// nobody knows (the anchor itself, by the core's rule).
pub(crate) type Points<'a> = &'a dyn Fn(&str) -> Option<[f32; 3]>;

/// Where the frame is seen from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct View {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
}

/// A sentence on the screen.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Said {
    pub style: WordStyle,
    pub text: String,
    /// Seconds since it came, and how long it stands.
    pub since: f32,
    pub secs: f32,
    /// It stands until the scene is over: the closing dark takes it.
    pub to_the_end: bool,
    /// Where a name stands, as a share of the screen's height (the beat's `high`); a line
    /// stands a name's height under it.
    pub high: f32,
}

/// A model in the air.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ThingNow {
    /// A key of the fixtures' models.
    pub model: String,
    /// Where it is: its place, its turns and its size, in the world.
    pub at: Affine3A,
    /// How large it is beside its model's own size: a point of light is this large where
    /// the model is not there to draw.
    pub size: f32,
}

/// The light a thing in the air is seen in: the room's, and its own where that is darker (a
/// key that rises out of a chest in a dungeon was a black shape before its glow).
pub(crate) fn own_light(room: [f32; 3]) -> [f32; 3] {
    room.map(|c| c.max(1.2))
}

/// What a watcher is shown at a moment, beside the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Picture {
    /// `None`: this shot is seen from the watcher's own eyes.
    pub view: Option<View>,
    /// The whole frame's darkness and how far in the bars are, 0 to 1.
    pub dark: f32,
    pub bars: f32,
    pub words: Vec<Said>,
    pub things: Vec<ThingNow>,
}

/// A scene that is being played to this client.
#[derive(Clone, Debug)]
pub(crate) struct Playing {
    pub row: SceneDef,
    pub start: Start,
    /// The points of the anchor's model that the row names, in the anchor's frame.
    points: Vec<(String, [f32; 3])>,
    /// The eye chosen for a shot, by the beat's place in the row (`None`: the own eyes).
    eyes: Vec<(usize, Option<Eye>)>,
    /// The fires of a `fires` effect, by its beat's place in the row.
    fires: Vec<(usize, Vec<Vec3>)>,
    /// The sentences of the row's `words` beats, filled, by the beat's place.
    said: Vec<(usize, String)>,
    /// The scene's time when its cues were last asked for.
    heard: Option<f32>,
}

/// The sentence of a `words` beat, with what the starter handed the scene in `{0}`, `{1}`,
/// `{2}`: the beat's own words where they begin with a place to fill (`{0}`: the name is
/// the sentence), else the words table's by their key, for a key of one of the table's
/// families (`gm_words::find`: `stage.yard.name` is the family `stage`, the key `yard`,
/// the field `name`). A key the table does not have, and a place nobody filled, say
/// nothing.
pub(crate) fn sentence(key: &str, words: &[String]) -> String {
    let template = if key.starts_with('{') {
        key
    } else {
        let mut parts = key.splitn(2, '.');
        let family = parts.next().unwrap_or_default();
        let (inner, field) = parts
            .next()
            .and_then(|rest| rest.rsplit_once('.'))
            .unwrap_or_default();
        gm_words::find(family, inner, field).unwrap_or_default()
    };
    let names = ["0", "1", "2"];
    let args: Vec<(&str, gm_words::Arg<'_>)> = names
        .iter()
        .zip(words)
        .map(|(n, w)| (*n, gm_words::Arg::Text(w)))
        .collect();
    let filled = gm_words::fill(template, &args);
    if filled.contains('{') {
        String::new()
    } else {
        filled
    }
}

impl Playing {
    /// A scene as the zone began it. `points` gives the anchor's model's named points,
    /// `flames` the map's fires.
    pub(crate) fn new(
        row: &SceneDef,
        start: Start,
        points: Points<'_>,
        flames: &[Vec3],
    ) -> Playing {
        let mut named = Vec::new();
        let mut name = |spot: &Spot| {
            if let Spot::Of(n) = spot
                && let Some(p) = points(n)
                && !named.iter().any(|(k, _)| k == n)
            {
                named.push((n.clone(), p));
            }
        };
        for beat in &row.beats {
            for place in places_of(&beat.kind) {
                name(&place.a);
                name(&place.b);
            }
        }
        let mut playing = Playing {
            row: row.clone(),
            start,
            points: named,
            eyes: Vec::new(),
            fires: Vec::new(),
            said: Vec::new(),
            heard: None,
        };
        // (A candle to each side of it: across the anchor's front.)
        let (_, across) = gm_core::movement::yaw_vectors(playing.start.frame.yaw);
        for (n, beat) in row.beats.iter().enumerate() {
            match &beat.kind {
                BeatKind::Fx(fx) if fx.kind == FxKind::Fires => {
                    let at = playing.place(&fx.at);
                    let fires = light::fires(at, across, flames.iter().copied());
                    playing.fires.push((n, fires));
                }
                BeatKind::Words { key, .. } => {
                    let text = sentence(key, &playing.start.words);
                    playing.said.push((n, text));
                }
                _ => {}
            }
        }
        playing
    }

    fn point(&self, name: &str) -> Option<[f32; 3]> {
        self.points.iter().find(|(k, _)| k == name).map(|(_, p)| *p)
    }

    /// Where a place of a beat is in the world.
    pub(crate) fn place(&self, place: &Place) -> Vec3 {
        self.row.place(&self.start, place, &|name| self.point(name))
    }

    /// The scene's time at server tick `shown` (the tick the world is drawn at, a
    /// fraction) of a zone that runs `hz` ticks a second: 0 at the staging, negative in
    /// the lead.
    pub(crate) fn time(&self, shown: f64, hz: u32) -> f32 {
        ((shown - self.start.t0 as f64) / hz.max(1) as f64) as f32
    }

    /// The picture's time is up.
    pub(crate) fn over(&self, t: f32) -> bool {
        t >= self.row.lasts
    }

    /// What the scene gives has been given: its `gift` beat's moment has come (a row
    /// without one: its time is up).
    pub(crate) fn given(&self, t: f32) -> bool {
        let gift = |b: &gm_core::scene::Beat| matches!(b.kind, BeatKind::Gift);
        let at = self.row.beats.iter().find(|b| gift(b)).map(|b| b.at);
        t >= at.unwrap_or(self.row.lasts).min(self.row.lasts)
    }

    /// The seat of a body of the cast.
    pub(crate) fn seat(&self, id: u32) -> Option<&Seat> {
        self.start.cast.iter().find(|s| s.id == id)
    }

    /// The stance of a body of the cast at a moment (the zone's own function), where it
    /// stands and how it faces. `None`: it is not in the cast.
    pub(crate) fn posed(&self, id: u32, t: f32) -> Option<(u8, Vec3, f32)> {
        let seat = self.seat(id)?;
        let (at, yaw) = self
            .row
            .place_at(&self.start, seat, t, &|name| self.point(name));
        Some((self.row.stance(seat.part, t), at, yaw))
    }

    /// Whether a body that is not the watcher's own is drawn while he watches: the cast
    /// is, but for one who was left without a mark and stands near the anchor; of the
    /// others, with `others = "hidden"`, only living creatures.
    pub(crate) fn shows(&self, id: u32, alive: bool, creature: bool) -> bool {
        match self.seat(id) {
            Some(seat) if seat.mark == NO_MARK => {
                let far = (Vec3::from(seat.at) - self.start.frame.origin()).truncate();
                far.length() > KEPT_NEAR
            }
            Some(_) => true,
            None => self.row.others == Others::Shown || (alive && creature),
        }
    }

    /// The eye of every shot that has begun by `t` is chosen, once: against the map and
    /// the living bodies that are drawn (`bodies`: the cast's are the zone's places, the
    /// others' as the caller sees them now).
    pub(crate) fn choose(&mut self, t: f32, world: &dyn CollisionWorld, bodies: &[Vec3]) {
        for (n, beat) in self.row.beats.iter().enumerate() {
            let BeatKind::Shot(shot) = &beat.kind else {
                continue;
            };
            if beat.at > t.max(0.0) || self.eyes.iter().any(|(k, _)| *k == n) {
                continue;
            }
            // (Where the cast IS at the shot's first moment: the zone's own function.)
            let points = |name: &str| self.point(name);
            let cast = self.start.cast.iter();
            let cast = cast.map(|seat| self.row.place_at(&self.start, seat, beat.at, &points).0);
            let all: Vec<Vec3> = cast.chain(bodies.iter().copied()).collect();
            let eye = self.row.eye(&self.start, shot, world, &all, &points);
            self.eyes.push((n, eye));
        }
    }

    /// Which stand a shot's eye took, by the beat's place in the row: for the bench's line
    /// and the gate. `None`: not chosen yet; `Some(None)`: the own eyes.
    pub(crate) fn stand_of(&self, beat: usize) -> Option<Option<usize>> {
        let (_, eye) = self.eyes.iter().find(|(k, _)| *k == beat)?;
        Some(eye.map(|e| e.stand))
    }

    /// The picture `t` seconds in.
    pub(crate) fn picture(&self, t: f32) -> Picture {
        // (In the lead the dark comes down over the watcher's own view: the eye's place
        // changes behind it, at the staging.)
        let shot = self.row.shot_at(t).filter(|_| t >= 0.0);
        let view = shot.and_then(|(n, at, shot)| {
            let (_, eye) = self.eyes.iter().find(|(k, _)| *k == n)?;
            let (eye, yaw, pitch, zoom) = (*eye)?.at(shot, t - at);
            Some(View {
                eye,
                yaw,
                pitch,
                zoom,
            })
        });
        Picture {
            view,
            dark: self.row.dark(t),
            bars: self.row.bars_in(t),
            words: self.words(t),
            things: self.things(t),
        }
    }

    fn words(&self, t: f32) -> Vec<Said> {
        let mut out = Vec::new();
        for (n, beat) in self.row.beats.iter().enumerate() {
            let BeatKind::Words {
                style, secs, high, ..
            } = &beat.kind
            else {
                continue;
            };
            let since = t - beat.at;
            if !(0.0..*secs).contains(&since) {
                continue;
            }
            let text = self.said.iter().find(|(k, _)| *k == n);
            out.push(Said {
                style: *style,
                text: text.map(|(_, s)| s.clone()).unwrap_or_default(),
                since,
                secs: *secs,
                to_the_end: beat.at + secs >= self.row.lasts - self.row.closes,
                high: *high,
            });
        }
        out
    }

    /// The model a `thing` beat shows: its own, or the one the starter named.
    fn model<'a>(&'a self, thing: &'a Thing) -> &'a str {
        if thing.model.is_empty() {
            &self.start.thing
        } else {
            &thing.model
        }
    }

    /// The models the scene will want in the air, for whoever can fetch them early.
    pub(crate) fn models(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for beat in &self.row.beats {
            if let BeatKind::Thing(thing) = &beat.kind {
                let model = self.model(thing);
                if !model.is_empty() && !out.contains(&model) {
                    out.push(model);
                }
            }
        }
        out
    }

    /// The things in the air `t` seconds in. A thing goes on from where its last beat
    /// left it: its turns add up from beat to beat.
    fn things(&self, t: f32) -> Vec<ThingNow> {
        let mut out: Vec<ThingNow> = Vec::new();
        let mut models: Vec<&str> = self.models();
        for model in models.drain(..) {
            let mut now = None;
            let (mut yaw, mut roll) = (self.start.frame.yaw, 0.0);
            let beats = self.row.beats.iter().filter(|b| b.at <= t);
            for beat in beats {
                let BeatKind::Thing(thing) = &beat.kind else {
                    continue;
                };
                if self.model(thing) != model {
                    continue;
                }
                let secs = thing.secs.max(0.01);
                let x = ((t - beat.at) / secs).clamp(0.0, 1.0);
                let up = thing.up[0] + (thing.up[1] - thing.up[0]) * x;
                yaw += thing.spin * secs * x;
                roll += thing.roll * x;
                // (Gone when its beat is over, unless it stays; a later beat brings it back.)
                now = (t - beat.at < secs || thing.stays).then(|| {
                    let (from, to) = (self.place(&thing.from), self.place(&thing.to));
                    let way = Ease::Smooth.at(x);
                    let over = thing.arc * (way * std::f32::consts::PI).sin();
                    let at = from.lerp(to, way) + Vec3::Z * over;
                    let size = thing.size[0] + (thing.size[1] - thing.size[0]) * x;
                    (at, yaw, up, roll, size)
                });
            }
            if let Some((at, yaw, up, roll, size)) = now {
                // Its +X turned about the world's up, raised from level, rolled about itself.
                let turn = Quat::from_rotation_z(yaw.to_radians())
                    * Quat::from_rotation_y(-up.to_radians())
                    * Quat::from_rotation_x(roll.to_radians());
                out.push(ThingNow {
                    model: model.to_string(),
                    at: Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at),
                    size,
                });
            }
        }
        out
    }

    /// The cues whose moment has come since they were last asked for, each once, with
    /// where it sounds: one whose time fell between two frames is played with the later,
    /// one that is stale by then is dropped, and a scene joined in the middle plays none
    /// of what is behind it.
    pub(crate) fn cues(&mut self, t: f32) -> Vec<(String, Vec3)> {
        let from = self.heard.replace(t);
        let Some(from) = from else {
            // The first frame: what is at this very moment, and nothing older.
            return self.cues_in(t - 1e-3, t);
        };
        self.cues_in(from, t)
    }

    fn cues_in(&self, from: f32, to: f32) -> Vec<(String, Vec3)> {
        let mut out = Vec::new();
        for beat in &self.row.beats {
            if let BeatKind::Cue { cue, from: place } = &beat.kind
                && beat.at > from
                && beat.at <= to
                && to - beat.at <= CUE_STALE
            {
                out.push((cue.clone(), self.place(place)));
            }
        }
        out
    }

    /// The scene's effects `t` seconds in, among the fires of the map.
    pub(crate) fn light(&self, mesh: &mut FxMesh, t: f32, eye: Vec3) {
        for (n, beat) in self.row.beats.iter().enumerate() {
            let BeatKind::Fx(fx) = &beat.kind else {
                continue;
            };
            let since = t - beat.at;
            if since < 0.0 || since > fx.secs {
                continue;
            }
            let fires = self.fires.iter().find(|(k, _)| *k == n);
            let lit = light::Lit {
                at: self.place(&fx.at),
                to: self.place(&fx.to),
                feet: self.feet_under(fx),
                fires: fires.map_or(&[], |(_, f)| f),
                ink: light::colour(fx.ink, self.start.ink, self.start.given),
                t,
                eye,
            };
            light::draw(mesh, fx, since, &lit);
        }
    }

    /// The floor under the body in whose hands a flash is.
    fn feet_under(&self, fx: &Fx) -> Option<Vec3> {
        let Spot::Hands(role) = &fx.at.a else {
            return None;
        };
        if fx.kind != FxKind::Flash || fx.at.share != 0.0 {
            return None;
        }
        let body = self.place(&Place::at(Spot::Body(*role)));
        Some(body + Vec3::Z * Hull::Player.mins().z)
    }
}

/// The places a beat names.
fn places_of(kind: &BeatKind) -> Vec<&Place> {
    match kind {
        BeatKind::Face { to, .. } => vec![to],
        BeatKind::Shot(shot) => vec![&shot.look],
        BeatKind::Thing(thing) => vec![&thing.from, &thing.to],
        BeatKind::Fx(fx) => vec![&fx.at, &fx.to],
        BeatKind::Cue { from, .. } => vec![from],
        BeatKind::Pose { .. }
        | BeatKind::State { .. }
        | BeatKind::Gift
        | BeatKind::Words { .. }
        | BeatKind::Dark { .. } => Vec::new(),
    }
}

#[cfg(test)]
mod tests;
