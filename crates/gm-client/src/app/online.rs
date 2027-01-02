use super::facing::Facing;
use super::first_person::{falls_short, from_hand, looked_closer, sight_bolt};
use super::*;
use crate::net::Ended;
use crate::notice::Tone;
#[cfg(not(target_arch = "wasm32"))]
use gm_words::{P, count};
use gm_words::{W, find, say, w};

/// Networked play: the zone connection plus the shared prediction state.
pub(crate) struct Online {
    pub(super) net: NetClient,
    /// `Welcome` arrived; the client state is built when `Content` follows.
    pub(super) welcome: Option<(u32, u16)>,
    pub(super) client: Option<ClientState>,
    pub(super) pack: Option<ContentPack>,
    pub(super) team: u8,
    /// What the own body wears, as its kit reads it (GEAR.md 2 and 4): the sheet is built
    /// from the build and this, as the zone's was.
    pub(super) worn: gm_core::build::Worn,
    pub(super) build_name: String,
    pub(super) accumulator: f32,
    /// Time the own clock still has to wait (PROTOCOL.md 7.1, `ClientState::take_slip`):
    /// a clock that runs faster than the zone's has frames to spare there. Paid a quarter
    /// of each frame's time, so that the body drawn never steps back.
    pub(super) slip: f32,
    /// The own script the prediction ran at its last tick (its slot, its first tick, its
    /// end): what tells the sound a cast began or was stopped (`App::predict`).
    pub(super) own_script: Option<(u8, u32, u32)>,
    /// The action key the prediction's last tick was given (`Input::ability`): a press of
    /// one is new when it differs.
    pub(super) own_ability_key: u8,
    pub(super) prev_origin: Vec3,
    pub(super) curr_origin: Vec3,
    pub(super) last_snapshot: Instant,
    /// The newest snapshot's tick and the poll of the frame that took it (a stale snapshot,
    /// which `last_snapshot` counts too, moves neither), and the frames' last two polls of
    /// the connection: what a word of the zone's is stamped by (`stamp_of`).
    pub(super) newest_came: (u32, Instant),
    pub(super) polls: (Instant, Instant),
    /// The zone's tick the others are shown at (PROTOCOL.md 7.3).
    pub(super) shown: gm_net::client::Shown,
    pub(super) rate: TickRate,
    /// Everyone in the zone: name, team, avatar model.
    pub(super) names: HashMap<u32, (String, u8, Option<ModelId>)>,
    /// The body each one is (BODIES.md 3.1), an index into the pack's bodies, for those
    /// the zone said one for: it wears its body's official look (CONTENT.md 3.2).
    pub(super) bodies: HashMap<u32, u16>,
    /// What each body holds (LOOK.md 6.2), by the pack's prop list.
    pub(super) looks: HashMap<u32, Look>,
    /// The prop keys the zone's content names: what a `Look` indexes.
    pub(super) props: Vec<String>,
    /// Who drives each body (COMPANIONS.md 2.1), as the zone announced it.
    pub(super) kinds: HashMap<u32, BodyKind>,
    /// The own squad, in slot order, as the zone last told it.
    pub(super) squad: Vec<SquadEntry>,
    /// The market: open stalls and their keepers (ECONOMY.md 7).
    pub(super) stalls: Vec<StallEntry>,
    /// The own stall has just come up, and the zone's answer to who asked for it has not.
    pub(super) stall_opened: bool,
    /// The zone granted the game master's page (GM.md 1), and its tuning as last told.
    pub(super) gm: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) tuning: gm_core::tuning::Tuning,
    pub(super) gm_note: String,
    /// The party as the hub has it, and who asked what (PARTY.md 4).
    pub(super) social: Social,
    pub(super) kills: u32,
    pub(super) deaths: u32,
    /// What the zone said of blows, heals and parries, until the picture reaches it
    /// (FEEL.md 3.5).
    pub(super) told: crate::fx::Told,
    /// Healings due this frame, waiting for the body's head in it: the body, the amount,
    /// and whether the own hand gave it (LOOK.md 13.8, 13.13).
    pub(super) heals: Vec<(u32, u16, bool)>,
    pub(super) most_health: HashMap<u32, u16>,
    /// The hash of the map this connection plays on: the one loaded when it began, and
    /// from the zone's `Welcome` on the zone's (once that map is here).
    pub(super) map_hash: u64,
    /// The travel of a change of build to the zone (START.md 3.1): what my character's
    /// window shows before the zone has answered, and why its controls are off.
    pub(super) build_link: crate::character::BuildLink,
    /// The last press of an item key that used nothing (MODES.md 11.3): a toast says why.
    pub(super) kit_note: Option<NotUsed>,
    /// What a rack of the practice ground lends the own body (START.md 3.3).
    pub(super) practice: rack_view::Practice,
    /// The item bar (LOOK.md 3.2): the template on each cell, as the hub holds it; asked
    /// when the zone's content arrives and whenever the inventory changed it.
    pub(super) bar: Vec<Option<String>>,
    pub(super) bar_wanted: bool,
    pub(super) bar_ask: Option<crate::hub::Pending<crate::hub::Answer>>,
    spent: crate::bag::Spent,
    /// A travel ticket to act on: reconnect to another zone, reloading its map.
    pub(super) pending_travel: Option<(String, ZoneAddr, Vec<u8>)>,
    /// What this zone was last told of the homing upgrade's switch (MODES.md 17); a zone
    /// newly joined has heard nothing, which is off.
    pub(super) homing_said: bool,
    /// What this zone was last told of "no friendly fire" (MATRIX.md 26), as `homing_said`.
    pub(super) spare_said: bool,
    /// The name the zone's map goes by, which is the word the journey's tables speak (a
    /// stage's `zone`, a trial's `map`); empty without a hub. For every zone but one it is
    /// the zone's id too: `zone_id` is the id the hub knows the zone by, and the two are
    /// apart where a map is played under another id (the valley beside the Town: the
    /// zone `monastery_valley`, whose map's name is `town`; HUB.md 3.12).
    pub(super) zone_name: String,
    pub(super) zone_id: String,
    /// The id of the last zone this connection played that plays the journey's first
    /// stage's map: where the character's journey began (the valley or the Town; HUB.md
    /// 3.12). Kept across travel, so the Dungeon's stairs can name it (CLIENT.md 4.2);
    /// `None` for one that came into the world elsewhere (a dungeon it logged out in).
    pub(super) home: Option<String>,
    /// Events taken from the connection and not handled yet: while the zone's map is
    /// still on its way (a browser fetches it), everything after `Welcome` waits here.
    pub(super) backlog: VecDeque<NetEvent>,
    /// The zone's map is being fetched (a browser): its hash. It is the connection's
    /// map only once it has arrived.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(super) awaiting_map: Option<u64>,
    /// What the HUD keeps of the zone (LOOK.md 3): `app/hud_view/state.rs`.
    pub(super) hud: HudState,
    /// The own blow under way or last struck, as this client tests it itself (FEEL.md 3.6).
    pub(super) own_blow: Option<OwnBlow>,
    /// The first person's view model held with the own body (FEEL.md 3.6).
    pub(super) view_hold: gm_model::anim::Hold,
    /// The camera's jolts for heavy blows given and taken (FEEL.md 3.6), and whether the
    /// own body was drawn knocked down in the frame before (its fall jolts it).
    pub(super) impulse: Impulse,
    pub(super) was_down: bool,
}

/// The camera's jolts (FEEL.md 3.6; SOLDIER-KIT.md 2.5): angles only, added to the view's
/// yaw and pitch after the camera's place is made, never to what the frames carry. Each is
/// an instant jolt and an exponential return (`PUNCH_DECAY_SECS`'s form, its own time to a
/// third); one added while another decays is summed with what is left of it, the total held
/// to `JOLT_MOST` degrees, and no jolt is taken within `JOLT_EVERY` of the last one taken
/// (RA2's J1, the architect's bounds of 2026-12-25: under fifteen heavy strikers the view
/// was a degree off four fifths of the time).
#[derive(Clone, Debug, Default)]
pub(super) struct Impulse {
    /// Each jolt: yaw and pitch in degrees (pitch down positive, as the view's), and its time
    /// to a third.
    jolts: Vec<(f32, f32, f32)>,
    /// Seconds since the last jolt taken (`None` before the first).
    since: Option<f32>,
}

/// The largest jolt the view takes, in degrees, however many are summed; and the least kept.
const JOLT_MOST: f32 = 1.5;
const JOLT_LEAST: f32 = 0.02;
/// The view takes at most one jolt in this many seconds.
const JOLT_EVERY: f32 = 0.25;

/// The jolts by what made them (SOLDIER-KIT.md 2.5): (yaw to the left, pitch down, the time
/// to a third). A heavy blow of the own hand nods the view down with the blade; a heavy blow
/// taken snaps it up and away from the side it came from; a shove, a small one up; a
/// knockdown, a large one up (the eye stays at standing height: the zone's body does not
/// fall).
const JOLT_GIVEN: (f32, f32, f32) = (0.0, 1.2, 0.08);
const JOLT_TAKEN: (f32, f32, f32) = (0.8, -1.4, 0.09);
const JOLT_SHOVED: (f32, f32, f32) = (0.0, -0.6, 0.08);
const JOLT_DOWN: (f32, f32, f32) = (0.0, -2.5, 0.12);

impl Impulse {
    /// A jolt of `yaw` and `pitch` degrees, falling to a third in `third` seconds, unless one
    /// was taken within `JOLT_EVERY`; whether it was taken.
    pub(super) fn add(&mut self, (yaw, pitch, third): (f32, f32, f32)) -> bool {
        if self.since.is_some_and(|s| s < JOLT_EVERY) {
            return false;
        }
        self.since = Some(0.0);
        self.jolts.push((yaw, pitch, third.max(1e-3)));
        true
    }

    /// A frame of `dt` seconds has gone: every jolt returns by its own time, and one under
    /// `JOLT_LEAST` is let go (a fiftieth of a degree is a third of a pixel at 1080 lines:
    /// smaller, it only stirred the picture's edges for half a second more).
    pub(super) fn step(&mut self, dt: f32) {
        if let Some(s) = self.since.as_mut() {
            *s += dt.max(0.0);
        }
        for (yaw, pitch, third) in &mut self.jolts {
            let k = (-dt.max(0.0) / *third).exp();
            *yaw *= k;
            *pitch *= k;
        }
        self.jolts
            .retain(|(y, p, _)| y.abs() + p.abs() > JOLT_LEAST);
    }

    /// The view's turn this frame, `(yaw, pitch)` degrees: the jolts summed, no larger than
    /// `JOLT_MOST`.
    pub(super) fn angles(&self) -> (f32, f32) {
        let (y, p) = self
            .jolts
            .iter()
            .fold((0.0, 0.0), |(y, p), j| (y + j.0, p + j.1));
        let size = (y * y + p * p).sqrt();
        if size > JOLT_MOST {
            (y * JOLT_MOST / size, p * JOLT_MOST / size)
        } else {
            (y, p)
        }
    }
}

/// Where the own striker's hold is taken (FEEL.md 3.6, the architect's of 2026-12-24): on
/// this client's own test of the blow at its drawn strike (`true`); else, should that hold
/// more than once in twenty blows where the zone's word never comes, on the word for a
/// heavy blow and not at all for a light one. What the strike test measured at 150 ms and 3%
/// loss is in FEEL.md 9.
///
/// Decided `false` by the architect on RA2's O1 (2026-12-25): a hold with no hit came in 8% of
/// the own blows on a plain 100 ms link with nobody dodging, and in 44% against a body that
/// dodges (the zone refuses a dodged blow after its geometric test, which a client cannot
/// know); the hold says "it landed", and a dodge is when a player must see that it did not.
/// So one's own heavy blow holds on the zone's word of it, once, with the camera's nod, and a
/// light one does not hold.
pub(super) const OWN_HOLD_ON_TEST: bool = false;

/// A wind-up this long or longer, as drawn, makes a blow heavy; a knockback this large or
/// larger makes it a shove (FEEL.md 3.6; SOLDIER-KIT.md 0.5 as the architect took it).
const HEAVY_WINDUP_SECS: f32 = 0.25;
const SHOVE_KNOCKBACK: f32 = 200.0;

/// A parry holds the parrier and the blow it turned this long (SOLDIER-KIT.md 2.3).
const PARRY_HOLD_MS: u32 = 60;

/// A word of the own hand's blow on a body is that blow's while it struck no longer ago
/// than this; later, it is a bolt's or a pulse's, which hold nothing.
const OWN_WORD_SECS: f32 = 1.0;

/// What the log says of a zone whose map on this site is not the zone's.
#[cfg(target_arch = "wasm32")]
const OTHER_BUILD: &str = "this site's copy of the zone's map is another build";

/// What a blow weighs, as the picture tells it (FEEL.md 3.6): heavy by its row's `heavy`
/// or a wind-up of `HEAVY_WINDUP_SECS` or more in the zone's ticks (what a watcher sees
/// coming); a shove by a knockback of `SHOVE_KNOCKBACK` or more (what the struck body takes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Weight {
    pub(super) heavy: bool,
    pub(super) shove: bool,
}

/// The melee arc an ability's script begins with, and the ticks before it lands.
fn blow_arc(ability: &gm_core::vocab::Ability) -> Option<(&gm_core::vocab::MeleeArc, u32)> {
    match ability.steps.first() {
        Some(gm_core::vocab::Step {
            verb: gm_core::vocab::Verb::MeleeArc(arc),
            at,
        }) => Some((arc, at + arc.timing.windup)),
        _ => None,
    }
}

/// A blow's weight (`Weight`); `dt` a tick's seconds at the zone's rate. What is no blow
/// weighs nothing.
pub(super) fn weight_of(ability: &gm_core::vocab::Ability, dt: f32) -> Weight {
    blow_arc(ability).map_or(Weight::default(), |(arc, windup)| Weight {
        heavy: ability.heavy || windup as f32 * dt >= HEAVY_WINDUP_SECS - 1e-4,
        shove: arc.damage.knockback >= SHOVE_KNOCKBACK,
    })
}

/// How long a blow holds the poses it lands on (FEEL.md 3.6, VOCABULARY.md 5.1): its row's
/// `hit_stop`, whole ticks of the zone's rate; nothing for what is no blow.
pub(super) fn hit_stop_of(ability: &gm_core::vocab::Ability, dt: f32) -> Option<f32> {
    blow_arc(ability)
        .filter(|(arc, _)| arc.hit_stop > 0)
        .map(|(arc, _)| arc.hit_stop as f32 * dt)
}

/// The own blow under way, tested by this client as the zone will test it (FEEL.md 3.6;
/// `Zone::resolve_swings`): on each of its active ticks, the predicted eye and facing against
/// the bodies as the zone will have them on that tick: where they stood at the tick the frame
/// that began it said it was looking at (its `view_tick`), as the zone clamps that rewind when
/// the frame comes (`Zone::queue_input`: `MAX_REWIND_TICKS` behind the tick it comes on) and
/// as far back as its history still reaches then (`HISTORY_TICKS`: a long wind-up's).
#[derive(Clone, Debug)]
pub(super) struct OwnBlow {
    /// The kit's ability and the step that swings, the client tick it was pressed on and the
    /// client ticks it is active on.
    pub(super) ability: u8,
    pub(super) step: u8,
    pub(super) pressed: u32,
    pub(super) from: u32,
    pub(super) until: u32,
    /// The zone's tick the bodies are rewound to, and the zone's tick the press will run on
    /// (`None` before the zone has said which of the frames it has run).
    pub(super) view: u32,
    pub(super) runs: Option<u32>,
    /// The tick the test found a body on, and the body.
    pub(super) contact: Option<(u32, u32)>,
    /// Its striker's hold and the camera's nod made on its word (once a blow: a cleave's
    /// three words nod once).
    pub(super) felt: bool,
}

impl OwnBlow {
    /// The zone's tick the bodies are rewound to on the client's active tick `tick`.
    fn rewound(&self, tick: u32) -> u32 {
        let Some(runs) = self.runs else {
            return self.view;
        };
        let at = runs.wrapping_add(tick.wrapping_sub(self.pressed));
        let kept = at.wrapping_sub(gm_core::sim::HISTORY_TICKS as u32 - 1);
        if gm_core::sim::tick_delta(kept, self.view) > 0 {
            kept
        } else {
            self.view
        }
    }
}

/// The bodies a blow of the own hand could land on as they stood at `view` (the zone's
/// rewind, `History::body_at`): every other living body, as the zone's capsule of it (a
/// boss's as large as it is drawn, `size`), but those nothing hurts (`unhurt`: the town's
/// people).
pub(super) fn blow_bodies(
    c: &ClientState,
    view: u32,
    unhurt: impl Fn(u32) -> bool,
    size: impl Fn(u32) -> f32,
) -> Vec<(u32, gm_core::geom::Capsule)> {
    c.others_at(view as f64)
        .into_iter()
        .filter(|e| e.kind == EntityKind::Player && e.alive() && e.id != c.my_id)
        .filter(|e| !unhurt(e.id))
        .filter_map(|e| match e.spawn {
            SpawnInfo::Player { frame, .. } => Some((
                e.id,
                crate::rpg::Body {
                    id: e.id,
                    origin: e.pos,
                    frame: crate::rpg::frame_of(frame),
                    crouched: e.flags & gm_net::snapshot::flags::CROUCHED != 0,
                    enemy: true,
                    unhurt: false,
                }
                .capsule()
                .scaled(size(e.id)),
            )),
            _ => None,
        })
        .collect()
}

/// Whether nothing hurts a body: one of the town's people (`CreatureDef::npc`, whom the zone
/// keeps `unhurt`).
fn unhurt_of(kinds: &HashMap<u32, BodyKind>, pack: Option<&ContentPack>, id: u32) -> bool {
    match (kinds.get(&id), pack) {
        (Some(BodyKind::Creature { def }), Some(pack)) => {
            pack.creatures.get(*def as usize).is_some_and(|d| d.npc)
        }
        _ => false,
    }
}

/// The own blow, a tick of the prediction after it ran (FEEL.md 3.6): a swing begun on it is
/// kept with the tick its frame went out looking at (`view`) and the zone's tick it will
/// come on and run on, from the newest snapshot (the zone's tick and the last of the own
/// frames it had run: one frame a tick after it, the one before it waiting); on each of its
/// active ticks, while its script still runs, the predicted eye and facing are tested as
/// `Zone::resolve_swings` tests them, the wall between them too, against the bodies where the
/// zone will have them (`OwnBlow`; `bodies` gives them at a tick). The body found on this
/// tick, the first time one is.
pub(super) fn own_test(
    c: &ClientState,
    view: u32,
    world: &dyn CollisionWorld,
    blow: &mut Option<OwnBlow>,
    bodies: impl FnOnce(u32) -> Vec<(u32, gm_core::geom::Capsule)>,
) -> Option<u32> {
    let begun = c.actions.iter().find_map(|a| match *a {
        gm_core::sim::Action::Swing {
            ability,
            step,
            active_from,
            active_until,
        } => Some((ability, step, active_from, active_until)),
        _ => None,
    });
    if let Some((ability, step, from, until)) = begun {
        let newest = c
            .snapshots()
            .back()
            .filter(|s| s.last_input_tick != 0 && view != 0);
        let runs = newest.map(|s| {
            s.server_tick
                .wrapping_add(c.tick.wrapping_sub(s.last_input_tick))
        });
        // The zone clamps the rewind on the tick the frame comes on, the one before it runs.
        let comes = runs.map(|r| r.wrapping_sub(1));
        let floor = comes.map(|t| t.wrapping_sub(gm_core::sim::MAX_REWIND_TICKS));
        let view = match floor {
            Some(f) if gm_core::sim::tick_delta(f, view) > 0 => f,
            _ => view,
        };
        *blow = Some(OwnBlow {
            ability,
            step,
            pressed: c.tick,
            from,
            until,
            view,
            runs,
            contact: None,
            felt: false,
        });
    }
    let b = blow.as_mut()?;
    let active = gm_core::sim::tick_delta(c.tick, b.from) >= 0
        && gm_core::sim::tick_delta(c.tick, b.until) < 0;
    let running = c.mover.script.is_some_and(|s| s.ability == b.ability);
    if b.contact.is_some() || !active || !running {
        return None;
    }
    let ability = c.sheet.kit.abilities.get(b.ability as usize)?;
    let Some(gm_core::vocab::Verb::MeleeArc(arc)) =
        ability.steps.get(b.step as usize).map(|s| &s.verb)
    else {
        return None;
    };
    let (eye, yaw) = (c.mover.eye(), c.mover.yaw);
    let found = bodies(b.rewound(c.tick)).into_iter().find(|(_, capsule)| {
        gm_core::sim::melee_hit_point(eye, yaw, arc, capsule)
            .is_some_and(|point| world.trace(Hull::Point, eye, point).fraction >= 1.0)
    })?;
    b.contact = Some((c.tick, found.0));
    Some(found.0)
}

/// Another body's blow a word is of: the ability its striker is drawn acting in its swing
/// or in the recovery after it (a swing no frame drew), and whether it is drawn swinging.
pub(super) fn blow_of<'a>(
    by: u32,
    others: &[gm_net::client::RenderEntity],
    pack: Option<&'a ContentPack>,
) -> Option<(&'a gm_core::vocab::Ability, bool)> {
    use gm_core::sim::anim;
    let e = others
        .iter()
        .find(|e| e.id == by && matches!(e.anim, anim::SWING | anim::RECOVER))?;
    let index = (e.acting as usize).checked_sub(1)?;
    let ability = &pack?.abilities.get(index)?.ability;
    blow_arc(ability).map(|_| (ability, e.anim == anim::SWING))
}

/// Whether a word is the zone's about a blow on the own body (the architect's F2 of
/// 2026-12-24): a hit of another's hand on it, or its parry of another's blow. It is felt as
/// it comes (`own_struck_of`), not on the striker's drawn strike: the own stagger, the bar
/// and the knock-back come with the snapshot already.
pub(super) fn about_own(w: &crate::fx::Word, me: u32) -> bool {
    match w.said {
        crate::fx::Said::Hit { on, .. } => on == me && w.by != me,
        crate::fx::Said::Parried => true,
        crate::fx::Said::Healed { .. } => false,
    }
}

/// The blow a striker's newest record names: the ability it acts, when its script begins
/// with a blow (it winds up, swings or recovers as the word of its blow comes).
fn newest_blow<'a>(
    striker: Option<&gm_net::snapshot::EntityState>,
    pack: Option<&'a ContentPack>,
) -> Option<&'a gm_core::vocab::Ability> {
    striker
        .filter(|e| gm_core::sim::anim::acts(e.anim))
        .and_then(|e| (e.acting as usize).checked_sub(1))
        .and_then(|i| pack?.abilities.get(i))
        .map(|d| &d.ability)
        .filter(|a| blow_arc(a).is_some())
}

/// Whether a word of a hit is a lasting harm's pulse as this client can tell it (FEEL.md 3.6;
/// the reviewer's interim rule, RA2 P1, decided 2026-12-25, until the wire carries a hit's
/// kind): stamped on one of the zone's pulse ticks (`DOT_PULSES_PER_S` a second, on its whole
/// seconds), or on the tick before one (a pulse's word comes just before its tick's snapshot
/// and is stamped with the one before), about a body that carries Bleed or Burn (`status`,
/// its bits). Such a word is felt by nobody: it holds no pose, makes no flinch and jolts no
/// camera. It costs a blow that lands on such a tick on such a body its hold and its flinch.
pub(super) fn a_pulse(w: &crate::fx::Word, status: u32, rate: TickRate) -> bool {
    use gm_core::vocab::Status;
    if !matches!(w.said, crate::fx::Said::Hit { .. }) {
        return false;
    }
    let every = (rate.hz() / gm_core::matrix::DOT_PULSES_PER_S).max(1);
    let harmed = [Status::Bleed, Status::Burn, Status::Venom]
        .iter()
        .any(|s| status & (1 << s.index()) != 0);
    harmed
        && [w.stamp, w.stamp.wrapping_add(1)]
            .iter()
            .any(|t| t % every == 0)
}

/// The status bits of the body a word of a hit is about, as `others` draw it (0 for one not
/// among them).
fn struck_status(w: &crate::fx::Word, others: &[gm_net::client::RenderEntity]) -> u32 {
    match w.said {
        crate::fx::Said::Hit { on, .. } => {
            others.iter().find(|e| e.id == on).map_or(0, |e| e.status)
        }
        _ => 0,
    }
}

/// The camera's jolt for a blow taken (FEEL.md 3.6, SOLDIER-KIT.md 2.5), as its word comes:
/// a heavy blow's up and away from the side it came from (`striker_at` against the view
/// facing `view_yaw` from `me_at`), a shove's small one up; none for a light blow, a blow a
/// guard took part of, a word of no blow, or a pulse's (`a_pulse`, by the own body's
/// statuses, `own_status`).
pub(super) fn jolt_taken(
    w: &crate::fx::Word,
    striker: Option<&gm_net::snapshot::EntityState>,
    pack: Option<&ContentPack>,
    (me_at, view_yaw): (Vec3, f32),
    rate: TickRate,
    own_status: u32,
) -> Option<(f32, f32, f32)> {
    if a_pulse(w, own_status, rate) {
        return None;
    }
    let crate::fx::Said::Hit {
        amount, absorbed, ..
    } = w.said
    else {
        return None;
    };
    let blow = newest_blow(striker, pack).filter(|_| amount > 0 && absorbed == 0)?;
    let weight = weight_of(blow, rate.dt());
    if weight.heavy {
        let from = Vec3::from(gm_net::quant::dequantize_pos3(striker?.pos));
        let (_, right) = gm_core::movement::yaw_vectors(view_yaw);
        let on_right = (from - me_at).dot(right) > 0.0;
        let (yaw, pitch, third) = JOLT_TAKEN;
        Some((if on_right { yaw } else { -yaw }, pitch, third))
    } else {
        weight.shove.then_some(JOLT_SHOVED)
    }
}

