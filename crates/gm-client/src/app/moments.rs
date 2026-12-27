//! What the game says at its moments (CLIENT.md 4.8): the zone's words about a stage, an
//! unlock and the own death made into the facts of a card or a banner (`crate::cards`), and
//! the cards' answers. Nothing here decides a rule: what counted, what was paid and what was
//! opened is as the zone says it. The rite's half is `altar.rs` (and the scene it is shown by, `scene.rs`), the death's
//! `own_death.rs`.

mod altar;
mod own_death;
mod scene;
mod squad;

use super::*;
use crate::cards::later::{self, Later, Now, Tell};
use crate::cards::{self, Blows, CardAction, Rise, Who, death, pay, result, rite, unlock};
use crate::notice::{Banner, CARD_DEATH, CARD_RESULT, CARD_RITE, Card, Notices, Tone};
use gm_core::build::opens;
use gm_core::sim::RESPAWN_MS;
use gm_core::vocab::{DamageType, Status};
use gm_net::control::{ARRIVAL, Death, Delivery, Journey, RITE, RiteCard, TrialResult};
use gm_words::{W, find, say, w};

/// How long a pass that opens a cell waits for the word of what sits in it, before the card
/// says the pass alone. (The two come in one breath of the zone's.)
const UNLOCK_WAIT_SECS: f32 = 2.0;
/// A result is read out of a fight: its card, which takes the pointer and the keys, waits
/// until no fight one is in goes on and nothing was struck either way for this long.
const CALM_SECS: f32 = 2.5;
/// After a death the own body is still standing in the snapshots that are on their way: it
/// counts as up again once it was seen down, or this long after.
const DOWN_SEEN_SECS: f32 = 1.5;
const DEATH_LINE: &str = "death";
/// How long what a fight gave is kept for the card of its stage: it is told as the fight
/// ends, the verdict once the hub has the pass.
const DROPPED_SECS: f32 = 30.0;

/// The cells of the bar a stage's pass opens (the rite's is the rite's own to tell).
const CELLS: u8 = opens::SECOND | opens::SPELL;

/// The own death, until the body stands again.
struct Fallen {
    card: Option<Card>,
    at: f32,
    seen_down: bool,
}

/// What the moments keep of a zone between messages.
#[derive(Default)]
pub(super) struct Moments {
    /// The last blows on the own body.
    blows: Blows,
    /// A pass fought alone whose cell is told of next: its banner says both.
    waits: Option<(result::Facts, f32)>,
    /// What the last fight gave (its encounter, in words, when).
    dropped: Option<(String, pay::Dropped, f32)>,
    /// Results whose cards wait for calm.
    later: Later,
    /// When the own body last struck or was struck.
    struck: f32,
    /// The rite was performed: the form its Essence took and the weapon it woke in, until
    /// the word of the signature's cell comes and the banner is made of both.
    bound: Option<(Option<u16>, String)>,
    /// It was the one late waking: the build had been bound before.
    late: bool,
    /// A scene the zone plays to this client (docs/SCENES.md 6).
    scene: Option<scene::Watched>,
    /// The own death whose body is not up yet.
    fallen: Option<Fallen>,
    /// The encounters the own body is in, and when the last one ended: one that is on holds
    /// its dead.
    fights: Vec<String>,
    fight_over: f32,
    /// When a creature's blow at the body was last under way.
    swung: Option<f32>,
}

impl Moments {
    /// A creature that fights swings at the own body now.
    pub(super) fn swung(&mut self, now: f32) {
        self.swung = Some(now);
    }

    /// Seconds since one did.
    pub(super) fn since_swung(&self, now: f32) -> Option<f32> {
        self.swung.map(|at| (now - at).max(0.0))
    }

    /// An encounter the own body is in goes on.
    pub(super) fn fight_on(&self) -> bool {
        !self.fights.is_empty()
    }

    fn fell(&mut self, card: Option<Card>, at: f32) {
        self.fallen = Some(Fallen {
            card,
            at,
            seen_down: false,
        });
    }