/// What a word about a blow on the own body does to the own body as it comes (F2; FEEL.md
/// 3.6): how long its pose and the view model are held, and whether it flinches and how hard
/// (`flinch_of`'s rule). The blow is the striker's as its newest record says (`striker`: it
/// winds up still, or swings, as the word comes); `me_at` where the own body stands and the
/// way it faces; the parry holds the parrier `PARRY_HOLD_MS`. Nothing for a pulse's word
/// (`a_pulse`, by the own body's statuses, `own_status`).
pub(super) fn own_struck_of(
    w: &crate::fx::Word,
    striker: Option<&gm_net::snapshot::EntityState>,
    pack: Option<&ContentPack>,
    me_at: (Vec3, f32),
    rate: TickRate,
    own_status: u32,
) -> (Option<f32>, Option<bool>) {
    if a_pulse(w, own_status, rate) {
        return (None, None);
    }
    let dt = rate.dt();
    let blow = newest_blow(striker, pack);
    match w.said {
        crate::fx::Said::Hit {
            amount, absorbed, ..
        } if amount > 0 && absorbed == 0 => {
            let Some(blow) = blow else {
                return (None, None);
            };
            let weight = weight_of(blow, dt);
            let front = striker.is_some_and(|e| {
                let from = Vec3::from(gm_net::quant::dequantize_pos3(e.pos));
                let to = (from - me_at.0).truncate().normalize_or_zero();
                let (facing, _) = gm_core::movement::yaw_vectors(me_at.1);
                to.dot(facing.truncate()) >= 0.0
            });
            (
                hit_stop_of(blow, dt),
                Some((weight.heavy || weight.shove) && front),
            )
        }
        crate::fx::Said::Parried => (Some(rate.ms_to_ticks(PARRY_HOLD_MS) as f32 * dt), None),
        _ => (None, None),
    }
}

/// Whom a word of a hit makes flinch once it is shown (FEEL.md 3.6), by the avatars' keys,
/// and whether hard: the body a blow took health from, unless a guard took part of it (its
/// shield jolts instead, SOLDIER-KIT.md 2.6) or it was the death blow; hard under a heavy
/// blow or a shove that came from in front of it (its striker within 90 degrees of its
/// facing: thrown back toward a striker behind it, it would read wrong), light otherwise. A
/// blow's word alone: a bolt's, an area's and a pulse's make none (their striker is drawn in
/// no blow). `own`: the own blow a word of the own hand is of; `me_at`: where the own body is
/// drawn and the way it faces.
pub(super) fn flinch_of(
    w: &crate::fx::Word,
    me: u32,
    others: &[gm_net::client::RenderEntity],
    pack: Option<&ContentPack>,
    own: Option<&gm_core::vocab::Ability>,
    me_at: (Vec3, f32),
    rate: TickRate,
) -> Option<(u32, bool)> {
    let crate::fx::Said::Hit {
        on,
        amount,
        absorbed,
        killed,
        ..
    } = w.said
    else {
        return None;
    };
    if amount == 0 || absorbed > 0 || killed || a_pulse(w, struck_status(w, others), rate) {
        return None;
    }
    let blow = if w.by == me {
        own?
    } else {
        blow_of(w.by, others, pack)?.0
    };
    let weight = weight_of(blow, rate.dt());
    let at = |id: u32| {
        if id == me {
            Some(me_at)
        } else {
            others.iter().find(|e| e.id == id).map(|e| (e.pos, e.yaw))
        }
    };
    let front = match (at(on), at(w.by)) {
        (Some((pos, yaw)), Some((from, _))) => {
            let to = (from - pos).truncate().normalize_or_zero();
            let (facing, _) = gm_core::movement::yaw_vectors(yaw);
            to.dot(facing.truncate()) >= 0.0
        }
        _ => false,
    };
    let key = if on == me { OWN } else { on };
    Some((key, (weight.heavy || weight.shove) && front))
}

/// Whose poses a word of the zone's holds once it is shown (FEEL.md 3.6), and for how long,
/// by the keys of the avatars' tracks (`OWN` for the own body): a hit's striker when it is
/// another body drawn in its swing, for its blow's `hit_stop` (a hold never reaches into a
/// recovery; the own striker is held by its own test, `OWN_HOLD_ON_TEST`, else a heavy own
/// blow is held here); the body struck, as long, unless a guard took part of the blow; a
/// parry of the own body's, the parrier and the striker it turned, for `PARRY_HOLD_MS`.
/// `own`: the own blow a word of the own hand is of, when one struck lately
/// (`OWN_WORD_SECS`); `rate` the zone's.
pub(super) fn held_by(
    w: &crate::fx::Word,
    me: u32,
    others: &[gm_net::client::RenderEntity],
    pack: Option<&ContentPack>,
    own: Option<&gm_core::vocab::Ability>,
    rate: TickRate,
) -> Vec<(u32, f32)> {
    let dt = rate.dt();
    let key = |id: u32| if id == me { OWN } else { id };
    let mut held = Vec::new();
    // A pulse's word holds nobody (`a_pulse`).
    if a_pulse(w, struck_status(w, others), rate) {
        return held;
    }
    match w.said {
        crate::fx::Said::Hit {
            on,
            amount,
            absorbed,
            ..
        } => {
            let (blow, swinging) = if w.by == me {
                (own, false)
            } else {
                blow_of(w.by, others, pack).map_or((None, false), |(b, s)| (Some(b), s))
            };
            let Some(span) = blow.and_then(|b| hit_stop_of(b, dt)) else {
                return held;
            };
            let heavy = blow.is_some_and(|b| weight_of(b, dt).heavy);
            if swinging || (w.by == me && !OWN_HOLD_ON_TEST && heavy) {
                held.push((key(w.by), span));
            }
            if amount > 0 && absorbed == 0 {
                held.push((key(on), span));
            }
        }
        crate::fx::Said::Parried => {
            let span = rate.ms_to_ticks(PARRY_HOLD_MS) as f32 * dt;
            held.push((OWN, span));
            held.push((key(w.by), span));
        }
        crate::fx::Said::Healed { .. } => {}
    }
    held
}

impl Online {
    pub(super) fn known_names(&self) -> Vec<String> {
        let people = |id: &u32| self.kinds.get(id) == Some(&BodyKind::Human);
        let here = self.names.iter().filter(|(id, _)| people(id));
        let here = here.map(|(_, (name, ..))| name.clone());
        here.chain(self.social.party.iter().cloned()).collect()
    }

    pub(super) fn build_name_of(
        &self,
        pack: &ContentPack,
        build: &gm_core::build::Build,
    ) -> String {
        pack.builds
            .iter()
            .find(|b| &b.build == build)
            .map_or_else(|| "custom".to_string(), |b| b.name.clone())
    }

    fn tell_unhurt(&mut self) {
        let (kinds, pack) = (&self.kinds, self.pack.as_ref());
        if let Some(c) = &mut self.client {
            let ids = kinds.keys().copied();
            c.set_unhurt(ids.filter(|&id| unhurt_of(kinds, pack, id)));
        }
    }
}

/// How the client reaches its zone: directly, or with a ticket from the hub.
pub(super) struct Entry {
    pub(super) zone: ZoneAddr,
    pub(super) token: Vec<u8>,
    pub(super) zone_name: String,
}

/// How far a seat brings the own eye under the standing one (SKILLS.md 2): 18 u over the
/// feet, a little under the crouched eye's 24.
const SIT_DROP: f32 = 28.0;

/// The own body's running script, as the prediction has it: the ability, and how many
/// ticks into it the predicted tick is.
fn own_script_of(c: &ClientState) -> Option<(&gm_core::vocab::Ability, u32)> {
    let s = c.mover.script?;
    let ability = c.sheet.kit.abilities.get(s.ability as usize)?;
    let elapsed = gm_core::sim::tick_delta(c.tick, s.started).max(0) as u32;
    Some((ability, elapsed))
}

/// The slot a tick's input newly presses, as the mover reads it (`gm_core::sim::mover`'s
/// own order: an action key, the primary in hand, the secondary, the four actives), for a
/// press the prediction refused: a key held from the tick before is no new press.
fn pressed_slot(
    kit: &gm_core::build::Kit,
    m: &gm_core::sim::Mover,
    input: &gm_core::sim::Input,
    keys_before: u16,
    key_before: u8,
) -> Option<u8> {
    use gm_core::sim::buttons;
    let pressed = input.buttons & !keys_before;
    if input.ability > 0 && (input.ability as usize) <= kit.actives.len() {
        return kit.actives[input.ability as usize - 1].filter(|_| input.ability != key_before);
    }
    if pressed & buttons::PRIMARY != 0 {
        return m.in_hand(kit);
    }
    if pressed & buttons::SECONDARY != 0 && kit.mode != gm_core::vocab::Mode::Fps {
        return kit.secondary;
    }
    let actives = [
        buttons::ABILITY1,
        buttons::ABILITY2,
        buttons::ABILITY3,
        buttons::ABILITY4,
    ];
    let i = actives.iter().position(|b| pressed & b != 0)?;
    kit.actives[i]
}

/// A body in a leap, or just down from one, plays the leap's own clip (`Effects::leaping`): the
/// clip is told, and the stance it is drawn in returned.
fn leapt(
    leap: Option<(u16, u8)>,
    pack: Option<&ContentPack>,
    active: Option<&mut Active>,
    key: u32,
) -> Option<u8> {
    let (id, stance) = leap?;
    let def = pack?.abilities.get((id as usize).checked_sub(1)?)?;
    let act = gm_model::anim::Act::default();
    active?.avatars.acting(key, act, Some(&def.key));
    Some(stance)
}

/// The own body's stance as the frame draws it (LOOK.md 13): what the zone says of it,
/// except that its own script is shown from the prediction, a round trip sooner, at the
/// predicted tick (`own_script_of`): its swing on the tick the blow becomes active.
fn own_anim_of(c: &ClientState) -> u8 {
    use gm_core::sim::anim;
    use gm_core::vocab::Verb;
    let said = c.own_anim;
    // A blow or a cast the prediction runs once its dash, guard, parry, reload or an item's
    // use is over is drawn before the zone's word of that, which is a round trip old: else a
    // blow pressed as a dash ends is heard at its strike and drawn late or never (FEEL.md 9;
    // review RA1, F6; the reload and the use since review RA3's edge of it).
    // (A dash's or a guard's own script is the zone's word's: it is not drawn over it.)
    let over = c.mover.dash.is_none()
        && c.mover.guard == gm_core::sim::GuardState::None
        && !c.mover.reloading(c.tick)
        && c.mover.using_item(c.tick).is_none();
    let runs = own_script_of(c).is_some_and(|(a, _)| {
        !matches!(
            a.steps.first().map(|s| &s.verb),
            Some(Verb::MoveSelf(_) | Verb::Guard(_)) | None
        )
    });
    let drawn_over = over
        && runs
        && matches!(
            said,
            anim::DASH | anim::GUARD | anim::PARRY | anim::RELOAD | anim::USE
        );
    if !c.synced() {
        anim::IDLE
    } else if said == anim::SIT && matches!(c.mover.seat, gm_core::sim::Seat::Rising(_)) {
        // Getting up from the press on, as the mover does.
        anim::RISE
    } else if !c.own_alive
        || !(anim::acts(said) || drawn_over || matches!(said, anim::IDLE | anim::RUN | anim::AIR))
    {
        // Dead, staggered, commanding, dashing, guarding: the zone's word.
        said
    } else if c.mover.seated() {
        anim::SIT
    } else if let Some((ability, elapsed)) = own_script_of(c) {
        gm_core::sim::script_anim(ability, elapsed)
    } else if !c.mover.mv.on_ground {
        // The feet are predicted here, so their stance is too: a run that waited for the
        // zone's word slid for a round trip before the legs moved (and the script over
        // here and not yet there is the same case).
        anim::AIR
    } else if c.mover.ground_speed() > 10.0 {
        anim::RUN
    } else {
        anim::IDLE
    }
}

/// What the zone says of the own bolts, told to the ones drawn from the hand (LOOK.md
/// 13.8): each zone's bolt of an own shot, the first place it was seen at, and, once it is
/// gone, the last and how much of its way was unseen after it. `dt`: a tick's seconds.
/// `in_sight`: whether a place is in what the own eye sees (its leaf's PVS): the zone sends
/// a bolt only while it is (`gm-server`'s session, by the eye's PVS), so one whose way on left it went out of
/// sight, and met nothing to be heard (FEEL.md 9: review RA1, F3).
fn heard_own_bolts(
    c: &ClientState,
    effects: &mut crate::fx::Effects,
    dt: f32,
    in_sight: &dyn Fn(Vec3) -> bool,
) {
    let place =
        |e: &gm_net::snapshot::EntityState| Vec3::from(gm_net::quant::dequantize_pos3(e.pos));
    for (&id, track) in c.tracks() {
        let (Some((_, first)), Some((at, last))) = (track.samples.front(), track.samples.back())
        else {
            continue;
        };
        let SpawnInfo::Projectile {
            owner, input_tick, ..
        } = first.spawn
        else {
            continue;
        };
        if owner != c.my_id {
            continue;
        }
        // In no newer table: it met something, or its time was up, within a tick of the
        // last one it was in.
        let gone = (track.removed_at.is_some() || track.seen != c.newest_tick).then(|| {
            let more = gm_core::sim::tick_delta(track.seen, *at) + 1;
            (place(last), more as f32 * dt)
        });
        // Its way on from its last sample, out of the eye's sight: gone from sight, not met.
        let before = track
            .samples
            .iter()
            .rev()
            .nth(1)
            .map_or(place(last), |(_, e)| place(e));
        let gone = gone.filter(|(last, _)| in_sight(*last + (*last - before)));
        effects.heard(input_tick, id, place(first), gone);
    }
}

/// Where the own body takes a blow in the frame: its chest, and over its head, where its
/// number floats from.
#[derive(Clone, Copy, Debug)]
struct OwnSpot {
    chest: Vec3,
    head: Vec3,
}

impl OwnSpot {
    fn of(feet: Vec3, crouched: bool) -> OwnSpot {
        let chest = feet + Vec3::Z * crate::fx::chest_of(crouched);
        OwnSpot {
            chest,
            head: chest + Vec3::Z * 26.0,
        }
    }
}

/// The zone's tick as this client reckons it `since` seconds after the snapshot of tick
/// `newest` came (FEEL.md 3 rule 5, since 2026-12-25, AP6b): that tick and the whole ticks
/// of `dt` since. What a word of the zone's is stamped with as it comes: the newest
/// snapshot's tick alone was early by however far the snapshots lagged the reliable stream
/// (a snapshot lost or late), the tick its sound is spaced by too.
fn reckoned_tick(newest: u32, since: f32, dt: f32) -> u32 {
    newest.wrapping_add((since / dt.max(1e-4)).floor().max(0.0) as u32)
}

/// The stamp of a word taken this frame: `reckoned_tick` from the newest snapshot (its tick,
/// and the poll of the frame that took it, `Online::newest_came`) to the frame's poll before
/// this one (`Online::polls`). The client sees what came only at a frame's poll: the word came
/// after the poll before (else that poll had brought it) and the snapshot before the poll that
/// took it, so the ticks between those two polls are never more than the zone ran between
/// them, and the stamp is never past the word's own tick (timed from the frames' polls
/// themselves it was up to a frame late: two ticks at 30 frames a second at 64 Hz, the strike
/// test's cases).
fn stamp_of(newest_came: (u32, Instant), newest: u32, polls: (Instant, Instant), dt: f32) -> u32 {
    let since = if newest_came.0 == newest {
        polls
            .0
            .saturating_duration_since(newest_came.1)
            .as_secs_f32()
    } else {
        0.0
    };
    reckoned_tick(newest, since, dt)
}

/// A hit the zone told of, now that it is due (FEEL.md 3.5): a spark where it landed, the
/// body it took health from lit (whether or not this client knows that body's health),
/// the number: the own hand's in gold, another's small, the own body's loss in red with
/// the frame's red edge. Handed back for the sound with what it says (`Blow`): the sound's
/// sets say what of it is heard (`Scene::struck`: a hit of a row heard by the verbs' sets
/// where the wire carries the struck body's health, as before; a stranger's hit by such a
/// row only as the stagger it causes, SOUND.md 6; a blow all blocked by a guard of no set of
/// its own not at all; a death blow as the death), and whether it is a lasting harm's pulse
/// (`a_pulse`, at the zone's `rate`), which keeps a body's gap.
fn show_hit(
    w: crate::fx::Word,
    me: u32,
    own: OwnSpot,
    others: &[gm_net::client::RenderEntity],
    effects: &mut crate::fx::Effects,
    rate: TickRate,
) -> Option<crate::sound::cues::Struck> {
    use crate::sound::cues::{Blow, Struck};
    let crate::fx::Said::Hit {
        on,
        at,
        amount,
        absorbed,
        matchup,
        killed,
        ability,
    } = w.said
    else {
        return None;
    };
    let blow = Blow {
        amount,
        absorbed,
        killed,
        known: true,
        pulse: a_pulse(&w, struck_status(&w, others), rate),
    };
    let of_hand = |id: u32| if id == me { OWN } else { id };
    // What a guard took is seen where the guard is held (LOOK.md 13.14), and a parry's answer
    // on the body that parried: the own one is told of its own (`Said::Parried`).
    let chest = |id: u32| {
        let found = others.iter().find(|e| e.id == id);
        let found =
            found.map(|e| OwnSpot::of(e.pos + Vec3::Z * Hull::Player.mins().z, false).chest);
        found.or_else(|| (id == me).then_some(own.chest))
    };
    if let (Some(struck), Some(striker)) = (chest(on), chest(w.by)) {
        if absorbed > 0 {
            let share = absorbed as f32 / (absorbed + amount) as f32;
            effects.stopped(on == me, struck, striker, of_hand(w.by), share);
        }
        if w.by != me && effects.answers(w.by) {
            effects.turned_aside(w.by, crate::fx::Side::Foe, striker, struck);
        }
    }
    // (Its spark is its striker's ability's: the own body is `OWN` to the effects.)
    effects.hit_by(of_hand(w.by), ability);
    let struck = of_hand(on);
    if ability == 0 && a_pulse(&w, effects.borne(struck), rate) {
        effects.hit_by_pulse(struck);
    }
    if on == me {
        effects.taken(own.chest, own.head, amount);
        return Some(Struck::Own {
            tick: w.stamp,
            by: w.by,
            blow,
        });
    }
    if w.by == me {
        effects.hit(at, on, amount, absorbed, matchup);
    } else {
        effects.seen_hit(at, on, amount);
    }
    let known = others.iter().any(|e| e.id == on && e.health.is_some());
    Some(Struck::Body {
        id: on,
        by: w.by,
        at,
        tick: w.stamp,
        blow: Blow { known, ..blow },
    })
}

/// What a frame knows of a blow to come from the body `id`, drawn in the stance `drawn`
/// at the whole render tick `t` (FEEL.md 3.5, `Told::due`): by the samples of its track the
/// render tick has not reached, in their order. A strike is still to be drawn when one of
/// them turns the body to the swing or ends its wind-up (FEEL.md 3.2); else it winds up
/// when the last stance known of it is the wind-up. A body not in the frame holds nothing.
fn coming_of(c: &ClientState, id: u32, drawn: Option<u8>, t: u32) -> crate::fx::Coming {
    use crate::fx::Coming;
    use gm_core::sim::anim::{SWING, WINDUP};
    let (Some(mut was), Some(track)) = (drawn, c.tracks().get(&id)) else {
        return Coming::Nothing;
    };
    for (_, e) in track.samples.iter().filter(|(tick, _)| *tick > t) {
        if (e.anim == SWING && was != SWING) || (was == WINDUP && e.anim != WINDUP) {
            return Coming::Strike;
        }
        was = e.anim;
    }
    if was == WINDUP {
        Coming::WindUp
    } else {
        Coming::Nothing
    }
}

/// The combo counter (MODES.md 4.6) as a word of the zone's is shown (FEEL.md 3.5, `App::told`):
/// a blow of the own hand on another body counts, and one within `COMBO_SECS` of the one
/// before goes on with the chain. The counter is a form the word takes, so it is shown when
/// the picture reaches the word, with the spark and the number; until 2026-12-24 (AP5) it was
/// counted as the word came, and a bolt's "2 hits" was drawn while the bolt was in the air.
fn combo_counted(
    combo: (u32, Option<Instant>),
    w: &crate::fx::Word,
    me: u32,
    now: Instant,
) -> (u32, Option<Instant>) {
    let crate::fx::Said::Hit { on, .. } = w.said else {
        return combo;
    };
    if w.by != me || on == me {
        return combo;
    }
    match combo {
        (n, Some(last)) if now.duration_since(last).as_secs_f32() < COMBO_SECS => {
            (n + 1, Some(now))
        }
        _ => (1, Some(now)),
    }
}

/// How far a body's head is lower than standing: crouched, by its record's flag (MODES.md
/// 3.5); seated or on his knees, by its stance (TB-293: the kneeling sacristan's name and
/// words hung a head over him). What stands over a head follows it down.
pub(crate) fn crouch_drop_of(e: &gm_net::client::RenderEntity) -> f32 {
    if gm_core::sim::anim::sits(e.anim) {
        SEATED_DROP
    } else if e.flags & gm_net::snapshot::flags::CROUCHED != 0 {
        gm_core::sim::CROUCH_DROP
    } else {
        0.0
    }
}

/// How much lower a seated or kneeling head is than a standing one, in units: the kneel
/// lowers the body by about four fifths of its hips' height (gm-model's pose).
const SEATED_DROP: f32 = 28.0;

/// A land's gate's sentence (`said.gate_<key>`; docs/WORLD.md, "A gate that opens by the
/// journey"): the words table finds no `said` row by its key at run time, so each gate's is
/// named here.
fn gate_said(key: &str) -> Option<&'static str> {
    Some(w(match key {
        "narrows" => W::SaidGateNarrowsText,
        "pass" => W::SaidGatePassText,
        _ => return None,
    }))
}

pub(super) fn online(
    opts: &Options,
    sim: &Sim,
    map_hash: u64,
    entry: Entry,
) -> Result<Online, Error> {
    log::info!("connecting to the zone as {}", opts.name);
    Ok(Online {
        net: NetClient::connect(
            entry.zone,
            opts.name.clone(),
            opts.build.clone(),
            opts.team,
            entry.token,
        )?,
        welcome: None,
        client: None,
        worn: gm_core::build::Worn::NONE,
        pack: None,
        team: 0,
        build_name: String::new(),
        accumulator: 0.0,
        slip: 0.0,
        own_script: None,
        own_ability_key: 0,
        prev_origin: sim.curr.origin,
        curr_origin: sim.curr.origin,
        last_snapshot: Instant::now(),
        newest_came: (0, Instant::now()),
        polls: (Instant::now(), Instant::now()),
        shown: Default::default(),
        rate: TickRate::COMBAT,
        names: HashMap::new(),
        bodies: HashMap::new(),
        looks: HashMap::new(),
        props: Vec::new(),
        kinds: HashMap::new(),
        squad: Vec::new(),
        social: Social::default(),
        stalls: Vec::new(),
        stall_opened: false,
        hud: HudState::default(),
        own_blow: None,
        view_hold: Default::default(),
        impulse: Impulse::default(),
        was_down: false,
        gm: false,
        #[cfg(not(target_arch = "wasm32"))]
        tuning: Default::default(),
        gm_note: String::new(),
        kills: 0,
        deaths: 0,
        told: Default::default(),
        heals: Vec::new(),
        most_health: HashMap::new(),
        map_hash,
        build_link: Default::default(),
        kit_note: None,
        practice: Default::default(),
        bar: vec![None; gm_core::sim::BAR_CELLS],
        bar_wanted: false,
        bar_ask: None,
        spent: Default::default(),
        pending_travel: None,
        homing_said: false,
        spare_said: false,
        zone_id: entry.zone_name.clone(),
        zone_name: entry.zone_name,
        home: None,
        backlog: VecDeque::new(),
        awaiting_map: None,
    })
}

/// How a step of the online frame ends when the frame cannot go on: with the camera
/// where the local walk left it (the zone is between maps, or gone and the screens come
/// back), or with nothing (the program is ending).
enum Cut {
    Here,
    End,
}

/// What the prediction of a frame found (`App::predict`): the own body's actions by its
/// own ticks and the ground it covered (for the sound and the view model), the mode, and
/// the tick's length.
struct Predicted {
    own_actions: Vec<gm_core::sim::Action>,
    /// The client tick of each.
    own_ticks: Vec<u32>,
    own_travel: f32,
    /// The own scripts begun and stopped by the frame's ticks (`cues::OwnCast`).
    own_casts: Vec<(u32, crate::sound::cues::OwnCast)>,
    /// The own scripts stopped before their end: the slot, the tick each began on, and
    /// the last of the own ticks the zone had run when it was found stopped.
    own_cut: Vec<(u8, u32, u32)>,
    rpg: bool,
    scripted: bool,
    dt: f32,
    /// The own blow's contact, when this frame's ticks found one (FEEL.md 3.6): the body.
    own_contact: Option<u32>,
}

/// Where the frame is seen from (`App::seen`): the own hull's drawn origin, the eye over
/// it, the camera of the viewport, the interpolation tick and the other entities at it.
struct Seen {
    centre: Vec3,
    eye: Vec3,
    camera: Vec3,
    /// The render tick, and the whole one it has reached: a sample's state takes effect at
    /// its own tick, for the picture and for the sound alike. Each in a type that holds it
    /// however long the zone has been up (FEEL.md 3.1): a single holds every whole tick
    /// only to 2^24, three days of a combat zone.
    at: f64,
    t: u32,
    others: Vec<gm_net::client::RenderEntity>,
    my_team: u8,
    viewport: Viewport,
}

/// The smith's blow at his anvil (`npc_anim`): the client's own clock, and so the times
/// the clip of it is stretched to (MODELS.md 9.1).
const SMITHING: gm_model::anim::Act = gm_model::anim::Act {
    windup: 0.55,
    active: 0.15,
    recover: 0.4,
};

/// A body that comes between the eye and the own one is thinned at this pace (a time
/// constant), and comes back at it.
const THIN_SECS: f32 = 0.1;

impl App {
    /// The zone is left (the person chose to, or its connection ended): the characters are
    /// shown again, with the reason if there is one.
    pub(super) fn leave_zone(&mut self, why: &str) {
        if let (Some(o), Some(who), false) = (&self.online, self.session.character, why.is_empty())
        {
            self.screens.tally.cut_off(who, &o.zone_id);
        }
        self.hang_up();
        self.sound.quiet();
        self.screens.menu = None;
        self.screens.bag = None;
        self.screens.people = None;
        self.screens.close_gm();
        self.session.character = None;
        self.screens.chat.clear();
        self.clear_moments();
        self.screens.notices.clear();
        self.scene.entities.clear();
        self.scene.bodies.clear();
        self.scene.glides = Glides::default();
        self.scene.squad_view.clear();
        self.scene.party_view.clear();
        self.scene.target_view = None;
        if let Some(front) = &mut self.screens.front {
            front.back_to_characters(why);
            self.screens.front_up = true;
            self.back_to_title();
        }
    }

    /// Hang up on the zone without waiting for it: the goodbye is said on the connection's
    /// own thread while the frames go on.
    pub(super) fn hang_up(&mut self) {
        // (The map that is loaded is whatever `switch_map` last loaded: a zone that was
        // left while its map was still on the way has not changed it.)
        self.rpg.halt();
        self.rpg.clear_target();
        if let Some(mut o) = self.online.take() {
            o.net.hang_up();
            self.session.leaving.push((o.net, Instant::now()));
        }
        // A map still being fetched for that zone arrives in a slot nobody reads, and the
        // land it waited for is forgotten (review RV11, finding 8).
        #[cfg(target_arch = "wasm32")]
        {
            self.web.pending_fetch = Default::default();
            self.web.land_wanted = None;
            self.web.land_wait = None;
        }
    }

    /// The hub gave a ticket: connect to its zone as the character it is for.
    pub(super) fn enter_zone(
        &mut self,
        ticket: gm_hub_proto::protocol::ZoneTicket,
        name: String,
        event_loop: &ActiveEventLoop,
    ) {
        log::info!("hub ticket for zone {} at {}", ticket.zone, ticket.addr);
        let reachable = if cfg!(target_arch = "wasm32") {
            ticket.web.is_some()
        } else {
            true
        };
        // What cannot be entered: why, for the log, and what a player reads of it.
        let entered = if reachable {
            self.opts.name = name.clone();
            let entry = Entry {
                zone: ticket_addr(&ticket),
                token: bitcode::encode(&ticket.token),
                zone_name: ticket.zone.clone(),
            };
            // What will be loaded when the zone answers: a map already on its way in.
            let loaded = self
                .world
                .pending_map
                .as_ref()
                .map_or(self.world.map_hash, |m| m.1);
            online(&self.opts, &self.sim, loaded, entry)
                .map_err(|e| (e.to_string(), w(W::UiLoginErrorServerTrouble).to_string()))
        } else {
            let place = [("place", crate::words::place(&ticket.zone).0.into())];
            let told = say(W::SaidTravelNoBrowserText, &place);
            Err((format!("zone {} has no web listener", ticket.zone), told))
        };
        match entered {
            Ok(online) => {
                self.online = Some(online);
                self.input.use_asked = None;
                let who = ticket.token.payload.character;
                self.screens.tally.comes_in(who, &ticket.zone);
                self.session.character = Some(who);
                // Remembered for a person; a command line that named it leaves no trace.
                if self.returns_to_screens() {
                    self.settings.character = name;
                }
            }
            Err((why, told)) if self.returns_to_screens() => {
                log::warn!("{why}");
                if let Some(front) = &mut self.screens.front {
                    front.back_to_characters(&told);
                }
            }
            Err((why, told)) => self.give_up(event_loop, &why, &told),
        }
    }