    fn rises(&mut self, notices: &mut Notices, alive: bool, now: f32) -> Option<(bool, Rise)> {
        let fallen = self.fallen.as_mut()?;
        fallen.seen_down |= !alive;
        let has_card = fallen.card.is_some();
        if alive && (fallen.seen_down || now - fallen.at > DOWN_SEEN_SECS) {
            // A new life: its blows are its own.
            self.blows.clear();
            self.fallen = None;
            notices.withdraw(DEATH_LINE);
            return Some((has_card, Rise::Up));
        }
        let rise = if self.fights.is_empty() {
            let from = fallen.at.max(self.fight_over);
            Rise::In(RESPAWN_MS as f32 / 1000.0 - (now - from))
        } else {
            Rise::AfterFight
        };
        Some((has_card, rise))
    }
}

impl App {
    /// An encounter the own body is in is engaged: the HUD's lock of a fight, and the
    /// music's danger round (MUSIC.md 11).
    pub(super) fn in_fight(&self) -> bool {
        !self.screens.moments.fights.is_empty()
    }

    /// Seconds since the client started: the lanes' own clock.
    fn seconds(&self) -> f32 {
        self.clock.started.elapsed().as_secs_f32()
    }

    /// The same of the game (`GameClock`): what the zone counts in its ticks (how long one
    /// lies dead, how long a fight has rested) ends here when it ends there.
    fn game_seconds(&self) -> f32 {
        self.clock.game.secs()
    }

    /// A card has the slot and is drawn: it has the pointer and the keys.
    pub(super) fn card_up(&self) -> bool {
        // (A card that was up when a scene began waits under it, and comes after.)
        let watching = self.screens.moments.watching();
        self.screens.notices.card_up().is_some()
            && !self.screens.chat.open
            && self.in_zone()
            && !watching
    }