    /// The keys that ask the zone for something and open no window: a report (`F9`), a stall
    /// (`B`, `N`), and a developer's two (`T`, and `F1` to `F4` for the pack's builds, which
    /// only a team's arena grants). What the zone answers is a toast (`on_report_result`,
    /// `on_stall_result`, `on_respec_result`); what was asked is in the log.
    pub(super) fn respec_hotkeys(&mut self) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(pack) = &o.pack else { return };
        let style = o
            .client
            .as_ref()
            .map_or(Style::default(), |c| c.sheet.kit.mode);
        // T asks to travel to the zone named on the command line; a scripted run asks by
        // itself, once, after `travel_after` seconds.
        let timed = self.opts.travel_after > 0.0
            && self.clock.started.elapsed().as_secs_f32() >= self.opts.travel_after;
        if (self.input.take(style, keys::Action::Travel) || timed)
            && let Some(target) = self.opts.travel_to.clone()
        {
            if timed {
                self.opts.travel_after = 0.0;
            }
            log::info!("travel to {target} requested");
            o.net.send_control(FromClient::Travel(target));
        }
        // F9 reports the player nearest the crosshair (ANTICHEAT.md 5): the zone keeps the
        // last half minute and the next ten seconds for a moderator.
        let mut nobody = false;
        if self.input.take(style, keys::Action::Report)
            && let Some(c) = &o.client
        {
            let eye = c.mover.eye();
            let view = view_dir(self.sim.yaw, self.sim.pitch);
            let t = c.render_tick(0.0);
            let aimed = c
                .others_at(t)
                .into_iter()
                .filter(|e| e.kind == EntityKind::Player)
                .filter(|e| matches!(o.kinds.get(&e.id), Some(BodyKind::Human) | None))
                .map(|e| (e.id, view.dot((e.pos - eye).normalize_or_zero())))
                .filter(|(_, facing)| *facing > 0.94)
                .max_by(|a, b| a.1.total_cmp(&b.1));
            match aimed {
                Some((target, _)) => o.net.send_control(FromClient::Report {
                    target,
                    reason: gm_net::control::ReportReason::Other,
                }),
                None => nobody = true,
            }
        }
        // B opens a stall on the market tile underfoot, N closes the own stall.
        if self.input.take(style, keys::Action::StallOpen) {
            o.net.send_control(FromClient::StallOpen);
        }
        if self.input.take(style, keys::Action::StallClose) {
            o.net.send_control(FromClient::StallClose);
        }
        // In the arena alone (a zone the journey has no stage in): one of the pack's builds, worn
        // at the next respawn there. Elsewhere a character's build is its own, and the keys do
        // nothing: the zone would only refuse them.
        let arena = !crate::cards::death::is_a_card(&pack.stages, &o.zone_name);
        for i in 0..4 {
            if self.input.take(style, keys::Action::Preset(i as u8 + 1))
                && arena
                && let Some(b) = pack.builds.get(i)
            {
                log::info!("respec {} requested", b.name);
                o.net
                    .send_control(FromClient::Respec(BuildChoice::Preset(b.name.clone())));
            }
        }
        if nobody {
            self.refused(w(W::SaidReportLookText));
        }
    }

    /// Network events, prediction ticks and the entity list for this frame, as named
    /// steps (CLIENT.md 2.1). Returns the camera `(position, yaw, pitch)`; `None` when the
    /// program is ending.
    pub(super) fn online_frame(
        &mut self,
        frame_dt: f32,
        event_loop: &ActiveEventLoop,
    ) -> Option<(Vec3, f32, f32)> {
        self.respec_hotkeys();
        let o = self.online.as_mut()?;
        // The camera's jolts of the frames before return; one made in this frame (a word as
        // it comes, a word shown, the own contact) is whole in this frame's camera, which
        // `own_view` turns at the frame's end (FEEL.md 3.6).
        o.impulse.step(frame_dt);
        o.polls = (o.polls.1, Instant::now());
        o.backlog.extend(o.net.poll());
        #[cfg(target_arch = "wasm32")]
        if let Err(cut) = self.await_zone_map(event_loop) {
            return self.cut(cut);
        }
        if let Err(cut) = self.zone_events(event_loop) {
            return self.cut(cut);
        }
        if self.take_travel() {
            return Some(self.here());
        }
        if !self.in_zone() {
            // (Nobody of the zone before is kept to dissolve in the next.)
            self.view.edge.clear();
            return Some(self.here());
        }
        if let Some(a) = &mut self.active {
            a.renderer.scenery.clear_things();
        }
        self.viewport_of_mode();
        self.face_as_placed();
        // The world about the body where the zone has placed it, before its ticks are
        // predicted (review RV5, finding 2: it was made in the draw's half, a tick late).
        if let (Some(land), Some(c)) = (
            &mut self.land,
            self.online.as_ref().and_then(|o| o.client.as_ref()),
        ) {
            land.hold_about(c.mover.mv.origin);
        }
        // In a browser the world about a body the zone placed far off is made behind the
        // frames: until it is, the body is neither predicted nor moved (no tick is sent, the
        // zone holds it still), the page says the game is loading, and after a while that
        // it is taking long (WORLD.md 8, "The land in a browser").
        #[cfg(target_arch = "wasm32")]
        if self.waits_for_land() {
            return Some(self.here());
        }
        self.keep_gates();
        let Some(predicted) = self.predict(frame_dt) else {
            return Some(self.here());
        };
        self.settle_doors();
        let seen = self.seen(frame_dt, &predicted);
        // The own bolts fly first: a word of a bolt's hit waits for the drawn bolt.
        self.own_bolts(predicted.dt);
        self.told(&seen);
        self.own_held(&predicted);
        self.script_target(&predicted, &seen);
        self.scene.falls_short = self.sight_falls_short(&seen);
        self.glide_bars(frame_dt, &seen);
        self.hud_views(&seen);
        self.others_in_sight(frame_dt, &predicted, &seen);
        self.hear(frame_dt, &predicted, &seen);
        self.stalls_in_sight(&seen);
        let own_anim = self.own_stance(&predicted, &seen);
        self.own_act(predicted.dt);
        self.own_launches(&predicted, &seen);
        self.own_areas(&predicted, &seen);
        self.own_carried(&predicted, &seen);
        self.marks(frame_dt, &predicted, &seen);
        self.thin_out(frame_dt, &seen);
        self.draw_doors(seen.at, seen.camera);
        #[cfg(not(target_arch = "wasm32"))]
        self.script_seen(&seen, own_anim);
        let own = self.own_view(frame_dt, &predicted, &seen, own_anim);
        Some(self.scene_view(own, &seen.others))
    }

    /// What a UI script reads of this frame (CLIENT.md 9.1, `script::stage::Game`): the
    /// ticks it was drawn at, the own body's drawn stance and statuses, every other body
    /// drawn (its stance at the render tick, its statuses, how far), the one in front (the
    /// target chosen, else the nearest within 30 degrees of the view and 2,000 units), and
    /// the own bolts in the air.
    #[cfg(not(target_arch = "wasm32"))]
    fn script_seen(&mut self, seen: &Seen, own_anim: u8) {
        use crate::script::stage::Body as Drawn;
        // Only a script reads it (its lines, and the table beside its bursts): without one
        // no frame pays for the bodies' names and their order.
        if self.screens.ui_script.is_none() {
            return;
        }
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let Some(c) = o.client.as_ref() else {
            return;
        };
        let mut others: Vec<Drawn> = seen
            .others
            .iter()
            .filter(|e| e.kind == EntityKind::Player)
            .map(|e| Drawn {
                id: e.id,
                name: name_of(o, e.id),
                stance: e.anim,
                statuses: e.status,
                distance: (e.pos - seen.centre).length(),
                yaw: {
                    let to = e.pos - seen.centre;
                    to.y.atan2(to.x).to_degrees()
                },
                at: e.pos,
            })
            .collect();
        others.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        let ahead = gm_core::sim::view_dir(self.sim.yaw, 0.0);
        let chosen = match c.sheet.kit.mode {
            gm_core::vocab::Mode::Rpg => self.rpg.target,
            // (The action style's lock, MODES.md 16.)
            gm_core::vocab::Mode::Action => self.view.lock.on,
            gm_core::vocab::Mode::Fps => None,
        };
        let front = chosen.or_else(|| {
            seen.others
                .iter()
                .filter(|e| e.kind == EntityKind::Player && e.alive())
                .filter(|e| {
                    let to = (e.pos - seen.centre).truncate();
                    to.length() <= 2000.0
                        && to
                            .normalize_or_zero()
                            .dot(ahead.truncate().normalize_or_zero())
                            >= 30f32.to_radians().cos()
                })
                .min_by(|a, b| {
                    (a.pos - seen.centre)
                        .length_squared()
                        .total_cmp(&(b.pos - seen.centre).length_squared())
                })
                .map(|e| e.id)
        });
        // The thing of the map a script walks to: the nearest of its class.
        let sought = self.screens.ui_script.as_ref().and_then(|script| {
            let (class, key) = script.seeks()?;
            let way = |e: &gm_bsp::Entity| Some((e.origin()? - seen.centre).truncate());
            let things = self.bsp.entities.iter();
            things
                .filter(|e| e.classname() == class && (key.is_none() || e.get("key") == key))
                .filter_map(way)
                .min_by(|a, b| a.length().total_cmp(&b.length()))
                .map(|to| (to.y.atan2(to.x).to_degrees(), to.length()))
        });
        self.scene.script_seen = crate::script::stage::Game {
            sought,
            // The tick the bodies were drawn at, with its part of a tick: where between two
            // samples the frame was drawn (CLIENT.md 9.1; review RA1, R3).
            render_tick: Some(seen.at),
            predicted_tick: Some(c.tick),
            own: Some(Drawn {
                id: c.my_id,
                name: name_of(o, c.my_id),
                stance: own_anim,
                statuses: c.mover.statuses.mask(),
                distance: 0.0,
                yaw: self.sim.yaw,
                at: c.mover.mv.origin,
            }),
            others,
            front,
            bolts: self.scene.effects.bolts_drawn() as u32,
            reads: self.scene.script_seen.reads,
            window: self
                .active
                .as_ref()
                .map_or((0, 0), |a| (a.config.width, a.config.height)),
            at: Some(c.mover.mv.origin),
            pitch: self.sim.pitch,
        };
    }

    /// Whether the own body stands in the zone being played: its first snapshot is here and
    /// so is the zone's map. Until then no frame is sent: the zone turns the body by the
    /// frames, and one sent early would lose the way it was placed (CLIENT.md 4.4).
    pub(super) fn in_zone(&self) -> bool {
        if self.world.pending_land.is_some() {
            return false;
        }
        self.world.pending_map.is_none()
            && self
                .online
                .as_ref()
                .and_then(|o| o.client.as_ref())
                .is_some_and(ClientState::synced)
    }

    /// The zone put the own body somewhere (an entry, a respawn): the view starts the way
    /// the body faces, and the body is drawn there and facing so from this frame on.
    fn face_as_placed(&mut self) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(c) = o.client.as_mut() else { return };
        let Some(yaw) = c.take_placed_yaw() else {
            return;
        };
        o.prev_origin = c.mover.mv.origin;
        o.curr_origin = c.mover.mv.origin;
        (self.sim.yaw, self.sim.pitch) = first_look(c.sheet.kit.mode, yaw, self.sim.pitch);
        self.view.facings.insert(OWN, Facing::placed(yaw));
        self.sound.placed();
        log::info!("placed facing {yaw:.0}");
        #[cfg(target_arch = "wasm32")]
        {
            self.web.land_placed = true;
        }
    }

    /// Whether the own body waits for the world about it (a browser's arrival on land), and
    /// what the page is told meanwhile; the camera stands where the body was placed. Only
    /// after the zone placed it (an arrival, a respawn, a put further than `JUMP`), never
    /// while it walks, and no longer than `LONG_SECS`: then it plays on what is held, and the
    /// page's line stays up while a tile near it keeps failing (review RV11, finding 3).
    #[cfg(target_arch = "wasm32")]
    fn waits_for_land(&mut self) -> bool {
        /// After this long the body plays on what is held (the zone lets a client stay
        /// without a tick for two minutes, `FIRST_INPUT_SECS`).
        const LONG_SECS: f32 = 30.0;
        /// A body that moved further than this between two frames was put down by the zone.
        const JUMP: f32 = crate::land::stream::ARRIVAL / 4.0;
        let at = self
            .online
            .as_ref()
            .and_then(|o| o.client.as_ref())
            .map(|c| c.mover.mv.origin);
        let jumped = at
            .zip(self.web.land_at)
            .is_some_and(|(a, b)| a.distance(b) > JUMP);
        self.web.land_at = at;
        if std::mem::take(&mut self.web.land_placed) || jumped {
            self.web.land_wait.get_or_insert_with(|| {
                log::info!("the zone placed the body: it waits for the world about it");
                Instant::now()
            });
        }
        let Some(since) = self.web.land_wait else {
            return false;
        };
        let held = match (&self.land, at) {
            (Some(land), Some(at)) => land.holds_about(at),
            _ => true,
        };
        let secs = since.elapsed().as_secs_f32();
        // (The page's line is the land's to say: `Land::wait`.)
        if held || secs > LONG_SECS {
            self.web.land_wait = None;
            match held {
                true => log::info!("the world about the placed body is made after {secs:.1} s"),
                false => log::warn!(
                    "the world about the placed body is not made in {secs:.0} s: it plays on what is held"
                ),
            }
            if let Some(land) = &mut self.land {
                land.wait(None);
            }
            return false;
        }
        if let Some(land) = &mut self.land {
            land.wait(Some(false));
        }
        if let Some(at) = at {
            self.sim.curr.origin = at;
            self.sim.prev = self.sim.curr;
        }
        true
    }

    /// The camera where the local walk left it: what a frame between zones shows.
    fn here(&self) -> (Vec3, f32, f32) {
        (self.sim.eye(), self.sim.yaw, self.sim.pitch)
    }

    /// What a cut step leaves the frame with.
    fn cut(&self, cut: Cut) -> Option<(Vec3, f32, f32)> {
        match cut {
            Cut::Here => Some(self.here()),
            Cut::End => None,
        }
    }

    /// The camera is the character's mode's (MODES.md 2).
    fn viewport_of_mode(&mut self) {
        if let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) {
            let seen = self.scene_seen();
            self.view.viewport = if c.sheet.kit.mode.third_person() || seen {
                Viewport::Third
            } else {
                Viewport::First
            };
        }
    }

    /// The zone's map is still being fetched (a browser): what the zone sent after its
    /// `Welcome` waits, except snapshots, which would be stale by then anyway.
    #[cfg(target_arch = "wasm32")]
    fn await_zone_map(&mut self, event_loop: &ActiveEventLoop) -> Result<(), Cut> {
        let Some(o) = self.online.as_mut() else {
            return Ok(());
        };
        let Some(wanted) = o.awaiting_map else {
            return Ok(());
        };
        // The zone hung up meanwhile: say so now, not after a map nobody needs.
        let ended = o.backlog.iter().find_map(|e| match e {
            NetEvent::Disconnected(ended) => Some(ended.clone()),
            _ => None,
        });
        if let Some(ended) = ended {
            return Err(self.zone_gone(&ended, event_loop));
        }
        let fetched = self.web.pending_fetch.borrow_mut().take();
        match fetched {
            None => {
                // A zone's land waits for the body's place, which the first snapshot
                // gives (a whole one: no baseline), at most `PLACE_SECS`; then it is opened
                // about it, so that the tiles fetched first are the body's and the body
                // waits once (review RV10: it was opened about the land's first spawn, and
                // the body stood twice as long, solid and hurt, before its first tick).
                const PLACE_SECS: f32 = 2.0;
                // After this long the page says the land is taking long (review RV10,
                // finding 5: two minutes of "Loading", then the zone's kick).
                const LONG_SECS: f32 = 30.0;
                if let Some(want) = self.web.land_wanted.as_mut().filter(|w| w.opened) {
                    if !want.told && want.since.elapsed().as_secs_f32() > LONG_SECS {
                        want.told = true;
                        log::warn!("the zone's land is not opened in {LONG_SECS} s");
                        crate::web::tell_page("status", w(W::UiWebLandComing));
                    }
                } else if let Some(want) = &self.web.land_wanted {
                    let own = o.welcome.map(|(entity, _)| entity);
                    let placed = o.backlog.iter().find_map(|e| match (e, own) {
                        (NetEvent::Snapshot(bytes), Some(own)) => {
                            gm_net::snapshot::Snapshot::decode(bytes, |_| None)
                                .ok()
                                .and_then(|s| s.find(own).map(|e| e.pos))
                        }
                        _ => None,
                    });
                    if placed.is_some() || want.since.elapsed().as_secs_f32() > PLACE_SECS {
                        let (name, hash, no_map) =
                            (want.name.clone(), want.hash, want.no_map.clone());
                        let at = placed.map(|p| {
                            [p[0] as f32 / 4.0, p[1] as f32 / 4.0, p[2] as f32 / 4.0, 0.0]
                        });
                        match at {
                            Some(a) => log::info!(
                                "the zone's land {name} opened about the body, {:.0},{:.0}",
                                a[0],
                                a[1]
                            ),
                            None => {
                                log::info!("the zone's land {name} opened about its first spawn")
                            }
                        }
                        let mut land_opts = crate::land::LandOpts::of(&self.opts);
                        land_opts.start = at;
                        let cpu = self
                            .active
                            .as_ref()
                            .is_some_and(|a| a.gpu.info.device_type == wgpu::DeviceType::Cpu);
                        let slot = self.web.pending_fetch.clone();
                        wasm_bindgen_futures::spawn_local(async move {
                            let opened = crate::land::Land::open_fetched(
                                &name,
                                Some(hash),
                                &land_opts,
                                cpu,
                                false,
                            )
                            .await;
                            *slot.borrow_mut() = Some(match opened {
                                Ok(land) => Ok(ZoneWorld::Land(Box::new(land))),
                                Err(e) => Err(format!("{no_map}; as a land: {e}")),
                            });
                        });
                        if let Some(want) = &mut self.web.land_wanted {
                            want.opened = true;
                        }
                    }
                }
                if let Some(o) = self.online.as_mut() {
                    o.backlog.retain(|e| !matches!(e, NetEvent::Snapshot(_)));
                }
                Err(Cut::Here)
            }
            Some(Ok(world @ (ZoneWorld::NoMap(..) | ZoneWorld::OtherMap(_)))) => {
                let (name, no_map, stale_map) = match world {
                    ZoneWorld::NoMap(name, no_map) => (name, no_map, false),
                    ZoneWorld::OtherMap(name) => (name, OTHER_BUILD.to_string(), true),
                    _ => unreachable!("the arm's two"),
                };
                self.web.land_wanted = Some(LandWanted {
                    name,
                    hash: wanted,
                    no_map,
                    stale_map,
                    since: Instant::now(),
                    opened: false,
                    told: false,
                });
                Err(Cut::Here)
            }
            Some(Ok(ZoneWorld::Map(map, hash))) if hash == wanted => {
                let map = *map;
                self.web.land_wanted = None;
                o.awaiting_map = None;
                o.map_hash = hash;
                crate::marks::mark("zone_map");
                crate::web::tell_page("status", "");
                self.world.pending_map = Some((map, hash));
                // The world is replaced at the start of the next frame.
                Err(Cut::Here)
            }
            // The land the zone runs on (WORLD.md 8): taken as a native client takes its
            // land at a welcome, at the start of the next frame (`switch_land`).
            Some(Ok(ZoneWorld::Land(land))) if land.hash == wanted => {
                self.web.land_wanted = None;
                o.awaiting_map = None;
                o.map_hash = land.hash;
                crate::marks::mark("zone_map");
                crate::web::tell_page("status", "");
                self.world.pending_land = Some(*land);
                Err(Cut::Here)
            }
            Some(result) => {
                let stale = self.web.land_wanted.take().is_some_and(|w| w.stale_map);
                let (why, told) = match result {
                    // Another build's map of the name and no land of it: the page is old.
                    Err(e) if stale => (e, crate::front::OLD_COPY),
                    Err(e) => (e, W::UiWebDownloadFailed),
                    Ok(_) => (OTHER_BUILD.into(), crate::front::OLD_COPY),
                };
                Err(self.zone_over(&why, w(told), event_loop))
            }
        }
    }

    /// Everything the zone sent since the last frame, in order.
    fn zone_events(&mut self, event_loop: &ActiveEventLoop) -> Result<(), Cut> {
        while let Some(ev) = self.online.as_mut().and_then(|o| o.backlog.pop_front()) {
            match ev {
                NetEvent::Welcome {
                    entity,
                    hz,
                    map,
                    map_hash,
                } => self.on_welcome(entity, hz, map, map_hash, event_loop)?,
                NetEvent::Snapshot(bytes) => self.on_snapshot(&bytes),
                NetEvent::Control(msg) => self.on_zone_message(msg),
                NetEvent::Disconnected(ended) => return Err(self.zone_gone(&ended, event_loop)),
            }
        }
        Ok(())
    }

    /// The connection to the zone ended by itself, or the zone ended it.
    fn zone_gone(&mut self, ended: &Ended, event_loop: &ActiveEventLoop) -> Cut {
        let entered = self.online.as_ref().is_some_and(|o| o.welcome.is_some());
        let why = format!("the zone's connection ended: {}", ended.why());
        // (A page started straight into a zone has no characters to go back to, and says
        // its own sentence of a line that was lost.)
        let told = match ended {
            Ended::Lost(_) if cfg!(target_arch = "wasm32") && !self.returns_to_screens() => {
                w(W::UiWebDisconnected)
            }
            // A zone that put the body out for no tick while its page still loaded the land
            // (review RV10, finding 5) is told as a load that did not finish, which a reload
            // may cure, not as a player away too long; any other sentence is the zone's
            // (review RV11, finding 8: "taken elsewhere" read "Reload the page").
            #[cfg(target_arch = "wasm32")]
            Ended::Said(said)
                if said == w(W::SaidKickedIdleText)
                    && (self.web.land_wanted.is_some() || self.web.land_wait.is_some()) =>
            {
                w(W::UiWebDownloadFailed)
            }
            ended => ended.told(entered),
        };
        #[cfg(target_arch = "wasm32")]
        {
            self.web.land_wanted = None;
            self.web.land_wait = None;
        }
        self.zone_over(&why, told, event_loop)
    }

    /// The zone cannot be played, or not any more: `why` is the log's, `told` a player's.
    /// Whoever sits here is taken back to the characters and reads it there; a run nobody
    /// sits at ends (in a browser, the page says it).
    fn zone_over(&mut self, why: &str, told: &str, event_loop: &ActiveEventLoop) -> Cut {
        if self.returns_to_screens() {
            log::info!("{why}");
            self.session.zone_ended = Some(told.to_string());
            return Cut::Here;
        }
        self.give_up(event_loop, why, told);
        Cut::End
    }

    /// The zone took the character: its tick rate, its map (loaded or fetched when it is
    /// another than the one here), its air.
    fn on_welcome(
        &mut self,
        entity: u32,
        hz: u16,
        map: String,
        map_hash: u64,
        event_loop: &ActiveEventLoop,
    ) -> Result<(), Cut> {
        let Some(o) = self.online.as_mut() else {
            return Ok(());
        };
        o.rate = TickRate::new(hz as u32);
        o.welcome = Some((entity, hz));
        o.hud = std::mem::take(&mut o.hud).in_another_zone();
        self.screens.notices.in_another_zone();
        self.doors.forget();
        log::info!("joined as entity {entity} on {map} at {hz} Hz");
        // The air of the map, and nothing read from the last zone's frame. A map already
        // loaded says its own air now; another map says it as it is switched to
        // (`switch_map`).
        self.sound.quiet();
        self.sound.set_rate(o.rate.dt());
        self.sound.air(&map);
        // Its music (MUSIC.md 11): what the loaded map says; another map says it as it is
        // switched to (`switch_map`).
        let same = map_hash == o.map_hash;
        self.sound.music.zone(&map, same.then_some(&self.bsp));
        if same {
            self.sound.air.place_map(&self.bsp);
        }
        #[cfg(target_arch = "wasm32")]
        crate::web::tell_page("status", "");
        // The name becomes a file name or a URL: a zone does not choose paths.
        if !valid_map_name(&map) {
            let why = format!("the zone named a map this client will not load: {map:?}");
            return Err(self.zone_over(&why, w(crate::front::OLD_COPY), event_loop));
        }
        // Under a hub the place is called by its map's name from here on (`zone_name`).
        if !o.zone_name.is_empty() && o.zone_name != map {
            o.zone_name.clone_from(&map);
        }
        if map_hash == o.map_hash {
            return Ok(());
        }
        // Another map: load it (a zone change through the hub lands here).
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = self.opts.maps_dir.join(format!("{map}.bsp"));
            let loaded = std::fs::read(&path)
                .ok()
                .filter(|bytes| fnv1a64(bytes) == map_hash)
                .and_then(|_| Bsp::load(&path).ok());
            match loaded {
                Some(bsp) => {
                    log::info!("zone runs map {map}; loading {}", path.display());
                    self.world.pending_map = Some((bsp, map_hash));
                    o.map_hash = map_hash;
                    Ok(())
                }
                None => match crate::land::Land::named(&self.opts.lands_dir, &map) {
                    // A land of that name (WORLD.md 8): the zone runs on it, if it is the
                    // zone's. It is opened here, before the zone's first frame, and held
                    // about the body once the zone places it.
                    Some(dir) => {
                        let cpu = self.active.as_ref().map_or(self.opts.software, |a| {
                            a.gpu.info.device_type == wgpu::DeviceType::Cpu
                        });
                        match crate::land::Land::open_zone(&dir, map_hash, &self.opts, cpu) {
                            Ok(land) => {
                                log::info!("zone runs the land {map}; opened {}", dir.display());
                                self.world.pending_land = Some(land);
                                o.map_hash = map_hash;
                                Ok(())
                            }
                            Err(e) => {
                                let why = format!("zone runs the land {map}: {e}");
                                Err(self.zone_over(&why, w(crate::front::OLD_COPY), event_loop))
                            }
                        }
                    }
                    None => {
                        let why = format!(
                            "zone runs map {map} with hash {map_hash:016x}; ours is {:016x}, {} does not match (wrong map build) and {} holds no land of that name",
                            o.map_hash,
                            path.display(),
                            self.opts.lands_dir.display()
                        );
                        Err(self.zone_over(&why, w(crate::front::OLD_COPY), event_loop))
                    }
                },
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            log::info!("zone runs map {map}; fetching it (or the land of that name)");
            crate::marks::mark("welcome");
            // On the way in from the characters the screen says so itself, with its way back
            // ("Entering the Town...", Cancel): the page's line would lie over it.
            let entering = self.screens.front_up
                && matches!(&self.screens.front, Some(f) if f.screen == crate::front::Screen::Entering);
            if !entering {
                crate::web::tell_page("status", w(W::UiWebLoading));
            }
            o.awaiting_map = Some(map_hash);
            let (slot, assets) = (self.web.pending_fetch.clone(), self.opts.assets.clone());
            wasm_bindgen_futures::spawn_local(async move {
                // A map of that name, else the land (WORLD.md 8: a zone on land names its
                // land's directory), opened about the body once its place is known
                // (`await_zone_map`), checked against the zone's hash either way.
                let fetched = match fetch_map(&assets, &map, Some(map_hash)).await {
                    Ok((bsp, hash)) if hash == map_hash => Ok(ZoneWorld::Map(Box::new(bsp), hash)),
                    Ok(_) => Ok(ZoneWorld::OtherMap(map)),
                    Err(no_map) => Ok(ZoneWorld::NoMap(map, no_map)),
                };
                *slot.borrow_mut() = Some(fetched);
            });
            Err(Cut::Here)
        }
    }

    /// A snapshot of the zone's: the prediction reconciles with it.
    fn on_snapshot(&mut self, bytes: &[u8]) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        if let Some(c) = &mut o.client {
            // (The map, or the land in its place: the prediction puts the doors in itself.)
            match c.on_snapshot(ground!(self), bytes) {
                Ok(()) => {
                    o.last_snapshot = Instant::now();
                    if c.newest_tick != o.newest_came.0 {
                        o.newest_came = (c.newest_tick, o.polls.1);
                    }
                    crate::trace::came(c.snapshots().back());
                }
                Err(e) => log::debug!("snapshot dropped: {e}"),
            }
        }
    }

    /// A message of the zone's on the control stream, by what it is about.
    fn on_zone_message(&mut self, msg: FromZone) {
        self.lessons_heard(&msg);
        self.order_heard(&msg);
        match msg {
            FromZone::Content {
                pack,
                own,
                team,
                props,
                worn,
            } => self.on_content(pack, own, team, props, worn),
            #[cfg(not(target_arch = "wasm32"))]
            FromZone::Gm(news) => self.on_gm_news(news),
            // A browser has no game master's page (GM.md 4) and says nothing of one.
            #[cfg(target_arch = "wasm32")]
            FromZone::Gm(_) => {}
            FromZone::BuildApplied(build) => self.on_build_applied(build),
            FromZone::Worn(worn) => self.on_worn(worn),
            FromZone::RespecResult(result) => self.on_respec_result(result),
            FromZone::TravelTicket {
                zone,
                addr,
                cert_der,
                token,
                web,
            } => self.on_travel_ticket(zone, addr, cert_der, token, web),
            // Said in the card that asked for the travel, when one did (CLIENT.md 4.7);
            // else (at a door) in a toast.
            FromZone::TravelRefused(reason) => {
                if !self.travel_refused(&reason) {
                    self.refused(&reason);
                }
            }
            FromZone::Roster(players) => self.on_roster(players),
            FromZone::PlayerInfo {
                id,
                name,
                team,
                model,
                kind,
                look,
                body,
            } => self.on_player_info(id, name, team, model, kind, look, body),
            FromZone::Look { id, look } => {
                if let Some(o) = self.online.as_mut() {
                    o.looks.insert(id, look);
                }
            }
            FromZone::Squad(entries) => {
                if let Some(o) = self.online.as_mut() {
                    if let Some(c) = &mut o.client {
                        c.set_squad(entries.iter().map(|e| e.id));
                    }
                    o.squad = entries;
                }
            }
            FromZone::OrderRefused(why) => self.refused(&why),
            FromZone::Encounter { name, state } => self.on_encounter(name, state),
            // The bar's cell lit, then the banner or the card's word of it.
            FromZone::Unlocked {
                stage,
                cell,
                ability,
            } => {
                self.hud_unlocked(cell);
                let now = self.clock.started.elapsed().as_secs_f32();
                self.sound.music.sting(crate::sound::music::UNLOCK, now);
                self.on_unlocked(&stage, cell, ability)
            }
            FromZone::Part(part) => self.hud_part(part),
            FromZone::Teaches { by, lesson } => self.hud_lesson(by, lesson),
            FromZone::TrialResult(result) => self.on_trial_result(result),
            FromZone::Returning(news) => self.on_returning(news),
            FromZone::Loot {
                encounter,
                items,
                coin,
            } => self.on_loot(encounter, items, coin),
            FromZone::Trial {
                key,
                name,
                passed,
                detail,
                ..
            } => {
                if passed {
                    let now = self.clock.started.elapsed().as_secs_f32();
                    self.sound.music.sting(crate::sound::music::TRIAL, now);
                }
                self.on_trial(&key, &name, passed, &detail)
            }
            FromZone::Death(death) => self.on_death(death),
            FromZone::Rite(answer) => self.on_rite(answer),
            FromZone::Bound { form } => self.on_bound(form),
            FromZone::Rack(answer) => self.on_rack(answer),
            FromZone::Practice(answer) => self.on_practice(answer),
            FromZone::RiteLate => self.on_rite_late(),
            FromZone::ModelRevoked(id) => self.on_model_revoked(id),
            // What the HUD does with it (what the world shows of it: `keep_gates`).
            FromZone::Journey(journey) => {
                self.on_journey_step(&journey);
                self.hud_journey(journey)
            }
            FromZone::Stalls(stalls) => {
                if let Some(o) = self.online.as_mut() {
                    o.stalls = stalls;
                }
            }
            FromZone::StallOpened(stall) => self.on_stall_opened(stall),
            FromZone::StallClosed(id) => {
                if let Some(o) = self.online.as_mut() {
                    o.stalls.retain(|s| s.id != id);
                }
            }
            FromZone::StallResult(result) => self.on_stall_result(result),
            FromZone::BuyResult { listing, result } => self.on_buy_result(listing, result),
            FromZone::SmithResult { material, result } => self.on_smith_result(material, result),
            FromZone::ForgeResult(result) => self.on_forge_result(result),
            FromZone::WearResult { item, result } => self.on_wear_result(item, result),
            FromZone::PlayerLeft(id) => {
                if let Some(o) = self.online.as_mut() {
                    o.names.remove(&id);
                    o.kinds.remove(&id);
                }
            }
            FromZone::Party(names) => self.on_party(names),
            FromZone::Invited { from } => self.on_invited(from),
            FromZone::Heard {
                channel,
                from,
                text,
            } => self.on_heard(channel, from, text),
            FromZone::TradeAsked { from } => self.on_trade_asked(from),
            FromZone::TradeOpened { trade, with } => self.on_trade_opened(trade, with),
            FromZone::Hit {
                attacker,
                target,
                amount,
                absorbed,
                at,
                matchup,
                ability,
            } => self.on_hit((attacker, target), (amount, absorbed), at, matchup, ability),
            // (The own body's healing is its own health's to say.)
            FromZone::Healed {
                source,
                target,
                amount,
            } => {
                self.tally_healed(source, amount as u32);
                if let Some(o) = self.online.as_mut()
                    && let Some(c) = o.client.as_ref()
                    && target != c.my_id
                {
                    let stamp = stamp_of(o.newest_came, c.newest_tick, o.polls, o.rate.dt());
                    o.told.push(crate::fx::Word {
                        stamp,
                        by: source,
                        said: crate::fx::Said::Healed {
                            on: target,
                            amount: amount as u32,
                        },
                    });
                }
            }
            // The other moments have no look or sound of their own yet (FEEL.md 9).
            FromZone::Moment {
                kind: gm_net::control::MomentKind::Parried,
                other,
            } => {
                if let Some(o) = self.online.as_mut()
                    && let Some(c) = o.client.as_ref()
                {
                    let stamp = stamp_of(o.newest_came, c.newest_tick, o.polls, o.rate.dt());
                    let word = crate::fx::Word {
                        stamp,
                        by: other,
                        said: crate::fx::Said::Parried,
                    };
                    o.told.push(word);
                    self.own_struck(&word);
                }
            }
            FromZone::Impact { at, normal } => {
                self.scene
                    .effects
                    .impact(Vec3::from_array(at), Vec3::from_array(normal));
            }
            FromZone::Killed { victim, killer } => self.on_killed(victim, killer),
            FromZone::ReportResult(result) => self.on_report_result(result),
            FromZone::ChatFrom { from, text } => self.on_chat_from(from, text),
            // A scene the zone plays with the own body in its cast (docs/SCENES.md 6).
            FromZone::Scene(start) => self.scene_begins(start),
            FromZone::SceneEnd { id, why } => self.scene_over(id, why),
            FromZone::Fixtures(all) => self.on_fixtures(all),
            FromZone::Fixture { index, now } => self.on_fixture(index, now),
            FromZone::Closing(ms) => self.on_closing(ms),
            // (Not printed: the words for every message of the zone's would be
            // carried by every browser for this one line.)
            _ => log::debug!("a message of the zone's this client has no use for"),
        }
    }

    /// What the character's journey, as the zone last said it (START.md 5), shows of the
    /// world (LOOK.md 16: a prop's `when`), before the frame's ticks are predicted: the
    /// arena asks for the rite, so its gate stands open to the bound and chained to
    /// everybody else; a land's gates (docs/WORLD.md, "A gate that opens by the journey")
    /// stand open or shut by their leaves' `when`, the bars of the shut ones are walls to
    /// the own body's prediction as to the zone's mover, and within reach of one its
    /// sentence is the tracker's.
    fn keep_gates(&mut self) {
        // The trials and questions on the journey, or none (offline, or before the zone has
        // said it): a cloister's letter is lit for its character alone (START.md 5).
        let passed = (self.online.as_ref())
            .and_then(|o| o.hud.journey.as_ref())
            .map_or(&[][..], |j| j.passed.as_slice());
        if let Some(a) = &mut self.active
            && a.renderer.scenery.passed != passed
        {
            a.renderer.scenery.passed = passed.to_vec();
        }
        let gates = self.land.as_ref().map_or(&[][..], |l| l.world.gates());
        let Some(o) = &mut self.online else {
            return;
        };
        let (Some(j), Some(c)) = (&o.hud.journey, &mut o.client) else {
            return;
        };
        let shut = |g: &&gm_land::gate::Gate| g.shut_to(&j.passed, j.bound);
        let own = c.mover.aabb();
        let near = gates
            .iter()
            .filter(shut)
            .find(|g| own.gap(&g.bar) < NPC_REACH);
        let said = near.and_then(|g| gate_said(&g.key));
        c.set_wards(gates.iter().filter(shut).map(|g| g.bar).collect());
        let mut open: Vec<String> = (gates.iter().filter(|g| !shut(g)))
            .map(|g| g.key.clone())
            .collect();
        if j.bound {
            open.push("arena".into());
        }
        o.hud.gate = said;
        if let Some(a) = &mut self.active {
            a.renderer.scenery.open = open;
        }
    }

    /// A line of the game's in the toast lane (CLIENT.md 4.7), by what it is about: the
    /// table's sentence or a server's own, its key caps filled for the hands that play.
    pub(super) fn toast(&mut self, id: &str, tone: Tone, text: impl AsRef<str>) {
        let text = self.keyed(text.as_ref());
        log::info!("{text}");
        self.screens.notices.toast(id, tone, text);
    }

    pub(super) fn toast_here(&mut self, id: &str, tone: Tone, text: impl AsRef<str>) {
        let text = self.keyed(text.as_ref());
        log::info!("{text}");
        self.screens.notices.toast_here(id, tone, text);
    }

    /// A sentence with its `{k.action}` key caps filled for the style played, on what
    /// the hands are on.
    fn keyed(&self, text: &str) -> String {
        let platform = if self.pointer.fingers.seen {
            Platform::Touch
        } else {
            self.input.platform()
        };
        crate::words::caps(text, self.style(), platform)
    }

    /// A refusal in a sentence, a server's own as it comes, as a toast: the same one again
    /// is counted on its line, another has a line of its own.
    pub(super) fn refused(&mut self, why: &str) {
        self.toast_here(why, Tone::Bad, why);
    }

    /// Everyone in the zone, as the zone lists them at the start.
    fn on_roster(&mut self, players: Vec<gm_net::control::PlayerEntry>) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        o.names.clear();
        o.bodies.clear();
        o.kinds.clear();
        o.looks.clear();
        for p in players {
            o.kinds.insert(p.id, p.kind);
            o.names.insert(p.id, (p.name, p.team, p.model));
            if let Some(body) = p.body {
                o.bodies.insert(p.id, body);
            }
            o.looks.insert(p.id, p.look);
        }
        o.tell_unhurt();
    }

    /// Somebody came in, or changed.
    #[allow(clippy::too_many_arguments)]
    fn on_player_info(
        &mut self,
        id: u32,
        name: String,
        team: u8,
        model: Option<ModelId>,
        kind: BodyKind,
        look: Look,
        body: Option<u16>,
    ) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        o.kinds.insert(id, kind);
        o.tell_unhurt();
        o.names.insert(id, (name, team, model));
        match body {
            Some(body) => o.bodies.insert(id, body),
            None => o.bodies.remove(&id),
        };
        o.looks.insert(id, look);
    }

    /// What an encounter did is not news for a player (START.md 13: no "yard: engaged"):
    /// the log has it, and nothing is drawn.
    fn on_encounter(&mut self, name: String, state: EncounterState) {
        log::info!("encounter {name}: {state:?}");
        self.fight_told(&name, state);
    }

    /// What a fight gave, in one line (the words table's; the trial's card will say more).
    fn on_loot(&mut self, encounter: String, items: Vec<String>, coin: u32) {
        let names: Vec<String> = items
            .iter()
            .map(|key| match find("material", key, "name") {
                Some(name) => name.to_string(),
                None => crate::words::item_name(key),
            })
            .collect();
        let list = names.join(", ");
        let silver = coin;
        let coin = gm_words::num::coin(coin.into());
        let text = match (items.is_empty(), coin.is_empty()) {
            (true, true) => return,
            (true, false) => say(W::LootCoinOnly, &[("coin", coin.as_str().into())]),
            (false, true) => say(W::LootLine, &[("list", list.as_str().into())]),
            (false, false) => say(
                W::LootLineCoin,
                &[
                    ("list", list.as_str().into()),
                    ("coin", coin.as_str().into()),
                ],
            ),
        };
        // (Its picture is the inventory's own: a material's, or a thing's.)
        let manifest = self.content.manifest.as_ref();
        let picture = |key: &String| {
            let material = |m: &gm_model::manifest::Manifest| m.material(key)?.icon.clone();
            let thing = |m: &gm_model::manifest::Manifest| m.template(key)?.icon.clone();
            manifest.and_then(|m| material(m).or_else(|| thing(m)))
        };
        let dropped = crate::cards::pay::Dropped {
            list: text.clone(),
            things: names.into_iter().zip(items.iter().map(picture)).collect(),
            coin: silver,
        };
        self.fight_gave(&encounter, dropped);
        self.toast(&format!("loot.{encounter}"), Tone::Good, text);
    }

    /// The hub revoked a model: nobody wears it from here on, and the renderer lets it
    /// go at the next frame.
    fn on_model_revoked(&mut self, id: ModelId) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        for entry in o.names.values_mut() {
            if entry.2 == Some(id) {
                entry.2 = None;
            }
        }
        for stall in &mut o.stalls {
            if stall.model == Some(id) {
                stall.model = None;
            }
        }
        self.scene.revoked.push(id);
    }

    fn on_stall_opened(&mut self, stall: StallEntry) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        log::info!("{} opened a stall", stall.owner);
        o.stall_opened |= stall.owner == self.opts.name;
        o.stalls.retain(|s| s.id != stall.id);
        o.stalls.push(stall);
    }

    /// The zone's answer to a stall opened or closed (`B`, `N`). It does not say which it
    /// answers; a stall that was opened was told of just before (`FromZone::StallOpened`).
    fn on_stall_result(&mut self, result: Result<(), String>) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let opened = std::mem::take(&mut o.stall_opened);
        match result {
            Ok(()) if opened => self.toast("stall.open", Tone::Good, w(W::SaidStallOpenedText)),
            Ok(()) => self.toast("stall.closed", Tone::Good, w(W::SaidStallTakenDownText)),
            Err(why) => self.refused(&why),
        }
    }

    fn on_report_result(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => self.toast("report", Tone::Good, w(W::SaidReportSentText)),
            Err(why) => self.refused(&why),
        }
    }

    /// The zone's content: the pack, the own build and the props a `Look` indexes; the
    /// client state is built from it, or tuned under the zone (GM.md 3).
    fn on_content(
        &mut self,
        pack: ContentPack,
        own: gm_core::build::Build,
        team: u8,
        props: Vec<String>,
        worn: gm_core::build::Worn,
    ) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some((entity, _)) = o.welcome else {
            log::error!("content before welcome");
            return;
        };
        o.team = team;
        o.props = props;
        o.worn = worn;
        o.build_name = o.build_name_of(&pack, &own);
        match &mut o.client {
            // Content tuned under the zone (GM.md 3): the same body on the new numbers;
            // the prediction goes on.
            Some(c) => {
                log::info!("content tuned: {} abilities", pack.abilities.len());
                c.set_sheet(Sheet::wearing(own, o.worn.clone(), &pack, team));
                o.gm_note = w(W::UiGmRetuned).into();
            }
            None => {
                log::info!(
                    "content: {} abilities, {} presets; playing {} on team {team}",
                    pack.abilities.len(),
                    pack.builds.len(),
                    o.build_name
                );
                let mut client = ClientState::new(
                    entity,
                    o.rate,
                    Sheet::wearing(own, o.worn.clone(), &pack, team),
                );
                // (The squad may have been told before the content.)
                client.set_squad(o.squad.iter().map(|e| e.id));
                o.client = Some(client);
            }
        }
        // A zone that plays the first stage's map is where the journey began.
        if (pack.stages.first()).is_some_and(|s| s.zone == o.zone_name) && !o.zone_id.is_empty() {
            o.home = Some(o.zone_id.clone());
        }
        o.pack = Some(pack);
        o.tell_unhurt();
        o.bar_wanted = true;
        // What each of the pack's abilities sounds like (SOUND.md 2.1): the bundle's sets.
        self.sound
            .know(self.content.manifest.as_ref(), o.pack.as_ref());
        // And what each draws (LOOK.md 13.14): the bundle's recipes.
        self.scene
            .effects
            .know(self.content.manifest.as_ref(), o.pack.as_ref());
        self.scene.effects.paced(o.rate);
        self.keep_fixtures();
    }

    /// What the zone says to its game master (GM.md).
    #[cfg(not(target_arch = "wasm32"))]
    fn on_gm_news(&mut self, news: GmNews) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        match news {
            GmNews::Granted => {
                o.gm = true;
                self.toast("gm", Tone::Plain, w(W::SaidGmHereText));
            }
            GmNews::Tuning(t) => {
                o.gm_note = if t.is_default() {
                    w(W::UiGmAsWritten).into()
                } else {
                    let tempo = gm_words::num::signed_pct(t.tempo);
                    let set = t.abilities.len() as i64;
                    count(P::UiGmChanged, set, &[("pct", tempo.as_str().into())])
                };
                o.tuning = t;
            }
            GmNews::Refused(why) => {
                log::info!("gm refused: {why}");
                o.gm_note = say(W::UiGmRefused, &[("why", why.as_str().into())]);
            }
        }
    }

    /// The zone applied a build (at a respawn, or a game master's hand).
    fn on_build_applied(&mut self, build: gm_core::build::Build) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        o.build_link.applied();
        let changed = o.client.as_ref().is_some_and(|c| c.sheet.build != build);
        let (was, now) = (o.client.as_ref().map(|c| c.sheet.build.mode), build.mode);
        if changed && let Some(pack) = &o.pack {
            let name = o.build_name_of(pack, &build);
            let sheet = Sheet::wearing(build, o.worn.clone(), pack, o.team);
            if let Some(c) = &mut o.client {
                // The zone's body kept each cooldown with its ability (MATRIX.md 25.1):
                // so does the prediction, as when what is worn changes.
                c.rearm(sheet);
            }
            o.build_name = name;
            log::info!("build applied: {}", o.build_name);
        }
        if let Some(was) = was.filter(|was| *was != now) {
            self.style_taken(was, now);
        }
    }

    /// Another control style was taken in the zone (MODES.md 1): nothing of the last one
    /// stays. No order of the Classic one, and the view goes to where the new one has it, by
    /// and by (`Rig::settled` takes the eye there).
    fn style_taken(&mut self, was: Style, now: Style) {
        self.rpg.halt();
        self.rpg.clear_target();
        self.rpg.dist = crate::rpg::DIST_DEFAULT;
        self.input.scoped = false;
        self.view.tilt_to = Some(first_look(now, self.sim.yaw, 0.0).1);
        if !was.third_person() && now.third_person() {
            self.view.rig.leave_the_head();
        }
    }

    /// What the own body wears changed (GEAR.md 2 and 4): the kit its worn things bring.
    /// The sheet is compiled again from the build and it, as the zone did, and the
    /// prediction is rearmed as the zone's body was (every cooldown ready). A line says
    /// what is in the hands now.
    fn on_worn(&mut self, worn: gm_core::build::Worn) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        if o.worn == worn {
            return;
        }
        o.worn = worn;
        // What is worn changed, and perhaps not by the inventory's asking (a change of
        // control style puts other things in the hands, MATRIX.md 25.2): the list an
        // open inventory shows is asked for again.
        if let Some(bag) = &mut self.screens.bag {
            bag.look_again();
        }
        let practice = o.practice.speaks();
        if let (Some(pack), Some(c)) = (&o.pack, &mut o.client) {
            let sheet = Sheet::wearing(c.sheet.build.clone(), o.worn.clone(), pack, o.team);
            // What is in the two hands, in words.
            let hands = |c: &ClientState| {
                let kit = &c.sheet.kit;
                let names: Vec<&str> = [kit.primary, kit.guard]
                    .into_iter()
                    .filter_map(|i| Some(kit.abilities.get(i? as usize)?.name.as_str()))
                    .collect();
                names.join(w(W::RulesJoin))
            };
            let before = hands(c);
            c.rearm(sheet);
            let now = hands(c);
            log::info!("worn: {now}");
            // (A stage's pass changes the kit and not the hands: its banner says it. What the
            // practice ground's rack lends or takes back has a sentence of its own.)
            if now != before && !practice {
                let lead = w(W::SaidInHandNowText);
                self.screens
                    .notices
                    .toast_from("worn", Tone::Plain, lead, now);
            }
        }
    }

    /// The zone's word on a respec (a preset in a team zone: the arena's keys, the bots)
    /// is a line on the HUD.
    fn on_respec_result(&mut self, result: Result<(), String>) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        // The answer to a change my character's window asked for is said there, under
        // its strip (WORDS.md 3.7); a refusal that finds the window closed is a notice.
        let own = o.client.as_ref().map(|c| &c.sheet.build);
        if own.is_some_and(|zone| o.build_link.answered(&result, zone, Instant::now())) {
            if let Err(why) = &result {
                log::info!("build not changed: {why}");
                let refused = o.build_link.said().filter(|(_, bad)| *bad);
                if let (Some((said, _)), None) = (refused, &self.screens.character_page) {
                    let said = said.to_string();
                    self.toast("build", Tone::Bad, said);
                }
            }
            return;
        }
        let (note, tone) = match result {
            Ok(()) => (w(W::SaidBuildSavedText).to_string(), Tone::Good),
            Err(e) => (e, Tone::Bad),
        };
        self.toast("build", tone, note);
    }

    /// A travel ticket: kept for the frame to act on (`take_travel`). The connection here
    /// is given up only for one that can be opened: a browser needs the zone's web
    /// listener, a native client its address.
    fn on_travel_ticket(
        &mut self,
        zone: String,
        addr: String,
        cert_der: Vec<u8>,
        token: Vec<u8>,
        web: Option<gm_net::control::WebAddr>,
    ) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        log::info!("travel ticket for {zone} at {addr}");
        let to = ZoneAddr {
            addr: addr.parse().ok(),
            cert_der,
            web,
        };
        let reachable = if cfg!(target_arch = "wasm32") {
            to.web.is_some()
        } else {
            to.addr.is_some()
        };
        if reachable {
            o.pending_travel = Some((zone, to, token));
            return;
        }
        log::warn!("no way to {zone} from here: {addr:?}");
        let place = [("place", crate::words::place(&zone).0.into())];
        let text = if cfg!(target_arch = "wasm32") {
            say(W::SaidTravelNoBrowserText, &place)
        } else {
            say(W::SaidTravelLostText, &place)
        };
        self.toast("travel", Tone::Bad, text);
    }

    /// The answers the inventory and the stall wait for (ITEMS.md 5). One that no open
    /// screen is waiting for (the screen was closed, or it is the answer to an earlier
    /// request) is said where the game says things, and moves nothing on a screen.
    fn on_buy_result(&mut self, listing: i64, result: Result<(), String>) {
        if self.online.is_none() {
            return;
        }
        log::info!("buy of listing {listing}: {result:?}");
        let good = result.is_ok();
        let elsewhere = match (&mut self.screens.bag, &self.session.hub) {
            (Some(bag), Some(hub)) => bag.bought(hub, listing, result),
            _ => Some(match result {
                Ok(()) => w(W::UiStallBought).to_string(),
                Err(e) => e,
            }),
        };
        if let Some(text) = elsewhere {
            self.toast("bought", tone_of(good), text);
        }
    }

    /// The smith's and the forge's answers (ITEMS.md 6.6), as `on_buy_result`.
    fn on_smith_result(&mut self, material: String, result: Result<(), String>) {
        if self.online.is_none() {
            return;
        }
        log::info!("buy of {material} from the smith: {result:?}");
        let good = result.is_ok();
        let elsewhere = match (&mut self.screens.smithy, &self.session.hub) {
            (Some(smithy), Some(hub)) => smithy.bought(hub, &material, result),
            _ => Some(match result {
                Ok(()) => w(W::UiStallBought).to_string(),
                Err(e) => e,
            }),
        };
        if let Some(text) = elsewhere {
            self.toast("bought", tone_of(good), text);
        }
    }

    fn on_forge_result(&mut self, result: Result<i64, String>) {
        if self.online.is_none() {
            return;
        }
        log::info!("forge: {result:?}");
        let good = result.is_ok();
        let elsewhere = match (&mut self.screens.forge, &self.session.hub) {
            (Some(forge), Some(hub)) => forge.forged(hub, result),
            _ => Some(match result {
                Ok(_) => w(W::UiStorageTaken).to_string(),
                Err(e) => e,
            }),
        };
        if let Some(text) = elsewhere {
            self.toast("forged", tone_of(good), text);
        }
    }

    fn on_wear_result(&mut self, item: i64, result: Result<(), String>) {
        if self.online.is_none() {
            return;
        }
        log::info!("wear of item {item}: {result:?}");
        let good = result.is_ok();
        let elsewhere = match (&mut self.screens.bag, &self.session.hub) {
            (Some(bag), Some(hub)) => bag.worn(hub, item, result),
            _ => Some(match result {
                Ok(()) => w(W::SaidWearDoneText).to_string(),
                Err(e) => e,
            }),
        };
        if let Some(text) = elsewhere {
            self.toast("wear", tone_of(good), text);
        }
    }

    /// People together (PARTY.md 4). What the party is is the hub's word, shown as it
    /// is said.
    fn on_party(&mut self, names: Vec<String>) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        log::info!("party: {}", names.join(", "));
        if !names.is_empty() {
            // In a party: whatever invitations waited are moot.
            o.social.asks.retain(|a| a.trade.is_some());
        }
        o.social.party = names;
    }

    /// Somebody who is not heard is not heard here either: the invitation is declined,
    /// so that it holds none of the places.
    fn on_invited(&mut self, from: String) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let unheard = self
            .settings
            .ignored
            .iter()
            .any(|i| names::skeleton(i) == names::skeleton(&from));
        if unheard {
            // (The zone takes one such request a second, as the page's.)
            o.social.asked = Some(Instant::now());
            o.net
                .send_control(FromClient::PartyAnswer { from, join: false });
        } else if o.social.invited(from.clone(), Instant::now()) {
            log::info!("{from} invites to a party");
            self.sound.play(crate::sound::synth::Cue::Chime);
            let who = [("who", from.as_str().into())];
            let id = Social::line_of(&from, false);
            self.toast_here(&id, Tone::Plain, say(W::SaidPartyInvitedText, &who));
        }
    }

    /// Heard as it is shown: not an ignored name's, not the own whisper going out
    /// (SOUND.md 3). (Not logged: a whisper is between two people.)
    fn on_heard(&mut self, channel: u8, from: String, text: String) {
        log::debug!("<{from} on {channel}> {text}");
        let shown = self
            .screens
            .chat
            .heard_on(channel, from, text, &self.settings.ignored);
        if shown && channel != gm_net::control::CHANNEL_WHISPERED {
            self.sound.play(crate::sound::synth::Cue::Blip);
        }
    }

    pub(super) fn requests_over(&mut self) {
        if let Some(o) = self.online.as_mut() {
            o.social.forget(Instant::now());
            let social = &o.social;
            self.screens.notices.withdraw_all(|id| social.is_over(id));
        }
    }

    fn on_trade_asked(&mut self, from: u32) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(name) = o.names.get(&from).map(|n| n.0.clone()) else {
            return;
        };
        let unheard = self
            .settings
            .ignored
            .iter()
            .any(|i| names::skeleton(i) == names::skeleton(&name));
        if !unheard && o.social.trade_asked(from, name.clone(), Instant::now()) {
            log::info!("{name} asks to trade");
            self.sound.play(crate::sound::synth::Cue::Chime);
            let who = [("who", name.as_str().into())];
            let id = Social::line_of(&name, true);
            self.toast_here(&id, Tone::Plain, say(W::SaidTradeAsksText, &who));
        }
    }

    /// The hub opened a trade both asked for: its window comes up over whatever screen
    /// was up (said twice, it is up already).
    fn on_trade_opened(&mut self, trade: i64, with: String) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        log::info!("trade {trade} with {with}");
        o.social
            .asks
            .retain(|a| a.trade.is_none() || a.from != with);
        let up = self
            .screens
            .people
            .as_ref()
            .is_some_and(|p| p.trading(trade));
        if !up
            && let (Some(hub), Some(account), Some(character)) = (
                &self.session.hub,
                &self.session.account,
                self.session.character,
            )
        {
            let now = Instant::now();
            let session = account.session;
            self.screens.people = Some(People::trade(hub, session, character, trade, with, now));
            self.screens.menu = None;
            self.screens.bag = None;
            self.screens.chat.drop_line();
            self.input.keys.clear();
            self.input.just_pressed.clear();
            self.input.mouse.clear();
        }
    }

    /// A blow landed, the zone says, with its matchup (the zone's word on the blow: "Weak!").
    /// What the HUD keeps of it is kept now: whom the own body fights, the fight my
    /// character's window waits out. What is seen and heard of it waits for the picture
    /// (FEEL.md 3.5): the word is kept with its stamp, and `told` shows it when it is due
    /// (`show_hit` says how), the combo counter with it (`combo_counted`).
    fn on_hit(
        &mut self,
        (attacker, target): (u32, u32),
        (amount, absorbed): (u16, u16),
        at: [f32; 3],
        matchup: Option<bool>,
        ability: u16,
    ) {
        let me = self
            .online
            .as_ref()
            .and_then(|o| o.client.as_ref())
            .map(|c| c.my_id);
        // A blow given or taken: the zone holds the body to be in a fight for a while,
        // and so does my character's window (MATRIX.md 25.1).
        if (me == Some(target) || me == Some(attacker))
            && let Some(o) = self.online.as_mut()
        {
            o.build_link.fought(Instant::now());
        }
        self.blow_told(attacker, target, amount);
        self.hud_hit(attacker, target, amount);
        self.tally_hit(attacker, target, amount);
        if let Some(o) = self.online.as_mut()
            && let Some(c) = o.client.as_ref()
        {
            let stamp = stamp_of(o.newest_came, c.newest_tick, o.polls, o.rate.dt());
            let word = crate::fx::Word {
                stamp,
                by: attacker,
                said: crate::fx::Said::Hit {
                    on: target,
                    at: Vec3::from_array(at),
                    amount: amount as u32,
                    absorbed: absorbed as u32,
                    matchup,
                    killed: false,
                    ability,
                },
            };
            o.told.push(word);
            self.own_struck(&word);
            self.hud_put(&word);
        }
    }

    /// A word about a blow on the own body, as it comes (F2): the own pose and the view model
    /// held, the own body's flinch (FEEL.md 3.6).
    fn own_struck(&mut self, w: &crate::fx::Word) {
        let frame = self.frame_no();
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(c) = o.client.as_ref() else { return };
        if !about_own(w, c.my_id) {
            return;
        }
        let striker = c.tracks().get(&w.by).and_then(|t| t.samples.back());
        let me_at = (c.mover.mv.origin, c.mover.yaw);
        let striker = striker.map(|(_, e)| e);
        let status = c.mover.statuses.mask();
        let (hold, flinch) = own_struck_of(w, striker, o.pack.as_ref(), me_at, o.rate, status);
        if let Some(secs) = hold {
            o.view_hold.tell(secs);
        }
        let view = (c.mover.mv.origin, self.sim.yaw);
        if let Some(jolt) = jolt_taken(w, striker, o.pack.as_ref(), view, o.rate, status) {
            o.impulse.add(jolt);
        }
        if let Some(a) = self.active.as_mut() {
            if let Some(secs) = hold {
                a.avatars.hold(OWN, secs);
            }
            if let Some(heavy) = flinch {
                a.avatars.flinch(OWN, heavy);
            }
        }
        Self::feel_line(
            frame,
            format_args!("own struck as the word comes: hold {hold:?} flinch {flinch:?}"),
        );
    }

    /// The number of the frame being made (CLIENT.md 9.1: the frames presented before it),
    /// for the feel's debug lines.
    fn frame_no(&self) -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.clock.presented
        }
        #[cfg(target_arch = "wasm32")]
        {
            0
        }
    }

    /// A line of what a frame felt (FEEL.md 3.6), at `GM_LOG=debug`: what the reel's proof
    /// reads beside a burst's table.
    fn feel_line(frame: u64, what: std::fmt::Arguments<'_>) {
        log::debug!("feel: frame {frame} {what}");
    }

    fn feel_note(&self, what: std::fmt::Arguments<'_>) {
        Self::feel_line(self.frame_no(), what);
    }

    fn on_killed(&mut self, victim: u32, killer: u32) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        // The blow told just before was the death blow: it sounds as a death.
        o.told.killed(victim);
        let me = o.client.as_ref().map(|c| c.my_id);
        o.hud.killed(me, victim, killer);
        if Some(killer) == me && victim != killer {
            o.kills += 1;
        }
        if Some(victim) == me {
            o.deaths += 1;
        }
        let name = |id: u32| {
            o.names
                .get(&id)
                .map(|(n, _, _)| n.clone())
                .unwrap_or_else(|| format!("#{id}"))
        };
        log::info!("{} killed {}", name(killer), name(victim));
    }

    /// A line in the zone's chat. From nobody: the zone itself (a refusal, a notice).
    fn on_chat_from(&mut self, from: u32, text: String) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let who = (from != 0).then(|| {
            o.names
                .get(&from)
                .map_or_else(|| format!("#{from}"), |n| n.0.clone())
        });
        log::info!("<{}> {text}", who.as_deref().unwrap_or("zone"));
        let mine = o.client.as_ref().is_some_and(|c| c.my_id == from);
        // The zone's own line (an answer, a refusal) is a toast as well, and its key caps
        // are filled for both. A player's line is that player's, braces and all.
        let text = if from == 0 {
            let said = self.keyed(&text);
            self.screens.notices.echo(&said, Tone::Plain, said.as_str());
            said
        } else {
            text
        };
        let shown = self.screens.chat.heard(who, text, &self.settings.ignored);
        if shown && !mine && from != 0 {
            self.sound.play(crate::sound::synth::Cue::Blip);
        }
    }

    /// A travel ticket: say goodbye here, connect there (the body stays as a ghost until
    /// the other zone claims it, HUB.md 3.3). `true` when the frame ends on it.
    fn take_travel(&mut self) -> bool {
        let Some(o) = self.online.as_mut() else {
            return false;
        };
        let Some((zone, to, token)) = o.pending_travel.take() else {
            return false;
        };
        o.net.hang_up();
        o.backlog.clear();
        let left = o.zone_name.clone();
        self.tally_leave(&left);
        let o = self.online.as_mut().expect("it was there");
        self.rpg.halt();
        self.rpg.clear_target();
        self.view.lock = Default::default();
        match NetClient::connect(to, self.opts.name.clone(), None, self.opts.team, token) {
            Ok(net) => {
                let old = std::mem::replace(&mut o.net, net);
                o.homing_said = false;
                o.spare_said = false;
                self.session.leaving.push((old, Instant::now()));
                o.welcome = None;
                o.client = None;
                // The words of this zone are stamped by its clock; so are the own blow's ticks.
                o.told.clear();
                o.own_blow = None;
                o.pack = None;
                o.names.clear();
                o.kinds.clear();
                o.squad.clear();
                o.stalls.clear();
                o.zone_id.clone_from(&zone);
                o.zone_name = zone;
                o.stall_opened = false;
                // The next zone says what the party is; who asked what stays here.
                o.social = Social::default();
                self.screens.bag = None;
                self.screens.people = None;
                self.screens.close_gm();
                self.clear_moments();
                self.scene.entities.clear();
                self.scene.bodies.clear();
            }
            // The connection that was hung up says so in a moment, and that ends it.
            Err(e) => log::error!("travel failed: {e}"),
        }
        true
    }

    /// The prediction's ticks for this frame: the own inputs sent, the own actions and
    /// the ground covered kept for the sound and the view model. `None` without a zone;
    /// not called before the body is in it (`in_zone`).
    fn predict(&mut self, frame_dt: f32) -> Option<Predicted> {
        let viewport = self.view.viewport;
        let lens = self.lens();
        let scripted = self.opts.script.as_deref() == Some("fight");
        let staged = self.screens.moments.staged();
        // What the body, the camera and the aim meet: the map, or the land in its place
        // (the zone's own collider, tile for tile: WORLD.md 4).
        let world = &solid!(self);
        // The other bodies, for the RPG mode's orders.
        let o = self.online.as_ref()?;
        let rpg = o.client.as_ref()?.sheet.kit.mode == gm_core::vocab::Mode::Rpg;
        let rpg_bodies = match &o.client {
            Some(c) if rpg => rpg_bodies_of(c),
            _ => Vec::new(),
        };
        self.rpg.keep_on(self.settings.keep_striking);
        if rpg {
            let squad = o.squad.iter().map(|m| m.id).collect();
            self.rpg.know_sides(squad, || rpg_others_of(o));
        }
        let alone = rpg && self.settings.keyboard_only && !self.pointer.fingers.seen;
        self.rpg.only_keys(alone);
        let faces = self.view.facings.get(&OWN);
        let faces = faces.map_or(self.sim.yaw, Facing::yaw);
        let (homing, spare) = (self.settings.homing, self.settings.spare);
        // The action style's lock (MODES.md 16) names the bolt's target while the upgrade is
        // on: the zone leads the bolt at it, and it follows.
        let locked = self.view.lock.on.filter(|_| homing).unwrap_or(0);
        let o = self.online.as_mut()?;
        if alone {
            self.rpg.own_side = own_side_of(o);
        }
        // The homing upgrade's switch (MODES.md 17), said when it is not what the zone heard.
        if o.homing_said != homing {
            o.homing_said = homing;
            o.net.send_control(FromClient::Homing(homing));
        }
        // And "no friendly fire" (MATRIX.md 26), the same way.
        if o.spare_said != spare {
            o.spare_said = spare;
            o.net.send_control(FromClient::Spare(spare));
        }
        let c = o.client.as_mut()?;
        let dt = o.rate.dt();
        o.slip += c.take_slip() as f32 * dt;
        let paid = o.slip.min(frame_dt.min(0.25) * 0.25);
        o.slip -= paid;
        o.accumulator += frame_dt.min(0.25) - paid;
        // The time no tick will be made for (a hitch, a tab that was hidden): what is
        // over the frame's cap and what the frame's steps leave. The zone lived it
        // without this client, and the frames made now are numbered after it.
        let most = MAX_STEPS_PER_FRAME as f32 * dt;
        let lost = (frame_dt - 0.25).max(0.0) + (o.accumulator - most).max(0.0);
        c.lost((lost / dt) as u32);
        let mut steps = 0;
        let bodies = c.aimed_boxes();
        // What the own body did this frame, for the sound: its predicted actions and
        // the ground it covered by its own ticks (SOUND.md 3).
        let mut own_actions: Vec<gm_core::sim::Action> = Vec::new();
        let mut own_ticks: Vec<u32> = Vec::new();
        let mut own_travel = 0.0_f32;
        let mut own_casts = Vec::new();
        let mut own_cut = Vec::new();
        // Space dodges in the action mode (MODES.md 4.6): the kit's dash, while ready.
        let dodge = (c.sheet.kit.mode == gm_core::vocab::Mode::Action)
            .then(|| dodge_slot(&c.sheet.kit, &c.mover, c.tick))
            .flatten();
        let gun = c.sheet.kit.mode == gm_core::vocab::Mode::Fps;
        // The RPG mode's keys (MODES.md 5.3): with a target they ask for a target-action;
        // without one they wait for a click. (Not while a scene holds the body: a press then
        // is no order for after it.)
        if rpg {
            if !staged {
                Self::rpg_keys(&mut self.rpg, &mut self.input, &rpg_bodies);
            }
            // Whoever gets up again does not go back at them by himself.
            if self.rpg.fights() && !c.own_alive {
                self.rpg.halt();
            }
        }
        let (mut word, mut visits) = (None, None);
        let mut own_contact = None;
        while o.accumulator >= dt && steps < MAX_STEPS_PER_FRAME {
            let (yaw, pitch) = match viewport {
                Viewport::First => (self.sim.yaw, self.sim.pitch),
                // The RPG body faces where it goes or its target, or the point a cast was
                // placed at while the cast runs; its bolts without a target fly level
                // (MODES.md 5.3).
                Viewport::Third if rpg => self
                    .rpg
                    .aim_from(c.mover.eye())
                    .unwrap_or((self.sim.yaw, 0.0)),
                Viewport::Third => {
                    // From where the frame is seen: the shot goes where its middle shows.
                    let eye = c.mover.eye();
                    let seat = Seat {
                        centre: c.mover.mv.origin,
                        head: eye,
                        crown: crate::camera::crown(c.sheet.build.frame),
                        yaw: self.sim.yaw,
                        pitch: self.sim.pitch,
                        follow: Follow::Shoulder,
                        lens,
                    };
                    let camera = self.view.rig.eye(world, &seat);
                    re_aim(world, &bodies, camera, self.sim.yaw, self.sim.pitch, eye)
                }
            };
            self.view.aim = (yaw, pitch);
            let rpg_frame = rpg.then(|| {
                let hands = crate::rpg::Hands {
                    axes: self.input.axes(),
                    guard: self.input.holds(Style::Rpg, keys::Action::Guard),
                    camera: self.sim.yaw,
                    faces,
                };
                self.rpg.frame(
                    world,
                    &c.sheet,
                    &c.mover,
                    &rpg_bodies,
                    hands,
                    yaw,
                    c.tick,
                    o.rate.hz(),
                )
            });
            let (yaw, pitch) = rpg_frame.and_then(|f| f.look).unwrap_or((yaw, pitch));
            self.view.aim = (yaw, pitch);
            word = word.or(rpg_frame.and_then(|f| f.word));
            visits = visits.or(rpg_frame.and_then(|f| f.visits));
            let input = if scripted {
                let target = self
                    .scene
                    .script_target
                    .map(|(_, at, velocity, _)| (at, velocity));
                let input = fight_input(
                    c.mover.eye(),
                    target,
                    &mut self.sim,
                    &mut self.scene.script_stuck,
                    c.tick,
                );
                self.view.aim = (input.yaw, input.pitch);
                input
            } else {
                let mut input =
                    self.input
                        .sim_input(yaw, self.sim.yaw, pitch, dodge, gun, rpg_frame);
                if !rpg && !gun {
                    input.target = locked;
                }
                // A page's route (WORLD.md 8, "The land in a browser"): the body runs to
                // its places in turn, online as offline.
                if let Some(&[x, y]) = self.opts.route.first() {
                    let at = c.mover.mv.origin;
                    if (x - at.x).hypot(y - at.y) < 64.0 {
                        self.opts.route.remove(0);
                    }
                    let towards = (y - at.y).atan2(x - at.x).to_degrees();
                    input.yaw = towards;
                    input.forward = 1.0;
                    input.side = 0.0;
                    self.sim.yaw = towards;
                }
                input
            };
            // A press of an item key that begins no use is said why (MODES.md 11.3):
            // what the predicted body knows (an empty cell, the air, the hands, a
            // stagger), else the health, which the zone refuses the same tick.
            if input.buttons & buttons::USE != 0
                && let Some(cell) = gm_core::sim::bar_cell(input.use_slot)
            {
                let full = c.own_health >= c.sheet.derived.health;
                if let Some(why) = Why::of(&c.mover, c.own_alive, full, cell, c.tick) {
                    let note = NotUsed {
                        at: Instant::now(),
                        why,
                        stack: o.bar.get(cell).cloned().flatten(),
                    };
                    log::info!("item {}: {}", BAR_KEYS[cell], note.word());
                    o.kit_note = Some(note);
                }
            }
            let (ahead, right) = gm_core::movement::yaw_vectors(input.yaw);
            self.view.wish = ahead * input.forward + right * input.side;
            let before = c.mover.mv.origin;
            // What a refused press needs: the statuses and the keys before the tick.
            let (silenced, keys_before) = (c.mover.statuses.silenced(), c.mover.buttons_prev);
            let key_before = std::mem::replace(&mut o.own_ability_key, input.ability);
            // (The prediction has the doors itself, at the tick of each of its frames; on
            // land it runs on the land's collider, the zone's own: WORLD.md 4.)
            let datagram = c.local_tick(ground!(self), input);
            // The own blow, tested as the zone will test it (FEEL.md 3.6): nothing of the
            // prediction or of what is sent is changed by it.
            let (kinds, pack) = (&o.kinds, o.pack.as_ref());
            let unhurt = |id: u32| unhurt_of(kinds, pack, id);
            let size = |id: u32| super::looks::drawn_scale(pack, kinds.get(&id));
            own_contact = own_contact.or(own_test(
                c,
                datagram.view_tick,
                world,
                &mut o.own_blow,
                |view| blow_bodies(c, view, unhurt, size),
            ));
            own_actions.extend(c.actions.iter().copied());
            own_ticks.resize(own_actions.len(), c.tick);
            // A script begun, or one stopped before its end, on this tick (or by the
            // reconciliation before it): the own cast's first tick and its cut (SOUND.md 3).
            let script = c.mover.script.map(|s| (s.ability, s.started, s.ends));
            if script.map(|s| (s.0, s.1)) != o.own_script.map(|s| (s.0, s.1)) {
                use crate::sound::cues::OwnCast;
                if let Some((slot, began, ends)) = o.own_script
                    && gm_core::sim::tick_delta(c.tick, ends) < 0
                {
                    own_casts.push((c.tick, OwnCast::Stopped(slot)));
                    own_cut.push((slot, began, c.last_acked_input));
                }
                if let Some((slot, started, _)) = script {
                    own_casts.push((started, OwnCast::Began(slot)));
                }
            }
            // A new press of an elemental cast the prediction refused because the body is
            // Silenced (`try_activate`): the status's `refused` (SOUND.md 3).
            if silenced
                && script.map(|s| s.1) == o.own_script.map(|s| s.1)
                && let Some(slot) =
                    pressed_slot(&c.sheet.kit, &c.mover, &input, keys_before, key_before)
                && c.sheet.kit.elemental.get(slot as usize) == Some(&true)
            {
                own_casts.push((c.tick, crate::sound::cues::OwnCast::Refused(slot)));
            }
            o.own_script = script;
            if c.mover.mv.on_ground {
                own_travel += (c.mover.mv.origin - before).truncate().length();
            }
            o.net.send_input(datagram.encode());
            // A crouch or a rise in the air moves the origin by the tuck (MODES.md 3.5):
            // not a stride to interpolate, so the last origin takes it too, and the view
            // draws it away and lets it go.
            let lift = c.mover.stance_lift;
            o.prev_origin = o.curr_origin + Vec3::Z * lift;
            o.curr_origin = c.mover.mv.origin;
            self.view.lift -= lift;
            o.accumulator -= dt;
            steps += 1;
        }
        if steps == MAX_STEPS_PER_FRAME {
            o.accumulator = 0.0;
        }
        // The ticks that read the keys: a script's key is let go only after one did.
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.scene.script_seen.reads += steps as u64;
        }
        if let Some(word) = word {
            self.say_of_order(word);
        }
        if let Some(who) = visits {
            self.speak_to(who);
        }
        Some(Predicted {
            own_actions,
            own_ticks,
            own_travel,
            own_casts,
            own_cut,
            rpg,
            scripted,
            dt,
            own_contact,
        })
    }

    /// A bolt that met somebody else on its way to the target: said, once a pick.
    fn order_heard(&mut self, msg: &FromZone) {
        let FromZone::Hit {
            attacker,
            target,
            at,
            ..
        } = *msg
        else {
            return;
        };
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        if attacker != c.my_id || c.sheet.kit.mode != gm_core::vocab::Mode::Rpg {
            return;
        }
        let eye = c.mover.eye();
        if let Some(word) = self
            .rpg
            .met(eye, target, Vec3::from(at), &self.rpg_bodies())
        {
            self.say_of_order(word);
        }
    }

    /// What the player is told of an order that was let go, or that waits (MODES.md 5.3).
    fn say_of_order(&mut self, word: crate::rpg::Word) {
        use crate::rpg::{Act, Word};
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let Some(c) = o.client.as_ref() else { return };
        let ability = |act: Act| {
            let slot = crate::rpg::Rpg::slot_of(&c.sheet.kit, act)?;
            let index = c.sheet.kit.abilities[slot as usize].id.0.checked_sub(1)?;
            let def = o.pack.as_ref()?.abilities.get(index as usize)?;
            Some(crate::words::ability_name(&def.key, &def.ability.name))
        };
        let of = |row: W, act: Act| {
            let name = ability(act).unwrap_or_default();
            say(row, &[("ability", name.as_str().into())])
        };
        let who = |row: W, id: u32| say(row, &[("name", name_of(o, id).as_str().into())]);
        let said = match word {
            Word::NoWay(act) => of(W::SaidCastNoPathText, act),
            Word::GotAway(id) => who(W::SaidFightGotAwayText, id),
            Word::NoFoe(id) => who(W::SaidFightNoFoeText, id),
            Word::InTheWay => w(W::SaidFightInTheWayText).to_string(),
            Word::NoStamina(_, true) => w(W::SaidFightNoStaminaText).to_string(),
            Word::NoMana(_, true) => w(W::SaidFightNoManaText).to_string(),
            Word::NoStamina(act, false) => of(W::SaidCastNoStaminaText, act),
            Word::NoMana(act, false) => of(W::SaidCastNoManaText, act),
        };
        log::info!("order: {word:?}");
        self.toast_here("order", Tone::Bad, said);
    }

    /// The RPG mode's keys (MODES.md 5.3): with a target they ask for a target-action;
    /// without one they wait for a click to say where (they pressed where the body faced
    /// until 2026-10-19).
    pub(super) fn rpg_keys(
        rpg: &mut crate::rpg::Rpg,
        input: &mut Input,
        rpg_bodies: &[crate::rpg::Body],
    ) {
        use crate::rpg::Act;
        let present = |id: u32| rpg_bodies.iter().any(|b| b.id == id);
        rpg.lost(present);
        // Beside a fight an item's key waits for the blow under way, and to sit down is
        // another order.
        if rpg.fights() {
            for n in 1..=gm_core::sim::BAR_CELLS as u8 {
                if input.take(Style::Rpg, keys::Action::Item(n)) {
                    rpg.item = Some(n);
                }
            }
            rpg.item = input.use_asked.take().or(rpg.item);
            if input.pressed(Style::Rpg, keys::Action::Sit) {
                rpg.halt();
            }
        }
        let asks = [
            (keys::Action::Attack, Act::Primary),
            (keys::Action::Second, Act::Secondary),
            (keys::Action::Skill(1), Act::Active(1)),
            (keys::Action::Skill(2), Act::Active(2)),
            (keys::Action::Skill(3), Act::Active(3)),
            (keys::Action::Skill(4), Act::Active(4)),
        ];
        for (action, act) in asks {
            if !input.take(Style::Rpg, action) {
                continue;
            }
            rpg.key(act);
        }
    }

    /// Where the frame is seen from: the own hull's drawn origin and the eye over it
    /// (the crouch's drop eased, the recoil's punch decaying), the camera of the
    /// viewport, and the other entities at the interpolation time (PROTOCOL.md 7.3).
    fn seen(&mut self, frame_dt: f32, predicted: &Predicted) -> Seen {
        let (scope, closer) = (self.gun_scope(), self.looks_closer());
        let lens = self.lens();
        let viewport = self.view.viewport;
        let o = self.online.as_mut().expect("predicted");
        let c = o.client.as_mut().expect("predicted");
        let dt = predicted.dt;
        let extra = o.last_snapshot.elapsed().as_secs_f32() / dt;
        let t = o
            .shown
            .after(frame_dt, c.wanted_tick(extra), c.newest_tick, o.rate);
        crate::trace::frame(frame_dt, t);
        self.scene_now(t);
        let o = self.online.as_mut().expect("predicted");
        let c = o.client.as_mut().expect("predicted");
        self.scene.entities.clear();
        self.scene.bodies.clear();
        self.scene.tags.clear();
        self.scene.effects.begin(frame_dt);
        // The eye over the origin (MODES.md 3.4, 3.5): the predicted mover's, which sinks
        // over a crouch under way, or a seat's, `SIT_DROP` under the standing eye (SKILLS.md 2);
        // eased over about a tenth of a second so getting up does not jump; a crouch's lift
        // in the air is let go at the same pace.
        let ease = (frame_dt * 12.0).min(1.0);
        let target = if c.mover.seated() {
            gm_core::trace::Hull::Player.eye_height() - SIT_DROP
        } else {
            c.mover.eye().z - c.mover.mv.origin.z
        };
        self.view.eye_height += (target - self.view.eye_height) * ease;
        self.view.lift -= self.view.lift * ease;
        // The own hull origin as drawn, and the eye over it: the body itself is lowered by
        // its squat (the animator's), not by the eye.
        let centre = {
            let alpha = (o.accumulator / o.rate.dt()).clamp(0.0, 1.0);
            o.prev_origin.lerp(o.curr_origin, alpha) + Vec3::Z * self.view.lift
        };
        let eye = centre + Vec3::Z * self.view.eye_height;
        // The recoil's punch (MODES.md 3.3): the firearm's kick for this shot lands on the
        // view at once and decays over 150 ms; the frames sent carry the mouse's aim,
        // the zone kicks the bolt by the same pair.
        for a in &predicted.own_actions {
            if let gm_core::sim::Action::Fire { kick, .. } = a
                && (kick.0 != 0.0 || kick.1 != 0.0)
            {
                self.view.punch = *kick;
            }
        }
        let decay = (-frame_dt / PUNCH_DECAY_SECS).exp();
        self.view.punch = (self.view.punch.0 * decay, self.view.punch.1 * decay);
        self.view.zoom = if self.input.scoped {
            scope.max(1) as f32
        } else {
            looked_closer(self.view.zoom, closer, frame_dt)
        };
        let seat = Seat {
            centre,
            head: eye,
            crown: crate::camera::crown(c.sheet.build.frame),
            yaw: self.sim.yaw,
            pitch: self.sim.pitch,
            follow: if predicted.rpg {
                let hud = self.hud_kept.layout.as_ref();
                Follow::Orbit(crate::camera::Orbit {
                    dist: self.rpg.dist,
                    feet: hud.map_or(crate::rpg::FEET, HudPlaces::feet),
                })
            } else {
                Follow::Shoulder
            },
            lens,
        };
        let others = c.others_at(t);
        let my_team = o.team;
        let camera = match viewport {
            Viewport::First => {
                self.view.rig.forget();
                eye
            }
            Viewport::Third => match self.scene_eye() {
                Some(eye) => eye,
                None => self.outside(&seat, frame_dt),
            },
        };
        Seen {
            centre,
            eye,
            camera,
            at: t,
            t: t.floor() as u32,
            others,
            my_team,
            viewport,
        }
    }

    /// Whether the weapon in hand shoots, and the body under the sight is out of its reach
    /// (MODES.md 15.3): the sight says so.
    fn sight_falls_short(&self, seen: &Seen) -> bool {
        let Some(o) = self.online.as_ref() else {
            return false;
        };
        let Some((c, bolt)) = o.client.as_ref().and_then(|c| Some((c, sight_bolt(c)?))) else {
            return false;
        };
        let look = gm_core::sim::view_dir(self.sim.yaw, self.sim.pitch);
        let bodies = rpg_bodies_of(c);
        let capsules = bodies.iter().map(crate::rpg::Body::capsule);
        let secs = bolt.lifetime as f32 * c.rate.dt();
        let sight = (seen.camera, look);
        falls_short(&solid!(self), sight, seen.eye, (bolt, secs), capsules)
    }

    /// `--script fight`: the nearest living enemy, its velocity from where it stood a
    /// frame ago if it is the same body.
    fn script_target(&mut self, predicted: &Predicted, seen: &Seen) {
        if !predicted.scripted {
            return;
        }
        let my_team = seen.my_team;
        let centre = seen.centre;
        let nearest = seen
            .others
            .iter()
            .filter(|e| e.kind == EntityKind::Player && e.alive())
            .filter(|e| match e.spawn {
                SpawnInfo::Player { team, .. } => my_team == 0 || team != my_team,
                _ => false,
            })
            .min_by(|a, b| {
                (a.pos - centre)
                    .length_squared()
                    .total_cmp(&(b.pos - centre).length_squared())
            })
            .map(|e| (e.id, e.pos));
        let now = Instant::now();
        self.scene.script_target = nearest.map(|(id, at)| {
            let velocity = match self.scene.script_target {
                Some((was, before, _, then)) if was == id => {
                    let dt = (now - then).as_secs_f32();
                    if dt > 1.0e-3 {
                        ((at - before) / dt).clamp_length_max(600.0)
                    } else {
                        Vec3::ZERO
                    }
                }
                _ => Vec3::ZERO,
            };
            (id, at, velocity, now)
        });
    }

    /// The bars a frame on (`Glides`), before anything is drawn of them.
    fn glide_bars(&mut self, frame_dt: f32, seen: &Seen) {
        let own = self.online.as_ref().and_then(|o| o.client.as_ref());
        let own = own.filter(|c| c.synced() && c.own_alive).map(|c| {
            let pools = [c.own_health as f32, c.mover.stamina, c.mover.focus];
            (pools, c.mover.seated())
        });
        let others = seen.others.iter().filter_map(|e| Some((e.id, e.health?)));
        self.scene.glides.step(frame_dt, own, others);
    }

    /// What the HUD shows of the squad, of the party and of the creature being fought:
    /// the one the squad is ordered onto, or else the nearest one that is hurt; in the
    /// RPG mode the target's frame (MODES.md 5.2).
    fn hud_views(&mut self, seen: &Seen) {
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let Some(c) = o.client.as_ref() else { return };
        let others = &seen.others;
        let before = std::mem::take(&mut self.scene.squad_view);
        self.scene.squad_view = o
            .squad
            .iter()
            .map(|m| {
                let e = others.iter().find(|e| e.id == m.id);
                let dist = e.map_or(0.0, |e| (e.pos - seen.centre).length());
                let was = before.iter().any(|b| b.id == m.id && b.beside);
                MateSeen {
                    id: m.id,
                    health: self.scene.glides.health(m.id),
                    alive: e.map(|e| e.alive()),
                    dist,
                    beside: beside(dist, was),
                }
            })
            .collect();
        // And of the party: the other members, each with the health the wire carries for
        // its body when that is here (the bodies that are people: a hired copy of
        // somebody bears that name too).
        let me = Some(c.my_id);
        self.scene.party_view = o
            .social
            .party
            .iter()
            .filter_map(|member| match person_named(o, member) {
                id if id.is_some() && id == me => None,
                Some(id) => {
                    let health = others.iter().find(|e| e.id == id).and_then(|e| e.health);
                    Some((member.clone(), Some(health)))
                }
                None => Some((member.clone(), None)),
            })
            .collect();
        // The one whose plate the HUD shows (LOOK.md 3.4): the target the player chose
        // (the Classic style), else the body the own hand hit or that hit the own body
        // in the last seconds; never the nearest hurt creature, nor one of the own side
        // that a blow met by accident.
        let chosen = match c.sheet.kit.mode {
            gm_core::vocab::Mode::Rpg => self.rpg.target,
            // (The action style's lock, MODES.md 16.)
            gm_core::vocab::Mode::Action => self.view.lock.on,
            gm_core::vocab::Mode::Fps => None,
        };
        self.scene.target_view = chosen.or(o.hud.fought_now()).and_then(|id| {
            let e = others.iter().find(|e| e.id == id && e.alive())?;
            let (aspects, team) = match e.spawn {
                SpawnInfo::Player { aspects, team, .. } => (aspects, team),
                _ => (0, 0),
            };
            let side = side_of(o, id, team);
            if chosen.is_none() && side == BodySide::Friend {
                return None;
            }
            Some(TargetSeen {
                id,
                side,
                health: self.scene.glides.health(id),
                aspects,
                status: e.status,
            })
        });
    }

    /// What the zone told of that is due this frame (FEEL.md 3.5, `Told::due`), before the
    /// bodies are drawn, so that a body lit by a blow is lit in this frame: a hit in its
    /// forms (`show_hit`), a healing over its body's head when the frame finds it, the own
    /// parry's sound.
    fn told(&mut self, seen: &Seen) {
        let frame = self.frame_no();
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(c) = o.client.as_ref() else { return };
        let me = c.my_id;
        let hold = gm_net::bands::band_interval(o.rate, f32::INFINITY);
        let effects = &mut self.scene.effects;
        let stance = |id: u32| seen.others.iter().find(|e| e.id == id).map(|e| e.anim);
        let coming = |id: u32| coming_of(c, id, stance(id), seen.t);
        let due = o
            .told
            .due(seen.t, me, hold, coming, |at| effects.inbound(at));
        let own = OwnSpot::of(
            seen.centre + Vec3::Z * Hull::Player.mins().z,
            c.mover.crouched,
        );
        // The own blow a word of the own hand is of, while it struck lately.
        let dt = o.rate.dt();
        let own_blow = o
            .own_blow
            .as_ref()
            .filter(|b| {
                let ago = gm_core::sim::tick_delta(c.tick, b.from);
                ago >= 0 && ago as f32 * dt <= OWN_WORD_SECS
            })
            .and_then(|b| c.sheet.kit.abilities.get(b.ability as usize));
        for w in due {
            // Whose poses it holds (FEEL.md 3.6), in the picture alone.
            // (The own body's part of a word about a blow on it was made as it came.)
            let mine = about_own(&w, me);
            for (key, secs) in held_by(&w, me, &seen.others, o.pack.as_ref(), own_blow, o.rate) {
                if key == OWN && mine {
                    continue;
                }
                // One's own heavy blow, on its word (`OWN_HOLD_ON_TEST`): once a blow, while
                // the own body is drawn in that blow's swing or its recovery (the word comes a
                // round trip after the strike), with the camera's nod.
                if key == OWN && w.by == me {
                    let unfelt = o.own_blow.as_ref().is_some_and(|b| !b.felt);
                    let drawn = own_anim_of(c);
                    let striking = matches!(
                        drawn,
                        gm_core::sim::anim::SWING | gm_core::sim::anim::RECOVER
                    );
                    if !(unfelt && striking) {
                        continue;
                    }
                    if let Some(b) = o.own_blow.as_mut() {
                        b.felt = true;
                    }
                    o.impulse.add(JOLT_GIVEN);
                }
                if key == OWN {
                    o.view_hold.tell(secs);
                }
                if let Some(a) = self.active.as_mut() {
                    a.avatars.hold(key, secs);
                }
                Self::feel_line(frame, format_args!("hold {key} {secs:.4} on the word"));
            }
            // And who flinches, how hard (FEEL.md 3.6).
            let me_at = (seen.centre, c.mover.yaw);
            let felt = flinch_of(
                &w,
                me,
                &seen.others,
                o.pack.as_ref(),
                own_blow,
                me_at,
                o.rate,
            )
            .filter(|(key, _)| *key != OWN || !mine);
            if let (Some((key, heavy)), Some(a)) = (felt, self.active.as_mut()) {
                a.avatars.flinch(key, heavy);
                Self::feel_line(frame, format_args!("flinch {key} heavy {heavy}"));
            }
            self.scene.combo = combo_counted(self.scene.combo, &w, me, Instant::now());
            match w.said {
                crate::fx::Said::Hit { .. } => {
                    if let Some(s) = show_hit(w, me, own, &seen.others, effects, o.rate) {
                        self.sound.struck(s);
                    }
                }
                crate::fx::Said::Healed { on, amount } => {
                    o.heals
                        .push((on, amount.min(u16::MAX as u32) as u16, w.by == me));
                }
                crate::fx::Said::Parried => {
                    if let Some(e) = seen.others.iter().find(|e| e.id == w.by) {
                        effects.turned_aside(OWN, crate::fx::Side::Own, own.chest, e.pos);
                    }
                    self.sound.struck(crate::sound::cues::Struck::Parried);
                }
            }
        }
        // The striker of a blow on the own body is held at its drawn strike (FEEL.md 3.6): its
        // word was shown as it came (F2), the own body's part made then.
        let coming = |id: u32| coming_of(c, id, stance(id), seen.t);
        for w in o.told.strikers(seen.t, hold, coming) {
            for (key, secs) in held_by(&w, me, &seen.others, o.pack.as_ref(), None, o.rate) {
                if key == OWN {
                    continue;
                }
                if let Some(a) = self.active.as_mut() {
                    a.avatars.hold(key, secs);
                }
                Self::feel_line(frame, format_args!("hold {key} {secs:.4} on the strike"));
            }
        }
    }

    /// Every other entity at the interpolation time: the bodies with their looks and
    /// their names over them, the bolts and the areas as effects.
    fn others_in_sight(&mut self, frame_dt: f32, predicted: &Predicted, seen: &Seen) {
        let first = self.scene.bodies.len();
        for e in seen.others.iter().copied() {
            match e.kind {
                EntityKind::Player => self.other_body(e, frame_dt, predicted, seen),
                EntityKind::Projectile => self.other_projectile(e, seen),
                EntityKind::Area => self.other_area(e),
            }
        }
        self.edge_of_the_rule(frame_dt, seen, first);
    }

    /// On land (WORLD.md 6 and 8): the bodies staged from `first` on are those the zone
    /// sends in this frame. One that is new among them dissolves in; one that was sent
    /// and is no more is drawn on for a quarter of a second, going on its last way and
    /// dissolving out (`land::Edge`). On a map nothing of this is done: what is in sight
    /// there is the map's rooms'.
    fn edge_of_the_rule(&mut self, frame_dt: f32, seen: &Seen, first: usize) {
        let Some(a) = self.active.as_mut() else {
            return;
        };
        a.avatars.shown.clear();
        if self.land.is_none() {
            self.view.edge.clear();
            return;
        }
        self.view.edge.begin();
        for body in &self.scene.bodies[first..] {
            let way = seen.others.iter().find(|e| e.id == body.key);
            let way = way.map_or(Vec3::ZERO, |e| e.vel);
            let share = self.view.edge.sent(body.key, (*body, way), frame_dt);
            if share < 1.0 {
                a.avatars.shown.insert(body.key, share);
            }
        }
        for (key, (mut body, way), secs, share) in self.view.edge.gone(frame_dt) {
            body.origin += way * secs;
            a.avatars.shown.insert(key, share);
            self.scene.bodies.push(body);
        }
    }

    /// Another body: whose side it is on, what it does drawn where it lands (LOOK.md
    /// 13: the wedge of the swing it winds up, the slash when it comes, a spark when it
    /// is hit), the own hand's numbers over its head, its name when the head is in sight
    /// and near, its facing, and the body itself with what it holds and wears.
    fn other_body(
        &mut self,
        e: gm_net::client::RenderEntity,
        frame_dt: f32,
        predicted: &Predicted,
        seen: &Seen,
    ) {
        let SpawnInfo::Player {
            frame,
            team,
            aspects,
        } = e.spawn
        else {
            return;
        };
        let world = solid!(self);
        let clock_now = self.clock.started.elapsed().as_secs_f32();
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let camera = seen.camera;
        let feet_under = Vec3::Z * Hull::Player.mins().z;
        // Health the zone sends (the own party's and creatures') under the name.
        let mate = o.squad.iter().position(|m| m.id == e.id);
        let max_health = match (mate, o.kinds.get(&e.id), &o.pack) {
            (Some(i), _, _) => Some(o.squad[i].max_health),
            // (One that cannot be hurt has none to show.)
            (None, Some(BodyKind::Creature { def }), Some(pack)) => pack
                .creatures
                .get(*def as usize)
                .filter(|d| !d.npc)
                .map(|d| d.health),
            _ => None,
        };
        let side = side_of(o, e.id, team);
        // Of one of the town nothing is weighed: no health, and no element either.
        let creature = matches!(o.kinds.get(&e.id), Some(BodyKind::Creature { .. }));
        let weighed = !(creature && side == BodySide::Neutral);
        // A boss is drawn larger (CONTENT.md 3.2): its body, and what stands round it.
        let size = super::looks::drawn_scale(o.pack.as_ref(), o.kinds.get(&e.id));
        let taller = (size - 1.0) * gm_model::rig::FRAMES[(frame as usize).min(3)].capsule().1;
        if let Some(a) = self.active.as_mut() {
            a.avatars.scaled(e.id, size);
        }
        if e.alive() {
            let acted = o
                .pack
                .as_ref()
                .zip((e.acting as usize).checked_sub(1))
                .and_then(|(p, i)| p.abilities.get(i));
            let swing = acted.and_then(|d| swing_of(&d.ability, predicted.dt));
            // The times of what it acts, for the clip it plays (MODELS.md 9.1).
            if let (Some(d), Some(a)) = (acted, self.active.as_mut()) {
                let act = gm_model::anim::Act::of(&d.ability, predicted.dt);
                a.avatars.acting(e.id, act, Some(&d.key));
            }
            // And the recipe its beats are drawn by (LOOK.md 13.14).
            if let Some(d) = acted {
                let of = crate::fx::Of::acting(e.acting);
                let cast = cast_of(&d.ability, predicted.dt);
                self.scene.effects.acting(e.id, of, cast);
            }
            let fighter = crate::fx::Fighter {
                key: e.id,
                feet: e.pos + feet_under,
                chest: crate::fx::chest_of(e.flags & gm_net::snapshot::flags::CROUCHED != 0) * size,
                yaw: e.yaw,
                anim: e.anim,
                swing,
                // (A stranger's swing hurts whom it meets, as a foe's does.)
                side: if side == BodySide::Friend {
                    crate::fx::Side::Friend
                } else {
                    crate::fx::Side::Foe
                },
                health: e.health,
            };
            self.scene.effects.fighter(&fighter, &mut self.scene.fx);
            if let Some(track) = o.client.as_ref().and_then(|c| c.tracks().get(&e.id)) {
                let told = track
                    .samples
                    .iter()
                    .map(|(tick, s)| (*tick, s.anim, s.acting));
                self.scene.effects.shots_between(&fighter, seen.t, told);
            }
            self.scene
                .effects
                .carries(&fighter, e.status, &mut self.scene.fx);
            // How it carries itself (LOOK.md 13.14). (A script's first tick says a leap; with a
            // dash the wire names no ability, and its pace tells which.)
            let of = crate::fx::Of::acting(e.acting);
            self.scene.effects.seen_to_leap(e.id, of);
            let way = crate::fx::Way {
                carried: e.anim == gm_core::sim::anim::DASH,
                on_ground: e.flags & gm_net::snapshot::flags::ON_GROUND != 0,
                vel: e.vel,
            };
            self.scene.effects.moves(&fighter, way, &mut self.scene.fx);
            // (And the clip of it: a charge has one of its own, a dash the stance's.)
            let by = self.scene.effects.carried_by(e.id).filter(|_| way.carried);
            let by = by.zip(o.pack.as_ref()).and_then(|(id, pack)| {
                let i = (id as usize).checked_sub(1)?;
                pack.abilities.get(i)
            });
            if let (Some(d), Some(a)) = (by, self.active.as_mut()) {
                let act = gm_model::anim::Act::of(&d.ability, predicted.dt);
                a.avatars.acting(e.id, act, Some(&d.key));
            }
            // What a Regen gave it, as the zone said: a number over its head, large
            // for the own hand's, small for another's (LOOK.md 13.8, 13.13); a crouched
            // head is lower (MODES.md 3.5).
            let over_head = e.pos + feet_under + Vec3::Z * (72.0 + taller - crouch_drop_of(&e));
            o.heals.retain(|&(target, amount, own)| {
                if target != e.id {
                    return true;
                }
                self.scene.effects.healed(over_head, amount as u32, own);
                false
            });
            let shown = name_of(o, e.id);
            Self::other_tag(
                &world,
                &mut self.scene.tags,
                &e,
                &shown,
                side,
                (
                    self.scene.glides.health(e.id).zip(max_health),
                    if weighed { aspects } else { 0 },
                ),
                (camera, taller),
            );
        }
        let (look, free) = facing::other_look(o.client.as_ref(), &e, seen.at);
        let travel = o.client.as_ref().and_then(|c| c.travel(e.id, seen.at));
        let travel = travel.unwrap_or(e.vel);
        let facing = self
            .view
            .facings
            .entry(e.id)
            .or_insert_with(|| Facing::first(look, travel, e.anim, free));
        let stance = facing.stance(e.anim, travel, frame_dt);
        let yaw = facing.turn(look, travel, stance, free, frame_dt);
        crate::trace::told(e.id, || trace_name(o, e.id), e.yaw, e.vel);
        let look = o.looks.get(&e.id).copied();
        let body = o.bodies.get(&e.id).copied();
        // (Asked for before it is waited for: in a browser the asking begins the fetch.)
        let named = look
            .and_then(|look| named_look(&mut self.content, self.active.as_mut(), &o.props, look));
        let who = (body, frame);
        if not_itself_yet(&self.content, o.pack.as_ref(), &o.props, look, who) {
            return;
        }
        let look = look.unwrap_or_default();
        let wearer = wearing_as(&self.content, o.pack.as_ref(), &o.props, look, body);
        let worn = worn_overlay(
            &mut self.content,
            self.active.as_mut(),
            &o.props,
            look,
            wearer.as_deref(),
            frame,
        );
        let anim = Self::npc_anim(o, clock_now, e.id, stance);
        if anim != stance
            && let Some(a) = self.active.as_mut()
        {
            a.avatars.acting(e.id, SMITHING, Some("smithing"));
        }
        let leap = self.scene.effects.leaping(e.id, anim);
        let anim = leapt(leap, o.pack.as_ref(), self.active.as_mut(), e.id).unwrap_or(anim);
        self.scene.bodies.push(Body {
            key: e.id,
            origin: e.pos,
            yaw,
            pitch: e.pitch,
            anim,
            body,
            named,
            crouched: e.flags & gm_net::snapshot::flags::CROUCHED != 0,
            frame,
            status: e.status,
            model: o.names.get(&e.id).and_then(|n| n.2),
            distance: (e.pos - camera).length(),
            lit: self.scene.effects.flash(e.id),
            tint: self.scene.effects.tint(e.id),
            prop: held_prop(&mut self.content, self.active.as_mut(), &o.props, look),
            off: off_prop(&mut self.content, self.active.as_mut(), &o.props, look),
            worn: worn.0,
            hide: worn.1,
            patches: worn.2,
            sheathed: look.sheathed,
        });
    }

    /// Its name over its head, when the head is in sight and near: whose side it is on,
    /// its health where the whole of it is known and its element (`known`). `seen`: the camera, and how much higher than its frame the body stands (a boss, CONTENT.md 3.2).
    fn other_tag(
        world: &dyn CollisionWorld,
        tags: &mut Vec<Tag>,
        e: &gm_net::client::RenderEntity,
        name: &str,
        side: BodySide,
        known: (Option<(f32, u16)>, u8),
        seen: (Vec3, f32),
    ) {
        let (camera, taller) = seen;
        let (health, aspects) = known;
        let head = e.pos + Vec3::Z * (40.0 + taller - crouch_drop_of(e));
        let dist = (head - camera).length();
        if name.is_empty() || dist >= 900.0 || world.trace(Hull::Point, camera, head).fraction < 1.0
        {
            return;
        }
        tags.push(Tag {
            of: Some(e.id),
            at: head,
            name: name.to_string(),
            side: TagSide::Body(side),
            dist,
            element: gm_core::matrix::Aspects(aspects & gm_core::matrix::Element::MASK)
                .iter()
                .next(),
            health: health.map(|(h, max)| h / max.max(1) as f32),
            points: None,
        });
    }

    /// A bolt: a bright head on a streak along its way, round a small solid core. The
    /// own bolts are known by their ability (its size, its damage's colour); another's
    /// is a bolt.
    fn other_projectile(&mut self, e: gm_net::client::RenderEntity, seen: &Seen) {
        // The own one is drawn already, from the hand (`own_bolts`).
        let me = self.online.as_ref().and_then(|o| o.client.as_ref());
        if let (
            SpawnInfo::Projectile {
                owner, input_tick, ..
            },
            Some(c),
        ) = (e.spawn, me)
            && owner == c.my_id
            && self.scene.effects.flies(input_tick)
        {
            self.scene.effects.ride(input_tick, e.id, e.pos, e.vel);
            return;
        }
        let c = self.online.as_ref().and_then(|o| o.client.as_ref());
        // The own one by its ability (the kit's slot the zone names); another's by what its
        // owner last acted, where that row names a recipe of its own (LOOK.md 13.14).
        let own = crate::fx::Side::Own;
        let owner = match e.spawn {
            SpawnInfo::Projectile { owner, .. } => owner,
            _ => 0,
        };
        let (radius, ink) = match (e.spawn, c) {
            (SpawnInfo::Projectile { owner, def, .. }, Some(c)) if owner == c.my_id => c
                .sheet
                .kit
                .abilities
                .get(def as usize)
                .and_then(|a| {
                    a.steps.iter().find_map(|s| match &s.verb {
                        gm_core::vocab::Verb::Projectile(p) => Some((
                            p.radius,
                            crate::fx::By {
                                of: crate::fx::Of::Kit(def as u8),
                                damage: Some(p.damage.dtype),
                                side: own,
                            },
                        )),
                        _ => None,
                    })
                })
                .unwrap_or((
                    3.0,
                    crate::fx::By {
                        side: own,
                        ..crate::fx::BOLT
                    },
                )),
            (SpawnInfo::Projectile { owner, ability, .. }, _) => {
                let side = crate::fx::Side::Foe;
                let effects = &mut self.scene.effects;
                let Some(bolt) = effects.bolt_from((e.id, owner), ability, side) else {
                    return;
                };
                bolt
            }
            _ => (3.0, crate::fx::BOLT),
        };
        // (A bolt whose recipe draws it whole, to where it breaks, has no core in it.)
        let effects = &self.scene.effects;
        if !effects.whole(ink.of, e.vel) && !effects.is_ball(ink.of, e.vel) {
            self.scene.entities.push(EntityDraw {
                mins: e.pos - Vec3::splat(1.2),
                maxs: e.pos + Vec3::splat(1.2),
                color: [1.0, 0.95, 0.6, 1.0],
            });
        }
        self.scene.effects.projectile_of(
            owner,
            e.id,
            (e.pos, e.vel),
            radius,
            ink,
            seen.camera,
            &mut self.scene.fx,
        );
    }

    /// An area: a disc of its own size on the floor, and a burst when it appears. What
    /// hurts is orange, what helps is green (PROTOCOL.md 5).
    fn other_area(&mut self, e: gm_net::client::RenderEntity) {
        let me = self.online.as_ref().and_then(|o| o.client.as_ref());
        // Its ability: the own kit's slot, or the ability, the zone names.
        // And the body that let it go, as the effects know the bodies: one that goes out
        // from that body is released on its pose (LOOK.md 13.14), and the own body's, drawn
        // on the tick its prediction let it go (`own_areas`), is not released again.
        let (r, harmful, of) = match e.spawn {
            SpawnInfo::Area {
                owner,
                def,
                radius,
                harmful,
                ability,
            } => {
                let of = match me {
                    Some(c) if owner == c.my_id => (crate::fx::Of::Kit(def as u8), Some(OWN)),
                    _ => (self.scene.effects.area_from(owner, ability), Some(owner)),
                };
                (radius as f32, harmful, of)
            }
            _ => (32.0, true, (crate::fx::Of::Unknown, None)),
        };
        // (Its yaw is the way it was cast: a cone's own, PROTOCOL.md 5.)
        let (lies, fx) = ((e.pos, e.yaw), &mut self.scene.fx);
        self.scene
            .effects
            .area(e.id, lies, r, None, harmful, of, fx);
    }

    /// Heard (SOUND.md 3): every new sample of every entity up to the render tick, the
    /// own body as it predicted itself and as the zone said, from the own body's place
    /// with the camera's facing. Then the tracks older than the render tick are let go.
    fn hear(&mut self, frame_dt: f32, predicted: &Predicted, seen: &Seen) {
        let fighting = self.in_fight();
        let world = solid!(self);
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(c) = o.client.as_mut() else { return };
        let world = |from: Vec3, to: Vec3| world.trace(Hull::Point, from, to).fraction < 1.0;
        self.sound.kit(&c.sheet.kit);
        // What each body's off hand holds: the block its guard is heard by.
        let props = &o.props;
        self.sound.off_hands(
            o.looks
                .iter()
                .map(|(&id, l)| (id, props.get(l.off as usize).map(String::as_str))),
        );
        self.sound.feed(c.tracks(), (seen.t, c.newest_tick), &world);
        let anims = std::mem::take(&mut c.own_anims);
        if c.synced() {
            let me = crate::sound::cues::OwnNow {
                id: c.my_id,
                pos: seen.centre,
                on_ground: c.mover.mv.on_ground,
                travel: predicted.own_travel,
                health: c.own_health,
                alive: c.own_alive,
            };
            let actions: Vec<(u32, gm_core::sim::Action)> = predicted
                .own_ticks
                .iter()
                .copied()
                .zip(predicted.own_actions.iter().copied())
                .collect();
            // The own casts' first ticks and cuts, then what was let go (SOUND.md 3).
            self.sound.own_casts(&predicted.own_casts);
            self.sound.own_status(c.mover.statuses.mask());
            self.sound.own(
                self.clock.started.elapsed().as_secs_f32(),
                me,
                &anims,
                &actions,
            );
            // The own blows at their strike: the predicted tick the own stance is drawn
            // at (`own_anim_of`), so its swing is heard on the frame it is drawn.
            self.sound
                .predicted(c.tick, c.mover.script.map(|s| s.ability));
            // Its block raised, its reload, and the ticks of its the zone has run.
            let blocking = matches!(c.mover.guard, gm_core::sim::GuardState::Block);
            let reloading = c.mover.reloading(c.tick);
            self.sound
                .own_hands(blocking, reloading, c.last_acked_input);
        }
        let yaw = self.sim.yaw;
        let listener = crate::sound::Listener {
            pos: seen.eye,
            yaw: yaw.to_radians(),
        };
        // The music: the holy places by the eye, the fight by the HUD's lock (MUSIC.md 11).
        self.sound.music.frame(seen.eye, fighting, c.own_alive);
        self.sound.end_frame(frame_dt, listener);
        c.prune(seen.at);
    }

    /// The market: every stall with its keeper, who never moves and costs no snapshot.
    /// While somebody stands behind the counter (the owner, usually), that body is the
    /// keeper; the stand-in is drawn when the tile is empty.
    fn stalls_in_sight(&mut self, seen: &Seen) {
        let mut stands = Vec::new();
        let Some(o) = self.online.as_ref() else {
            if let Some(a) = self.active.as_mut() {
                a.renderer.scenery.extras = stands;
            }
            return;
        };
        for stall in &o.stalls {
            // The pack's model where the adapter draws it; else the boxes.
            let stand = stall_stand(stall);
            let scenery = self.active.as_ref().map(|a| &a.renderer.scenery);
            let model = !self.opts.stall_boxes;
            if model
                && scenery.is_some_and(|s| s.shows(stand.model, stand.at, stand.scale, seen.camera))
            {
                stands.push(stand);
            } else {
                stall_boxes(stall, &mut self.scene.entities);
            }
            let at = Vec3::from(stall.pos);
            let attended = self
                .scene
                .bodies
                .iter()
                .any(|b| (b.origin - at).truncate().length() < 40.0)
                || (o.curr_origin - at).truncate().length() < 40.0;
            if !attended {
                let mut keeper = stall_keeper(stall, seen.camera);
                let look = stall.look;
                let (content, props) = (&mut self.content, &o.props);
                let wearer = wearing_as(content, o.pack.as_ref(), props, look, stall.body);
                (keeper.worn, keeper.hide, keeper.patches) = worn_overlay(
                    content,
                    self.active.as_mut(),
                    props,
                    look,
                    wearer.as_deref(),
                    stall.frame,
                );
                keeper.named = named_look(content, self.active.as_mut(), props, look);
                let who = (stall.body, stall.frame);
                if not_itself_yet(content, o.pack.as_ref(), props, Some(look), who) {
                    continue;
                }
                keeper.prop = held_prop(content, self.active.as_mut(), props, look);
                keeper.off = off_prop(content, self.active.as_mut(), props, look);
                self.scene.bodies.push(keeper);
            }
        }
        if let Some(a) = self.active.as_mut() {
            a.renderer.scenery.extras = stands;
        }
    }

    /// The own body's stance (LOOK.md 13): what the zone says of it, except that its own
    /// script is shown from the prediction, a round trip sooner; and so is the place its
    /// swing lands, which is what a hand aims with. Returns the stance.
    fn own_stance(&mut self, predicted: &Predicted, seen: &Seen) -> u8 {
        let Some(o) = self.online.as_ref() else {
            return gm_core::sim::anim::IDLE;
        };
        let Some(c) = o.client.as_ref() else {
            return gm_core::sim::anim::IDLE;
        };
        let feet_under = Vec3::Z * Hull::Player.mins().z;
        let own_script = own_script_of(c);
        let own_anim = own_anim_of(c);
        if c.synced() {
            // The recipe its beats are drawn by: its running script's ability's.
            self.scene.effects.kit(&c.sheet.kit);
            if let (Some(s), Some((ability, _))) = (c.mover.script, own_script) {
                let of = crate::fx::Of::Kit(s.ability);
                let cast = cast_of(ability, predicted.dt);
                self.scene.effects.acting(OWN, of, cast);
            }
            let fighter = crate::fx::Fighter {
                key: OWN,
                feet: seen.centre + feet_under,
                // Under the eye in the first person, so the slash crosses the view.
                chest: crate::fx::chest_of(c.mover.crouched),
                yaw: c.mover.yaw,
                anim: own_anim,
                swing: own_script.and_then(|(ability, _)| swing_of(ability, predicted.dt)),
                side: crate::fx::Side::Own,
                health: Some(c.own_health.clamp(0, u16::MAX as i32) as u16),
            };
            // (A dead body carries nothing to see.)
            let mask = if c.own_alive {
                c.mover.statuses.mask()
            } else {
                0
            };
            self.scene.effects.fighter(&fighter, &mut self.scene.fx);
            self.scene
                .effects
                .carries(&fighter, mask, &mut self.scene.fx);
            let way = crate::fx::Way {
                carried: c.mover.dash.is_some(),
                on_ground: c.mover.mv.on_ground,
                vel: c.mover.mv.velocity,
            };
            self.scene.effects.moves(&fighter, way, &mut self.scene.fx);
        }
        own_anim
    }

    /// The own striker's hold (FEEL.md 3.6): on the frame whose ticks found the own blow's
    /// contact, while the own body is drawn in the swing (a hold never reaches into a
    /// recovery), its pose and the first person's view model are held for the blow's
    /// `hit_stop`. Nothing it does reaches the prediction or the frames sent.
    fn own_held(&mut self, predicted: &Predicted) {
        if !OWN_HOLD_ON_TEST || predicted.own_contact.is_none() {
            return;
        }
        let frame = self.frame_no();
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(c) = o.client.as_ref() else { return };
        if own_anim_of(c) != gm_core::sim::anim::SWING {
            return;
        }
        let span = o
            .own_blow
            .as_ref()
            .and_then(|b| c.sheet.kit.abilities.get(b.ability as usize))
            .and_then(|a| hit_stop_of(a, predicted.dt));
        if let Some(span) = span {
            o.view_hold.tell(span);
            if let Some(a) = self.active.as_mut() {
                a.avatars.hold(OWN, span);
            }
            Self::feel_line(frame, format_args!("hold own {span:.4} on its own test"));
        }
        // A heavy blow of the own hand jolts the view as it lands, with its hold.
        let heavy = o
            .own_blow
            .as_ref()
            .and_then(|b| c.sheet.kit.abilities.get(b.ability as usize))
            .is_some_and(|a| weight_of(a, predicted.dt).heavy);
        if heavy {
            o.impulse.add(JOLT_GIVEN);
        }
    }

    /// The own bolts in the air (LOOK.md 13.8): each is told what the zone says of its own
    /// (`heard_own_bolts`), and flies on; one whose drawn flight ended on the world or on
    /// a body this frame is heard there, this frame (FEEL.md 3.4).
    fn own_bolts(&mut self, dt: f32) {
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let Some(c) = o.client.as_ref().filter(|_| self.scene.effects.flying()) else {
            return;
        };
        // (The eye's row of the PVS, made only when a bolt is gone from the snapshots.)
        let (bsp, eye) = (&self.bsp, c.mover.eye());
        let row = std::cell::OnceCell::new();
        let in_sight = |p: Vec3| {
            let row = row.get_or_init(|| bsp.decompress_pvs(bsp.leaf_for_point(eye)));
            gm_bsp::Bsp::leaf_in_pvs(row, bsp.leaf_for_point(p))
        };
        heard_own_bolts(c, &mut self.scene.effects, dt, &in_sight);
        let bodies: Vec<_> = rpg_bodies_of(c)
            .iter()
            .map(|b| (b.id, b.capsule()))
            .collect();
        for at in self.scene.effects.fly(&solid!(self), &bodies) {
            self.sound.landed(at);
        }
    }

    /// A bolt the own body let go this frame flies from the hand at once (the zone's
    /// bolt shows a round trip later, well on its way).
    fn own_launches(&mut self, predicted: &Predicted, seen: &Seen) {
        let world = &solid!(self);
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let Some(c) = o.client.as_ref() else { return };
        let eye = seen.eye;
        for (action, tick) in predicted.own_actions.iter().zip(&predicted.own_ticks) {
            if let gm_core::sim::Action::Fire {
                ability,
                step,
                target,
                turn,
                ..
            } = action
                && let Some(ab) = c.sheet.kit.abilities.get(*ability as usize)
                && let Some(gm_core::vocab::Verb::Projectile(p)) =
                    ab.steps.get(*step as usize).map(|s| &s.verb)
            {
                let homes = self.settings.homing && c.sheet.kit.primary == Some(*ability);
                let bodies = rpg_bodies_of(c);
                // A gift goes to one of the own side, or is the caster's own (`online/gift.rs`).
                let feet = seen.centre + Vec3::Z * Hull::Player.mins().z;
                let cast = (p, *ability, *target);
                let gift = gift::own_gift(&mut self.scene.effects, c, world, cast, &bodies, feet);
                if gift == Some(None) {
                    continue;
                }
                let gift = gift.flatten();
                let named = bodies
                    .iter()
                    .find(|b| *target != 0 && b.id == *target)
                    .filter(|b| b.seen_from(world, c.mover.eye()));
                // From where the zone spawns it (`resolve_origin`): the weapon's offset in
                // the body's frame, else the eyes. Not the camera: in the third person
                // the eye of the body is well in front of it.
                let from = match p.spawn {
                    gm_core::vocab::Origin::Weapon { offset } => {
                        let (fwd, right) = gm_core::movement::yaw_vectors(c.mover.yaw);
                        eye + fwd * offset[0] + right * offset[1] + Vec3::Z * offset[2]
                    }
                    _ => eye,
                };
                // Where the zone sends it (MODES.md 5.3): led to its target when that is in
                // sight, at any distance, as the zone leads it; else along the body's
                // look. (Until 2026-10-08 the tracer always flew the
                // look's way, which in the RPG mode is the camera's: the director saw
                // the shard leave toward the camera's horizon while the zone's bolt
                // went for the dummy.)
                let led = named
                    .map(|b| {
                        let vel = seen
                            .others
                            .iter()
                            .find(|e| e.id == b.id)
                            .map_or(Vec3::ZERO, |e| e.vel);
                        let point = gm_core::sim::aim::lead(
                            from,
                            b.centre(),
                            vel,
                            p.speed,
                            p.gravity_scale,
                        );
                        (point - from).normalize_or_zero()
                    })
                    .filter(|d| d.length_squared() > 0.5);
                // (Turned by the spray so far, as the zone turns it: MODES.md 3.3.)
                let dir = led.unwrap_or_else(|| {
                    gm_core::sim::view_dir(c.mover.yaw + turn.0, c.mover.pitch - turn.1)
                });
                let shot = crate::fx::Shot {
                    tick: *tick,
                    from,
                    vel: dir * p.speed,
                    fall: gm_core::movement::MoveVars::QUAKE.gravity * p.gravity_scale,
                    radius: p.radius,
                    life: p.lifetime as f32 * predicted.dt,
                    pierce: p.pierce,
                    ink: crate::fx::By {
                        of: crate::fx::Of::Kit(*ability),
                        damage: Some(p.damage.dtype),
                        side: crate::fx::Side::Own,
                    },
                };
                if let Some(to) = gift {
                    self.scene.effects.launch(shot);
                    self.scene.effects.it_is_for(to);
                    continue;
                }
                let fps = c.sheet.kit.mode == gm_core::vocab::Mode::Fps;
                let (of, own) = (shot.ink.of, shot.ink.side);
                self.scene.effects.lets_fly(OWN, of, shot.vel, own, fps);
                if fps {
                    // The First Person style's flies from the eye (3.3), seen from the weapon.
                    let at = (*ability, *step);
                    let hand = from_hand(o.pack.as_ref(), c, at, p, (world, eye, dir));
                    self.scene.effects.launch_from_hand(shot, hand);
                } else {
                    self.scene.effects.launch(shot);
                }
                if p.damage.dtype == gm_core::vocab::DamageType::Pierce {
                    self.scene.effects.it_sticks();
                }
                if homes {
                    let look = gm_core::sim::view_dir(c.mover.yaw, c.mover.pitch);
                    let follows = named.copied().filter(|b| b.enemy).or_else(|| {
                        crate::rpg::Rpg::pick(world, c.mover.eye(), look, &bodies)
                            .filter(|b| b.enemy)
                    });
                    self.scene.effects.it_homes(follows.map(|b| b.id));
                }
                self.scene.effects.it_is_all();
            }
        }
    }

    /// An area the own body lets go out from itself (a breath, a burst round the feet) is
    /// seen on the tick the prediction lets it go, where the body is drawn and the way it
    /// faces, as its own bolt leaves the hand at once (LOOK.md 13.14, "At once"): the zone's
    /// area of it shows a round trip and the others' delay later, and then releases nothing
    /// more. One whose cast the zone turns out to have stopped before the tick it would
    /// have gone on (a stagger, a refusal the prediction did not know of) is taken away.
    fn own_areas(&mut self, predicted: &Predicted, seen: &Seen) {
        use gm_core::vocab::Verb;
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        let kit = &c.sheet.kit;
        let world = &solid!(self);
        for &(slot, began, acked) in &predicted.own_cut {
            let unsaid = kit.abilities.get(slot as usize).is_some_and(|ab| {
                ab.steps.iter().any(|s| {
                    matches!(&s.verb, Verb::AreaEffect(ae) if ae.from_the_body())
                        && gm_core::sim::tick_delta(acked, began.wrapping_add(s.at)) < 0
                })
            });
            if unsaid {
                let of = crate::fx::Of::Kit(slot);
                self.scene.effects.not_let_go(OWN, of);
            }
        }
        let feet = seen.centre + Vec3::Z * Hull::Player.mins().z;
        // What it puts on itself alone (LOOK.md 13.14) is the cast's own first tick.
        for (_, cast) in &predicted.own_casts {
            if let crate::sound::cues::OwnCast::Began(slot) = cast {
                // (Each nothing for a row that does not move the body so: `fx/blink.rs`,
                // `fx/moves.rs`.)
                let of = crate::fx::Of::Kit(*slot);
                self.scene.effects.blinks(OWN, of);
                self.scene.effects.sets_off(OWN, of);
            }
            if let crate::sound::cues::OwnCast::Began(slot) = cast
                && let Some(ab) = kit.abilities.get(*slot as usize)
                && ab.on_the_caster_alone()
                && cast_of(ab, predicted.dt) <= crate::fx::AT_ONCE
            {
                let place = crate::fx::recipes::Place {
                    body: true,
                    feet,
                    chest: crate::fx::chest_of(c.mover.crouched),
                    yaw: c.mover.yaw,
                    ..Default::default()
                };
                let (of, side) = (crate::fx::Of::Kit(*slot), crate::fx::Side::Own);
                self.scene.effects.on_himself(OWN, of, place, side);
            }
        }
        let mut shakes = false;
        for action in &predicted.own_actions {
            if let gm_core::sim::Action::Area { ability, step, .. } = action
                && let Some(ab) = kit.abilities.get(*ability as usize)
                && let Some(Verb::AreaEffect(ae)) = ab.steps.get(*step as usize).map(|s| &s.verb)
                && ae.from_the_body()
                && ae.delay == 0
            {
                // (Where the zone lays it: `resolve_origin`.)
                let at = match ae.origin {
                    gm_core::vocab::Origin::SelfFeet => feet,
                    gm_core::vocab::Origin::Ahead { distance } => {
                        gm_core::sim::floor_ahead(world, feet, c.mover.yaw, distance)
                    }
                    _ => seen.eye,
                };
                let (of, lies) = (crate::fx::Of::Kit(*ability), (at, c.mover.yaw));
                self.scene
                    .effects
                    .let_go(OWN, of, lies, ae.shape.extent(), ae.harmful());
                // (What is brought down on the ground so that bodies fall nods the view as a
                // heavy blow of the own hand does, FEEL.md 3.6; once, whoever it struck.)
                let falls =
                    |e: &gm_core::vocab::ApplyStatus| e.status == gm_core::vocab::Status::Knockdown;
                if matches!(ae.origin, gm_core::vocab::Origin::Ahead { .. })
                    && ae.effects.iter().any(falls)
                {
                    shakes = true;
                }
            }
        }
        if shakes && let Some(o) = self.online.as_mut() {
            o.impulse.add(JOLT_GIVEN);
        }
    }

    /// What carries an area of the own body's to where it aims (LOOK.md 13.14: Venom Cloud's
    /// arrow) leaves the hands on the tick the prediction lets it go, toward where the look
    /// meets the ground here; the zone's area says, a round trip later, where it truly lands.
    fn own_carried(&mut self, predicted: &Predicted, seen: &Seen) {
        use gm_core::vocab::{Origin, Verb};
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        let world = &solid!(self);
        for action in &predicted.own_actions {
            if let gm_core::sim::Action::Area { ability, step, .. } = action
                && let Some(ab) = c.sheet.kit.abilities.get(*ability as usize)
                && let Some(Verb::AreaEffect(ae)) = ab.steps.get(*step as usize).map(|s| &s.verb)
                && let Origin::Aim { range } = ae.origin
                && ae.delay > 0
            {
                let met = seen.eye + c.mover.view_dir() * range;
                let met = world.trace(Hull::Point, seen.eye, met).end;
                let down = world.trace(Hull::Point, met, met - Vec3::Z * 1024.0);
                let to = if down.start_solid { met } else { down.end };
                let of = crate::fx::Of::Kit(*ability);
                let side = crate::fx::Side::Own;
                self.scene.effects.carry(OWN, of, to, side);
            }
        }
    }

    /// The fires of the map: in every forge (ITEMS.md 6.6), on every campfire (SKILLS.md
    /// 5) and at every `gm_flame`, drawn every frame like the rest of the effects (LOOK.md
    /// 13.1: nothing is kept) by `fx::fire`: the coals' glow and embers, the flame and its
    /// smoke (LOOK.md 13.16).
    pub(super) fn fires(&mut self, eye: Vec3) {
        let t = self.clock.started.elapsed().as_secs_f32();
        // The forges' and the campfires' beds as the map was read, and its `gm_flame`s
        // (BUILDING.md, "Maps") where they stand (`fire::beds`).
        let beds = crate::fx::fire::beds(&self.forges, &self.campfires, &self.bsp.flames());
        crate::fx::fire::fires(&mut self.scene.fx, &beds, t, eye);
    }

    /// The own body's times of what it acts (MODELS.md 9.1): the running script's, as the
    /// prediction has it, a round trip before the zone says so.
    fn own_act(&mut self, dt: f32) {
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let acted = o.client.as_ref().and_then(|c| {
            let s = c.mover.script?;
            c.sheet.kit.abilities.get(s.ability as usize)
        });
        // The kit's ability is the pack's by its id: its key is the pack's.
        let key = acted
            .and_then(|ability| (ability.id.0 as usize).checked_sub(1))
            .and_then(|i| o.pack.as_ref()?.abilities.get(i))
            .map(|d| d.key.as_str());
        if let (Some(ability), Some(a)) = (acted, self.active.as_mut()) {
            a.avatars
                .acting(OWN, gm_model::anim::Act::of(ability, dt), key);
        }
    }

    /// The stance of somebody of the town at work (ITEMS.md 6.6): the smith, standing
    /// still as the zone says, hammers at his anvil on the client's clock, a blow every
    /// two seconds. Everyone else stands as the zone says.
    fn npc_anim(o: &Online, now: f32, id: u32, said: u8) -> u8 {
        use gm_core::sim::anim;
        if said != anim::IDLE {
            return said;
        }
        let smith = matches!(o.kinds.get(&id), Some(BodyKind::Creature { def })
            if o.pack.as_ref().and_then(|p| p.creatures.get(*def as usize)).is_some_and(|d| d.role == "smith"));
        if !smith {
            return said;
        }
        let t = (now + id as f32 * 0.37) % 2.0;
        if t < SMITHING.windup {
            anim::WINDUP
        } else if t < 0.7 {
            anim::SWING
        } else if t < 1.1 {
            anim::RECOVER
        } else {
            anim::IDLE
        }
    }

    /// The frame's effects drawn, the RPG mode's marks (MODES.md 5.5: where the body is
    /// going, and a glow round its target's feet in its side's colour), the numbers over the bodies, and the facings
    /// of the bodies no longer in sight forgotten.
    fn marks(&mut self, frame_dt: f32, predicted: &Predicted, seen: &Seen) {
        if let Some(o) = self.online.as_mut() {
            // A blow on a body the frame did not find (gone, or never in sight) says nothing.
            o.heals.clear();
        }
        self.scene.effects.draw(seen.camera, &mut self.scene.fx);
        self.fires(seen.camera);
        self.waters(seen.camera);
        self.scene_light(seen.camera);
        if predicted.rpg {
            let waits = self.rpg.waits_for_a_click(frame_dt);
            if let Some(goal) = self.rpg.walk {
                let feet = goal + Vec3::Z * Hull::Player.mins().z;
                self.scene.fx.wall(
                    feet,
                    10.0,
                    6.0,
                    [1.0, 0.85, 0.3, 0.6],
                    [1.0, 0.85, 0.3, 0.0],
                );
            }
            if let Some(t) = self.rpg.target
                && let Some(e) = seen.others.iter().find(|e| e.id == t)
            {
                let feet = e.pos + Vec3::Z * Hull::Player.mins().z;
                let team = match e.spawn {
                    SpawnInfo::Player { team, .. } => team,
                    _ => 0,
                };
                let side = self.online.as_ref().map(|o| side_of(o, t, team));
                let side = side.unwrap_or_default();
                let [r, g, b] = side.glow();
                self.scene
                    .fx
                    .wall(feet, 20.0, 4.0, [r, g, b, 0.7], [r, g, b, 0.0]);
                // Picked, and the player waits: that the next click is the blow stands over
                // its name (MODES.md 5.5).
                let own = self
                    .scene
                    .tags
                    .iter()
                    .rev()
                    .find(|tag| tag.at.truncate() == e.pos.truncate());
                let over = own.map(|tag| (tag.at, tag.dist));
                if let Some((at, dist)) = over.filter(|_| waits && side == BodySide::Foe) {
                    let row = match self.pointer.fingers.seen {
                        true => W::UiHudStrikeTouch,
                        false => W::UiHudStrike,
                    };
                    self.scene.tags.push(Tag {
                        of: Some(t),
                        at,
                        name: w(row).to_string(),
                        side: TagSide::Sign,
                        dist: dist + 0.1,
                        element: None,
                        health: None,
                        points: None,
                    });
                }
            }
        } else if let Some(t) = self.view.lock.on
            && let Some(e) = seen.others.iter().find(|e| e.id == t)
        {
            // The ring under whom the action style is locked on (MODES.md 16), as under
            // the Classic style's target.
            let feet = e.pos + Vec3::Z * Hull::Player.mins().z;
            let team = match e.spawn {
                SpawnInfo::Player { team, .. } => team,
                _ => 0,
            };
            let side = self.online.as_ref().map(|o| side_of(o, t, team));
            let [r, g, b] = side.unwrap_or_default().glow();
            self.scene
                .fx
                .wall(feet, 20.0, 4.0, [r, g, b, 0.7], [r, g, b, 0.0]);
        }
        self.scene.effects.end();
        self.scene.pops = self.scene.effects.numbers();
        // (The own body's facing is kept across a frame in the first person, where it
        // is not drawn: a switch of the viewport finds it where it was.)
        let drawn: HashSet<u32> = self
            .scene
            .bodies
            .iter()
            .map(|b| b.key)
            .chain([OWN])
            .collect();
        self.view.facings.retain(|k, _| drawn.contains(k));
    }

    /// Who stands between the third person's eye and the own body gives way to the view, as
    /// the own body does to an eye that is near it (MODES.md 14.3): by and by, and back.
    fn thin_out(&mut self, frame_dt: f32, seen: &Seen) {
        let thinned = &mut self.view.thinned;
        if seen.viewport != Viewport::Third {
            thinned.clear();
            return;
        }
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let part = 1.0 - (-frame_dt / THIN_SECS).exp();
        for b in self.scene.bodies.iter().filter(|b| b.key != OWN) {
            let size = super::looks::drawn_scale(o.pack.as_ref(), o.kinds.get(&b.key));
            let frame = crate::rpg::frame_of(b.frame);
            let body = gm_core::sim::capsule_at(b.origin, Hull::Player, frame, b.crouched);
            let to = self.view.rig.shows(seen.camera, &body.scaled(size));
            let now = thinned.entry(b.key).or_insert(1.0);
            *now += (to - *now) * part;
        }
        let here = |id: &u32| self.scene.bodies.iter().any(|b| b.key == *id);
        thinned.retain(|id, now| *now < 0.99 && here(id));
    }

    /// The own body as the viewport shows it: in the first person the view model
    /// (LOOK.md 6.4) and the camera with the recoil's punch; otherwise the own body
    /// posed by the server's animation state. Returns the camera.
    fn own_view(
        &mut self,
        frame_dt: f32,
        predicted: &Predicted,
        seen: &Seen,
        own_anim: u8,
    ) -> (Vec3, f32, f32) {
        // The share of the frame the own view model moves by: none while the own body is
        // held (FEEL.md 3.6), whichever viewport draws this frame.
        let moving = self
            .online
            .as_mut()
            .map_or(frame_dt, |o| o.view_hold.eat(frame_dt, own_anim));
        // The camera's jolt (FEEL.md 3.6): a knockdown's on its first frame drawn, then all
        // that is made by now, as angles turned after the camera's place is made; the frames
        // sent carry the aim made before it (`App::predict`).
        let jolt = match self.online.as_mut() {
            Some(o) => {
                let down = own_anim == gm_core::sim::anim::DOWN;
                if down && !o.was_down {
                    o.impulse.add(JOLT_DOWN);
                }
                o.was_down = down;
                o.impulse.angles()
            }
            None => (0.0, 0.0),
        };
        let jolt = if self.settings.jolt { jolt } else { (0.0, 0.0) };
        if jolt != (0.0, 0.0) {
            self.feel_note(format_args!("jolt yaw {:.3} pitch {:.3}", jolt.0, jolt.1));
        }
        match seen.viewport {
            Viewport::First => {
                self.own_view_model(frame_dt, moving, jolt, predicted, seen, own_anim)
            }
            _ => self.own_body(frame_dt, jolt, seen, own_anim),
        }
    }

    /// The view model (LOOK.md 6.4): the held prop in the frame's corner, with the
    /// stride's bob and a kick on a launch; a swing is carried across the view by the
    /// own stance, by `moving` seconds of the frame (a hold takes the rest, FEEL.md 3.6).
    /// Returns the camera with the recoil's punch (MODES.md 3.3).
    fn own_view_model(
        &mut self,
        frame_dt: f32,
        moving: f32,
        jolt: (f32, f32),
        predicted: &Predicted,
        seen: &Seen,
        own_anim: u8,
    ) -> (Vec3, f32, f32) {
        let eye = seen.eye;
        let fired = predicted
            .own_actions
            .iter()
            .any(|a| matches!(a, gm_core::sim::Action::Fire { .. }));
        let want = match own_anim {
            gm_core::sim::anim::WINDUP => -1.0,
            gm_core::sim::anim::SWING => 1.0,
            gm_core::sim::anim::RECOVER => 0.55,
            _ => 0.0,
        };
        let rate = if want == 0.0 { 9.0 } else { 34.0 };
        self.view.swing += (want - self.view.swing) * (moving * rate).min(1.0);
        if fired {
            self.view.kick = 1.0;
        }
        self.view.kick = (self.view.kick - frame_dt * 6.0).max(0.0);
        self.view.stride += predicted.own_travel / 64.0;
        // The hand is lit as the body is: by the map under the eye, or on land by the
        // sun on level ground and within a piece by the piece's own light (WORLD.md 8).
        let light = crate::avatars::light_at(&self.bsp, eye);
        #[cfg(not(target_arch = "wasm32"))]
        let light = self
            .land
            .as_ref()
            .map_or(light, |land| land.body_light_at(seen.centre));
        let Some(o) = self.online.as_ref() else {
            return (eye, self.sim.yaw, self.sim.pitch);
        };
        let Some(c) = o.client.as_ref() else {
            return (eye, self.sim.yaw, self.sim.pitch);
        };
        // The gun mode's hand is known here before the zone says so. A weapon on the
        // back (LOOK.md 6.7) is not in the view: the hand is empty.
        let own_look = o.looks.get(&c.my_id).copied().unwrap_or_default();
        let key = match gun_hand_prop(&self.content, o.pack.as_ref(), c) {
            Some(key) => Some(key),
            None if own_look.sheathed => None,
            None => o.props.get(own_look.held as usize).cloned(),
        };
        let reload = reload_progress(c);
        let on_ground = c.mover.mv.on_ground;
        let Some(mut body) = self.own_drawn(own_anim, self.sim.yaw, seen.centre) else {
            return (eye, self.sim.yaw, self.sim.pitch);
        };
        body.prop = key.and_then(|key| prop_of(&mut self.content, self.active.as_mut(), &key));
        // (Not while the scope is up, MODES.md 3.2.)
        let shown = body.prop.is_some() && !self.input.scoped;
        self.view.model = shown.then_some(ViewModel {
            body,
            eye,
            yaw: self.sim.yaw + self.view.punch.0 + jolt.0,
            pitch: self.sim.pitch - self.view.punch.1 + jolt.1,
            stride: if on_ground { self.view.stride } else { 0.0 },
            kick: self.view.kick,
            swing: self.view.swing,
            reload,
            light,
        });
        (
            eye,
            self.sim.yaw + self.view.punch.0 + jolt.0,
            (self.sim.pitch - self.view.punch.1 + jolt.1).clamp(-89.0, 89.0),
        )
    }

    /// The own body as it is drawn, in the third person whole and in the first by its arms:
    /// its look, what it wears and what its hands hold, in the stance `anim`, turned to `yaw`.
    fn own_drawn(&mut self, anim: u8, yaw: f32, origin: Vec3) -> Option<Body> {
        let o = self.online.as_ref()?;
        let c = o.client.as_ref()?;
        let build = &c.sheet.build;
        let look = o.looks.get(&c.my_id).copied().unwrap_or_default();
        let frame = gm_model::rig::frame_index(build.frame);
        // (Nobody until its look is here, as with every other body: `not_itself_yet`.)
        let key = body_key(o.pack.as_ref(), build.body);
        if self.content.look_to_come(key, frame) {
            return None;
        }
        let worn = worn_overlay(
            &mut self.content,
            self.active.as_mut(),
            &o.props,
            look,
            body_key(o.pack.as_ref(), build.body),
            frame,
        );
        Some(Body {
            key: OWN,
            origin,
            yaw,
            // (The RPG body looks where its frames do, as everybody else sees it, and not
            // down with the camera.)
            pitch: if c.sheet.kit.mode == gm_core::vocab::Mode::Rpg {
                self.view.aim.1
            } else {
                self.sim.pitch
            },
            anim,
            body: build.body,
            named: None,
            // The own body squats from the first frame of a crouch under way, as its eye
            // begins to sink; others see it stand until it is done, as its hitbox does
            // (MODES.md 12).
            crouched: c.mover.crouched || c.mover.duck > 0.0,
            frame,
            status: c.mover.statuses.mask(),
            model: o.names.get(&c.my_id).and_then(|n| n.2),
            distance: 0.0,
            lit: self.scene.effects.flash(OWN),
            tint: self.scene.effects.tint(OWN),
            prop: held_prop(&mut self.content, self.active.as_mut(), &o.props, look),
            off: off_prop(&mut self.content, self.active.as_mut(), &o.props, look),
            worn: worn.0,
            hide: worn.1,
            patches: worn.2,
            sheathed: look.sheathed,
        })
    }

    /// The own body, posed by the server's animation state. It faces where the mover
    /// does while a turn holds it (toward its target for a target-action, MODES.md 5.3;
    /// the magnet's turn, 4.2) and the camera's way otherwise; an RPG body is free of the
    /// camera between actions (MODES.md 5.1): it stands the way it last went or was
    /// turned, where until 2026-10-08 it swung round with the orbit (the director).
    fn own_body(
        &mut self,
        frame_dt: f32,
        jolt: (f32, f32),
        seen: &Seen,
        own_anim: u8,
    ) -> (Vec3, f32, f32) {
        // (The jolt turns the camera about its own place: FEEL.md 3.6.)
        let camera = (
            seen.camera,
            self.sim.yaw + jolt.0,
            (self.view.pitch + jolt.1).clamp(-89.0, 89.0),
        );
        let Some(o) = self.online.as_ref() else {
            return camera;
        };
        let Some(c) = o.client.as_ref() else {
            return camera;
        };
        let ahead = self.rpg.turned(c.mover.eye()).unwrap_or(self.sim.yaw);
        let (look, free) = facing::own_look(&c.mover, c.sheet.kit.mode, ahead);
        // Locked on (MODES.md 16), a Classic body looks at whom the view is held on, and
        // goes round it sideways as the action style's does.
        let free = free && !self.view.lock.holds;
        // (In the air it goes where it jumped, whatever is held.)
        let wish = if c.mover.mv.on_ground {
            self.view.wish
        } else {
            Vec3::ZERO
        };
        let velocity = c.mover.mv.velocity;
        let travel = self.view.course.travel(wish, velocity, frame_dt);
        let facing = self
            .view
            .facings
            .entry(OWN)
            .or_insert_with(|| Facing::first(look, travel, own_anim, free));
        let stance = facing.stance(own_anim, travel, frame_dt);
        let yaw = facing.turn(look, travel, stance, free, frame_dt);
        crate::trace::told(OWN, || "own".into(), look, c.mover.mv.velocity);
        let leap = self.scene.effects.leaping(OWN, stance);
        let stance = leapt(leap, o.pack.as_ref(), self.active.as_mut(), OWN).unwrap_or(stance);
        if let Some(body) = self.own_drawn(stance, yaw, seen.centre) {
            self.scene.bodies.push(body);
        }
        camera
    }

    /// The other bodies as the RPG mode reads them (`rpg_bodies_of`).
    pub(super) fn rpg_bodies(&self) -> Vec<crate::rpg::Body> {
        let Some(o) = &self.online else {
            return Vec::new();
        };
        let bodies = |c| rpg_bodies_of(c);
        o.client.as_ref().map_or_else(Vec::new, bodies)
    }

    /// The item bar (LOOK.md 3.2): asked of the hub once the zone's content is here, and
    /// taken from the inventory screen while it is up (a drag there arranges it).
    pub(super) fn poll_bar(&mut self) {
        let wanted = self.online.as_ref().is_some_and(|o| o.bar_wanted);
        if wanted && let Some((hub, session, character)) = self.owner() {
            let ask = hub.call(PlayerRequest::Econ {
                session,
                character,
                op: gm_hub_proto::player::PlayerEcon::Bar,
            });
            if let Some(o) = &mut self.online {
                o.bar_wanted = false;
                o.bar_ask = Some(ask);
            }
        }
        let Some(o) = &mut self.online else { return };
        if let Some(answer) = o.bar_ask.as_ref().and_then(|p| p.take()) {
            o.bar_ask = None;
            match answer {
                Ok(gm_hub_proto::player::PlayerResponse::Econ(
                    gm_hub_proto::player::PlayerEconReply::Bar(cells),
                )) => o.bar = cells,
                other => log::warn!("the item bar was not read: {other:?}"),
            }
        }
        let counts = o.client.as_ref().map(|c| c.mover.bar);
        let spent = counts.and_then(|counts| o.spent.saw(counts, Instant::now()));
        if let (Some(bag), Some(at)) = (&mut self.screens.bag, spent) {
            bag.spent(at);
        }
        if let Some(cells) = self.screens.bag.as_ref().and_then(|b| b.bar())
            && cells != o.bar.as_slice()
        {
            o.bar = cells.to_vec();
        }
    }
}

/// Who a body is in a trace: its name, or what it is and whose.
fn trace_name(o: &Online, id: u32) -> String {
    match o.kinds.get(&id) {
        Some(BodyKind::Creature { def }) => o
            .pack
            .as_ref()
            .and_then(|p| p.creatures.get(*def as usize))
            .map_or_else(|| format!("creature {def}"), |c| c.key.clone()),
        Some(BodyKind::Companion { .. }) => format!("companion {}", name_of(o, id)),
        _ => name_of(o, id),
    }
}

/// A toast's tone for an answer: a gain, or a refusal.
fn tone_of(good: bool) -> Tone {
    if good { Tone::Good } else { Tone::Bad }
}

mod gift;

#[cfg(test)]
mod strike;

#[cfg(test)]
mod stamp {
    use super::reckoned_tick;

    /// The stamps a word of tick `m` gets, the old way and the new (FEEL.md 3 rule 5), from a
    /// client that sees what came at its frames' polls (`fps`, its first poll at `phase` of a
    /// frame): the zone sends a tick's words, then its snapshot, each `lat` on its way;
    /// snapshot `k` comes `late(k)` later still, or never when `lost(k)`. The old stamp is the
    /// newest snapshot's tick at the word's poll; the new one reckons the ticks from the poll
    /// that took that snapshot to the poll before the word's (`stamp_of`).
    fn stamps(
        m: u32,
        dt: f64,
        (fps, phase): (f64, f64),
        lost: impl Fn(u32) -> bool,
        late: impl Fn(u32) -> f64,
    ) -> (u32, u32) {
        let lat = 0.040;
        let frame = 1.0 / fps;
        let poll = |at: f64| ((at - phase) / frame).ceil() * frame + phase;
        let came = m as f64 * dt + lat - 1e-4;
        let polled = poll(came);
        let (newest, taken) = (0..m)
            .filter(|&k| !lost(k))
            .map(|k| (k, poll(k as f64 * dt + lat + late(k))))
            .filter(|&(_, at)| at <= polled)
            .max_by_key(|&(k, _)| k)
            .expect("a snapshot came before");
        let since = (polled - frame - taken).max(0.0);
        (newest, reckoned_tick(newest, since as f32, dt as f32))
    }