    /// The name of the card that is up, as a screen's.
    pub(super) fn card_name(&self) -> Option<&'static str> {
        let card = self.screens.notices.card_up().filter(|_| self.card_up())?;
        self.screens.cards.name(card)
    }

    /// The zone was left: its cards go, and what was kept for them.
    pub(super) fn clear_moments(&mut self) {
        // (Taken from the altar in the middle of the rite: its banner is told where he comes to.)
        self.scene_ends();
        for card in self.screens.cards.all() {
            self.screens.notices.answer(card);
        }
        self.screens.cards.clear();
        self.screens.moments = Moments::default();
    }

    /// What a card asked for.
    pub(super) fn card_act(&mut self, card: Card, action: CardAction) {
        let open = match action {
            CardAction::None => return,
            // The card waits for the answer.
            CardAction::Bind(item) => {
                self.bind(item);
                return;
            }
            CardAction::Done => None,
            CardAction::Open(action) => keys::screen_key(action),
        };
        // The cell a stage opened was lit as the word came, behind the card that told of it:
        // it is lit for its seconds from here on, when it can be seen.
        if let Some(cell) = self.screens.cards.opened(card) {
            self.hud_unlocked(cell);
        }
        self.squad_met(card);
        let stage = self.screens.cards.stage_of(card).map(str::to_string);
        self.screens.notices.answer(card);
        self.screens.cards.forget(card);
        // (With another card behind it the window waits to be asked for again.)
        match open.filter(|_| !self.capturing()) {
            // The journey's map, on the stage the card was about.
            Some(Key::Journey) => self.open_journey_map(stage.as_deref()),
            Some(key) => self.ui_key(key),
            None => {}
        }
    }

    // ---------- the journey ----------

    /// Where the character stands on its journey, as the zone last said.
    fn journey(&self) -> Option<&Journey> {
        self.online.as_ref()?.hud.journey.as_ref()
    }

    /// The trials the character has passed.
    fn passed(&self) -> &[String] {
        self.journey().map_or(&[], |j| j.passed.as_slice())
    }

    /// `FromZone::Journey`, before the HUD takes it: the first stage passes with the first
    /// blow landed, which is no fight and has no verdict (START.md 5). It is said here, in a
    /// line; the tracker has the next one.
    pub(super) fn on_journey_step(&mut self, now: &Journey) {
        let has = |j: &Journey| j.passed.iter().any(|t| t == ARRIVAL);
        // (A new character's journey is not told before it changes: what tells its first
        // blow from a login of one long arrived is the blow.)
        let struck = self.online.as_ref().is_some_and(|o| o.hud.struck);
        if struck && has(now) && !self.journey().is_some_and(has) {
            let said = |field| find("stage", ARRIVAL, field).unwrap_or_default();
            let banner = Banner::news(said("done"), said("said"));
            self.screens.notices.banner("result.arrival", banner);
        }
    }

    /// `FromZone::Loot`: what a fight gave, in words, for the card of its stage.
    pub(super) fn fight_gave(&mut self, encounter: &str, dropped: pay::Dropped) {
        let now = self.seconds();
        self.screens.moments.dropped = Some((encounter.to_string(), dropped, now));
        if let Some(o) = self.online.as_mut() {
            o.hud.smith.again();
        }
    }

    /// `FromZone::TrialResult`: a stage passed or not, for the first time, is a card; one
    /// passed again is a line. A stage passed alone that opens a cell has nothing to tell of
    /// who did what: it is said by the unlock's banner.
    pub(super) fn on_trial_result(&mut self, r: TrialResult) {
        let Some(pack) = self.online.as_ref().and_then(|o| o.pack.as_ref()) else {
            return;
        };
        let Some((_, stage)) = pack.stage_of(&r.key) else {
            self.on_role_trial(&r);
            return;
        };
        let known = self.passed().contains(&r.key);
        if r.passed && !r.first {
            let name = find("stage", &stage.key, "name").unwrap_or(&stage.name);
            let line = say(W::StagecardAgainDone, &[("stage", name.into())]);
            let id = format!("result.{}", stage.key);
            let why = pay::Pay::of(&r, stage, None, None).sentences().join(" ");
            self.screens.notices.toast_from(&id, Tone::Good, line, why);
            return;
        }
        if !r.passed && known {
            return;
        }
        let alone = r.passed && r.side.len() <= 1 && stage.opens & CELLS != 0;
        let Some(facts) = self.result_facts(&r) else {
            return;
        };
        if alone {
            let until = self.seconds() + UNLOCK_WAIT_SECS;
            self.screens.moments.waits = Some((facts, until));
            return;
        }
        self.screens.moments.later.wait(facts);
    }

    /// A role's trial against the Warden (COMPANIONS.md 11): for the bound, and one line. A
    /// newcomer who has just felled him is not told of four tests nobody spoke of.
    fn on_role_trial(&mut self, r: &TrialResult) {
        if !self.journey().is_some_and(|j| j.bound) {
            return;
        }
        let name = find("trial", &r.key, "name").unwrap_or_default();
        let trial = [("trial", name.into())];
        let id = format!("trial.{}", r.key);
        let (tone, line) = if r.passed {
            (Tone::Good, say(W::TrialcardPassed, &trial))
        } else {
            (Tone::Plain, say(W::TrialcardFailed, &trial))
        };
        let why = r.failure.map(result::why_not).unwrap_or_default();
        self.screens.notices.toast_from(&id, tone, line, why);
    }

    /// What the card of a stage's verdict says.
    fn result_facts(&self, r: &TrialResult) -> Option<result::Facts> {
        let o = self.online.as_ref()?;
        let pack = o.pack.as_ref()?;
        let trial = pack.trials.iter().find(|t| t.key == r.key);
        let now = self.seconds();
        let dropped = self.screens.moments.dropped.as_ref();
        let dropped = dropped.filter(|(encounter, _, at)| {
            now - at < DROPPED_SECS && trial.is_some_and(|t| &t.encounter == encounter)
        });
        let looks = crate::bag::ItemLooks {
            manifest: self.content.manifest.as_ref(),
            ..Default::default()
        };
        let around = result::Around {
            pack,
            passed: self.passed(),
            here: &o.zone_name,
            now,
            dropped: dropped.map(|(_, dropped, _)| dropped),
            kit: looks.icon_of(pay::KIT),
            held: o
                .bar
                .iter()
                .position(|cell| cell.as_deref() == Some(pay::KIT))
                .and_then(|cell| Some(*o.client.as_ref()?.mover.bar.get(cell)?)),
        };
        result::Facts::of(r, &around)
    }

    /// How things stand: a card takes the pointer and the keys.
    fn around(&self) -> Now {
        let m = &self.screens.moments;
        let client = self.online.as_ref().and_then(|o| o.client.as_ref());
        if !m.fights.is_empty() || m.watching() || !client.is_some_and(|c| c.own_alive) {
            Now::Busy
        } else if self.game_seconds() - m.struck > CALM_SECS {
            Now::Calm
        } else {
            Now::Soon
        }
    }

    /// The results that wait: news while a fight goes on, cards when it is calm.
    fn later_frame(&mut self) {
        let now = self.around();
        for tell in self.screens.moments.later.step(now) {
            // What was said before of the same stage goes: the skill's word came after it,
            // or the card says it all.
            let notices = &mut self.screens.notices;
            match tell {
                Tell::News(id, banner) => {
                    notices.withdraw(&id);
                    match banner.icon {
                        Some(_) => notices.unlock(&id, *banner),
                        None => notices.banner(&id, *banner),
                    }
                }
                Tell::Card(facts) => {
                    notices.withdraw(&later::news_id(&facts.stage));
                    self.raise_result(*facts);
                }
            }
        }
    }

    fn raise_result(&mut self, facts: result::Facts) {
        let pay = facts.pay.sentences().join(" ");
        let mut said = vec![facts.title.as_str(), &pay, &facts.why];
        said.retain(|line| !line.is_empty());
        let said = said.join(w(W::RulesJoin));
        // One of the same stage behind another card is old news.
        if let Some(before) = self.screens.cards.result_of(&facts.stage) {
            self.screens.notices.answer(before);
            self.screens.cards.forget(before);
        }
        let id = format!("result.{}", facts.stage);
        let card = self.screens.notices.card(&id, CARD_RESULT, said);
        self.screens
            .cards
            .hold(card, cards::Body::Result(Box::new(facts)));
    }

    /// `FromZone::Trial`, right after the verdict: its sentence is the log's, but for a
    /// first pass whose coin went elsewhere (a stage pays an account once): there it is the
    /// zone's word on that, and stands where the pay would.
    pub(super) fn on_trial(&mut self, key: &str, name: &str, passed: bool, detail: &str) {
        log::info!("trial {name}: passed {passed}: {detail}");
        let m = &mut self.screens.moments;
        let waiting = m.waits.iter_mut().map(|(facts, _)| facts);
        let told = waiting
            .chain(m.later.facts())
            .chain(self.screens.cards.results())
            .find(|facts| facts.trial == key && facts.pay.owed);
        if let Some(facts) = told.filter(|_| passed) {
            facts.pay.told(detail);
        }
    }

    /// `FromZone::Unlocked`: a pass opened a cell of the kit. On the stage's own card while
    /// that is there, else a banner of its own.
    pub(super) fn on_unlocked(&mut self, stage: &str, cell: u8, ability: Option<u16>) {
        if stage == RITE {
            self.rite_unlocked(cell, ability);
            return;
        }
        let manifest = self.content.manifest.as_ref();
        let icon = |key: &str| manifest.and_then(|m| m.ability(key)?.icon.clone());
        let Some(o) = &self.online else { return };
        let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
            return;
        };
        let Some(facts) = unlock::Facts::of(cell, ability, pack, &c.sheet.kit, icon) else {
            return;
        };
        log::info!("unlocked at {stage}: {}", facts.name);
        let m = &mut self.screens.moments;
        if let Some(card) = self
            .screens
            .cards
            .results()
            .find(|card| card.stage == stage && card.unlock.is_none())
        {
            card.unlock = Some(facts);
            return;
        }
        if m.later.unlocked(stage, &facts) {
            return;
        }
        // The pass it came with, if that waited for this word: fought alone, it is all said
        // by the banner. (No verdict is there: the skill alone is news.)
        let id = later::news_id(stage);
        let banner = match m.waits.take_if(|(pass, _)| pass.stage == stage) {
            Some((mut pass, _)) => {
                pass.unlock = Some(facts);
                pass.news()
            }
            None => facts.banner(String::new(), String::new()),
        };
        self.screens.notices.unlock(&id, banner);
    }

    // ---------- every frame ----------

    /// Before the lanes are drawn: what everybody in sight is doing (whose blow the next one
    /// is), a pass whose unlock never came, and when the own body gets up.
    pub(super) fn moments_frame(&mut self) {
        let (now, game) = (self.seconds(), self.game_seconds());
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        let alive = c.own_alive;
        for body in c.tracks().keys() {
            self.screens.moments.blows.told(*body, c, game);
        }
        self.way_on();
        self.smith_asks();
        if let Some((facts, _)) = self
            .screens
            .moments
            .waits
            .take_if(|(_, until)| now >= *until)
        {
            self.screens.moments.later.wait(facts);
        }
        self.later_frame();
        let s = &mut self.screens;
        if let Some((true, rise)) = s.moments.rises(&mut s.notices, alive, game)
            && let Some(facts) = s.cards.death()
        {
            facts.rise = rise;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notice::Lane;

    fn told(notices: &Notices) -> usize {
        let up = notices.shown(Lane::Toast);
        up.filter(|(n, _)| n.id == DEATH_LINE).count() + notices.waiting(Lane::Toast)
    }

    /// The seconds of the own death's card reach nothing as the zone stands the body up again,
    /// at 1.0, at 0.7 and through a change to it and back while one lies there: the zone
    /// counts `RESPAWN_MS` in its ticks.
    #[test]
    fn the_respawn_s_seconds_end_on_the_zone_s_tick() {
        use crate::app::pace::{GameClock, Paces, tick_secs};
        const LATENCY: f32 = 0.040;
        let rate = TickRate::COMBAT;
        for (paces, slack) in [
            (Paces(&[(0.0, 1.0)]), 0.0),
            (Paces(&[(0.0, 0.7)]), 0.0),
            // (A change is known a trip late: a third of the trip each way at most.)
            (Paces(&[(0.0, 1.0), (1.7, 0.7), (3.1, 1.0)]), 0.3 * LATENCY),
        ] {
            let falls = 60;
            let rises = falls + rate.ms_to_ticks(RESPAWN_MS);
            // By the wall: when a tick is run, and what is known of it a trip later.
            let (mut ticks, mut wall) = (Vec::new(), 0.0f32);
            while ticks.len() <= rises as usize {
                ticks.push(wall);
                wall += tick_secs(rate, paces.at(wall));
            }
            let came = |tick: u32, now: f32| ticks[tick as usize] + LATENCY <= now;
            let mut clock = GameClock::new(Instant::now());
            let (mut m, mut notices) = (Moments::default(), Notices::default());
            let (mut fell, mut left) = (false, f32::NAN);
            let frame_dt = 1.0 / 60.0;
            for frame in 0.. {
                let now = frame as f32 * frame_dt;
                clock.frame(frame_dt, paces.at(now - LATENCY - frame_dt));
                if !fell && came(falls, now) {
                    fell = true;
                    m.fell(None, clock.secs());
                }
                let alive = !fell || came(rises, now);
                match m.rises(&mut notices, alive, clock.secs()) {
                    Some((_, Rise::In(secs))) => left = secs,
                    Some((_, Rise::Up)) => break,
                    _ => assert!(!fell),
                }
            }
            // (The last it said, a frame before the body stood.)
            let room = 2.0 * frame_dt + rate.dt() + slack;
            assert!(left.abs() <= room, "{:?}: {left} s left", paces.0);
        }
    }

    #[test]
    fn who_killed_one_is_said_until_one_gets_up_and_no_longer() {
        for window in [true, false] {
            let (mut m, mut notices) = (Moments::default(), Notices::default());
            let free = |_: Lane| !window;
            notices.toast_here(DEATH_LINE, Tone::Bad, "Jelena killed you.");
            m.fell(None, 10.0);
            let mut step = |alive: bool, now: f32| {
                let rise = m.rises(&mut notices, alive, now);
                notices.tick(0.1, free);
                (rise, told(&notices))
            };
            for (alive, now) in [(true, 10.1), (false, 10.3), (false, 12.9)] {
                let (rise, told) = step(alive, now);
                assert!(matches!(rise, Some((false, Rise::In(_)))), "{rise:?}");
                assert_eq!(told, 1, "window {window}: while one lies there");
            }
            assert_eq!(step(true, 13.1), (Some((false, Rise::Up)), 0));
            assert_eq!(step(true, 33.0), (None, 0));
            assert_eq!(notices.take_said(), ["Jelena killed you."]);
        }
    }
}