    /// FEEL.md 3 rule 5 (since 2026-12-25, AP6b; RAF1's follow-up): a word is stamped with
    /// the zone's tick as the client reckons it when the word comes, not with the newest
    /// snapshot's: never past the word's own tick, never earlier than the newest snapshot's,
    /// at 30, 60 and 144 frames a second, 64 and 20 ticks, every phase of the frame. With one
    /// to seven snapshots lost before the word the old stamp is early by as many ticks and
    /// more, the new one by a frame's poll or two at most; with every snapshot from three
    /// ticks before the word on 50 to 200 ms late the same; with every snapshot late alike
    /// nothing tells the client, and both are as early.
    #[test]
    fn a_word_is_stamped_with_the_zone_s_tick_as_reckoned_when_it_comes() {
        let (mut early_old, mut early_new, mut cases) = (0u32, 0u32, 0u32);
        for hz in [64u32, 20] {
            let dt = 1.0 / hz as f64;
            for fps in [30.0, 60.0, 144.0] {
                for p in 0..7 {
                    let at = (fps, p as f64 / (7.0 * fps));
                    for m in 200..232u32 {
                        let fair = stamps(m, dt, at, |_| false, |_| 0.0);
                        assert!(
                            fair.1 <= m && fair.0 <= fair.1,
                            "{hz} Hz {fps} fps: {fair:?}"
                        );
                        for n in 1..=7u32 {
                            let (old, new) =
                                stamps(m, dt, at, |k| (m - n..m).contains(&k), |_| 0.0);
                            assert!(
                                old <= new && new <= m,
                                "{hz} Hz {fps} fps {n} lost: {old} {new}"
                            );
                            cases += 1;
                            early_old += m - old;
                            early_new += m - new;
                        }
                        for lag in [0.05, 0.12, 0.2] {
                            let from = m - 3;
                            let (old, new) =
                                stamps(m, dt, at, |_| false, |k| if k >= from { lag } else { 0.0 });
                            assert!(
                                old <= new && new <= m,
                                "{hz} Hz {fps} fps {lag} s: {old} {new}"
                            );
                            cases += 1;
                            early_old += m - old;
                            early_new += m - new;
                        }
                        let (old, new) = stamps(m, dt, at, |_| false, |_| 0.06);
                        assert!(old <= new && new <= m);
                    }
                }
            }
        }
        println!(
            "stamps: {cases} words after a hole or a lag: early by {early_old} ticks in all the \
             old way, {early_new} the new"
        );
        assert!(early_new * 3 < early_old, "{early_new} against {early_old}");
    }
}
