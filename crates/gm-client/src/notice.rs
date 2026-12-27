//! The game speaking (CLIENT.md 4.7): one queue of notices and five lanes to show them in.
//!
//! | Lane | Where | Shows | Life |
//! |---|---|---|---|
//! | card | the middle, the world dimmed | a card its owner draws in the slot | until answered |
//! | banner | upper middle | one at a time, four waiting | 5 s; a place's name 3 s, an unlock 8 s |
//! | teaching | over the hotbar | one lesson | until done, or 20 s |
//! | prompt | under the aim | the thing in reach: key, name, what it does | while set |
//! | toast | the right edge, under the tracker | three lines | 5 s; the same id is counted |
//!
//! Everything a player is told while playing goes through `Notices`; nothing else draws a
//! message. A notice waits for its lane: a higher priority goes first among those waiting,
//! and nothing cuts what is up. What is shown is written to the chat log as well
//! (`take_said`), but for a prompt and a lesson, which are no events. The lanes are drawn
//! by `Notices::frame`, each at the anchor a `HudLayout` gives it.

use crate::keys::Action;

#[cfg(not(target_arch = "wasm32"))]
mod demo;
mod draw;
mod layout;
#[cfg(test)]
pub(crate) mod tests;

pub(crate) use draw::{Frame, Piece, Sum, cap_width, drop_in, pieces, walk};
pub(crate) use layout::HudLayout;

/// How long a banner stays, one that only names a place, and one that tells of a new
/// skill: its name, its key, what it does and what is next are some thirty words.
pub(crate) const BANNER_SECS: f32 = 5.0;
pub(crate) const PLACE_SECS: f32 = 3.0;
pub(crate) const UNLOCK_SECS: f32 = 8.0;
/// How long a lesson stays when nothing ends it.
pub(crate) const TEACH_SECS: f32 = 20.0;
pub(crate) const TOAST_SECS: f32 = 5.0;
/// The answer to a press of the bar: read in a glance.
const ANSWER_SECS: f32 = 2.5;
/// Toasts on screen at once, and banners that wait behind the one that is up.
pub(crate) const TOAST_LINES: usize = 3;
pub(crate) const BANNERS_WAITING: usize = 4;
/// What a lane holds in line beyond that (toasts, cards): the rest is in the chat log.
const WAITING: usize = 8;

/// An everyday notice. A higher number goes first among those that wait.
pub(crate) const NORMAL: u8 = 100;
/// The cards, in the order the plan gives them: the rite over death over a trial's result.
pub(crate) const CARD_SQUAD: u8 = 50;
pub(crate) const CARD_RESULT: u8 = 100;
pub(crate) const CARD_DEATH: u8 = 150;
pub(crate) const CARD_RITE: u8 = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Lane {
    Card,
    Banner,
    Teaching,
    Prompt,
    Toast,
}

impl Lane {
    const ALL: [Lane; 5] = [
        Lane::Card,
        Lane::Banner,
        Lane::Teaching,
        Lane::Prompt,
        Lane::Toast,
    ];

    /// How many the lane shows at once, and how many may wait behind them.
    fn room(self) -> (usize, usize) {
        match self {
            Lane::Card => (1, WAITING),
            Lane::Banner => (1, BANNERS_WAITING),
            Lane::Teaching | Lane::Prompt => (1, 0),
            Lane::Toast => (TOAST_LINES, WAITING),
        }
    }
}

/// How a toast's first words are inked: news, a gain, a refusal or a loss.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Tone {
    #[default]
    Plain,
    Good,
    Bad,
}

/// One thing the game says.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Notice {
    pub lane: Lane,
    /// Among those waiting for the lane the highest goes first; equals in the order pushed.
    pub priority: u8,
    /// What it is about: the same id while it is up or waiting is not said twice (a toast
    /// is counted instead: `×2`).
    pub id: String,
    /// Seconds on screen; 0 stays until taken down (a card, a prompt).
    pub ttl: f32,
    pub local: bool,
    pub payload: Payload,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Payload {
    /// A card: its owner draws it in the slot `Notices::frame` hands back. `said` is its
    /// line in the chat log (empty: none).
    Card {
        said: String,
    },
    Banner(Banner),
    /// A lesson: one sentence, its `{k.action}` key caps left in for the lane to draw.
    Teach(String),
    Prompt(Prompt),
    Toast(Toast),
}

/// A line at the right edge: `lead` in the tone's ink, `rest` after it, dimmer.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Toast {
    pub tone: Tone,
    pub lead: String,
    pub rest: String,
}

/// The thing in reach: the key that uses it, what it is called and what the key does.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Prompt {
    pub action: Action,
    pub name: String,
    pub does: String,
    /// Why the key would do nothing now: the prompt is dim, and this is said under it.
    pub why_not: Option<String>,
}

/// A banner (mockup 07). Only `name` is needed; every other part is drawn when it is set.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Banner {
    /// The small line over the name: what kind of news ("New skill · your second move").
    pub over: String,
    /// The name. `fixed`: a string of the words table that the title face can draw (a
    /// place, a stage); else it is drawn as a name from data (`Style::Head`).
    pub name: String,
    pub fixed: bool,
    /// One sentence under the name.
    pub line: String,
    /// A picture on the left: the atlas key, if any, and the kind whose glyph stands in.
    pub icon: Option<(Option<String>, String)>,
    /// A key on the right, with a word under it where the key alone does not say it.
    pub cap: Option<(Action, String)>,
    /// Under a rule: what is done, and what is next.
    pub done: String,
    pub next: String,
    /// The chat log's line for it; empty: its name, its sentence and what is done.
    pub said: String,
}

impl Banner {
    /// A place's name as one arrives: `zone` is the zone's or the place's key.
    pub(crate) fn place(zone: &str) -> Banner {
        let (name, the) = crate::words::place(zone);
        Banner {
            name: name.to_string(),
            fixed: true,
            said: gm_words::say(gm_words::W::NoticeArrive, &[("the", the.into())]),
            ..Banner::default()
        }
    }

    /// A line of the words table in the title's face, and one sentence.
    pub(crate) fn news(name: impl Into<String>, line: impl Into<String>) -> Banner {
        Banner {
            name: name.into(),
            fixed: true,
            line: line.into(),
            ..Banner::default()
        }
    }

    /// A name from data and one sentence.
    #[cfg(test)]
    pub(crate) fn line(name: impl Into<String>, line: impl Into<String>) -> Banner {
        Banner {
            name: name.into(),
            line: line.into(),
            ..Banner::default()
        }
    }

    /// What it says, as one line (the record's).
    fn words(&self) -> String {
        let mut parts = vec![self.name.as_str(), self.line.as_str(), self.done.as_str()];
        parts.retain(|p| !p.is_empty());
        parts.join(gm_words::w(gm_words::W::RulesJoin))
    }

    /// The chat log's line for it.
    fn said(&self) -> String {
        if self.said.is_empty() {
            self.words()
        } else {
            self.said.clone()
        }
    }
}

/// A card in the card lane: what `Notices::card` hands back and `answer` takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Card(u32);

struct Entry {
    notice: Notice,
    serial: u32,
    /// Seconds it has left on screen (counted only while its lane is drawn).
    left: f32,
    /// How often it was said while it was there.
    count: u32,
    /// Seconds it may still be held back (its lane not drawn, a card over it) before it is
    /// old news: the zone's own lines, which are of the moment and in the log already.
    keeps: Option<f32>,
}

/// How long a line of the zone's may wait to be shown. ("The Dungeon closes in 10 s." stood
/// behind a card and was read in the Town, 2026-12-26.)
const KEEPS: f32 = 4.0;

#[derive(Default)]
struct Queue {
    shown: Vec<Entry>,
    waiting: Vec<Entry>,
}

/// Every notice of the game, by lane.
#[derive(Default)]
pub(crate) struct Notices {
    lanes: [Queue; 5],
    serial: u32,
    /// Lines for the chat log, until the app takes them.
    said: Vec<String>,
    /// The lesson that ran out its time: not shown again while it is still asked for.
    spent: Option<String>,
    /// The answer to a press of the bar that did nothing, and its seconds left.
    answer: Option<(String, f32)>,
    /// When the lanes were last drawn, in the frames' own seconds.
    last: Option<f32>,
    /// The zone whose name was last said on arrival.
    here: String,
    /// The named place of it (a `gm_area`) the body stands in, or none: said once on coming
    /// in, kept in the corner (`arrive`).
    area: String,
    /// `GM_NOTICE_DEMO` was looked for (`demo_once`).
    #[cfg(not(target_arch = "wasm32"))]
    demo_asked: bool,
    /// Every notice pushed, for a test to read.
    #[cfg(test)]
    pub(crate) pushed: Vec<Notice>,
}

impl Notices {
    fn queue(&mut self, lane: Lane) -> &mut Queue {
        &mut self.lanes[lane as usize]
    }

    /// Say something. The same id as one that is up or waiting in the lane says nothing
    /// new: a toast is counted and stays its time again, a prompt and a lesson take the
    /// new words, a banner and a card stay as they are.
    #[allow(dead_code)]
    pub(crate) fn push(&mut self, notice: Notice) {
        self.put(notice);
    }

    fn put(&mut self, notice: Notice) -> u32 {
        #[cfg(test)]
        self.pushed.push(notice.clone());
        let lane = notice.lane;
        let q = &mut self.lanes[lane as usize];
        let there = q
            .shown
            .iter_mut()
            .chain(q.waiting.iter_mut())
            .find(|e| e.notice.id == notice.id);
        if let Some(e) = there {
            match lane {
                Lane::Toast => {
                    e.count += 1;
                    e.left = notice.ttl;
                    e.notice = notice;
                }
                Lane::Prompt | Lane::Teaching => e.notice.payload = notice.payload,
                Lane::Banner | Lane::Card => {}
            }
            return e.serial;
        }
        let said = said_of(&notice.payload);
        self.serial += 1;
        let entry = Entry {
            left: notice.ttl,
            notice,
            serial: self.serial,
            count: 1,
            keeps: None,
        };
        self.said.extend(said);
        let q = &mut self.lanes[lane as usize];
        let (_, waiting) = lane.room();
        if waiting == 0 {
            // A prompt and a lesson are what was last set: nothing waits behind them.
            q.shown.clear();
            q.shown.push(entry);
        } else {
            let at = q
                .waiting
                .iter()
                .position(|e| e.notice.priority < entry.notice.priority)
                .unwrap_or(q.waiting.len());
            q.waiting.insert(at, entry);
            // Past the lane's line the least urgent, latest one goes: the log has it.
            q.waiting.truncate(waiting);
        }
        self.serial
    }

    /// A banner or a toast that is moot (what it said is on a card now, or no longer true):
    /// it goes, up or waiting.
    pub(crate) fn withdraw(&mut self, id: &str) {
        self.withdraw_all(|about| about == id);
    }

    pub(crate) fn withdraw_all(&mut self, moot: impl Fn(&str) -> bool) {
        for lane in [Lane::Banner, Lane::Toast] {
            let q = self.queue(lane);
            q.shown.retain(|e| !moot(&e.notice.id));
            q.waiting.retain(|e| !moot(&e.notice.id));
        }
    }

    /// A toast: one line, by what it is about.
    pub(crate) fn toast(&mut self, id: &str, tone: Tone, text: impl Into<String>) {
        self.toast_from(id, tone, text, "");
    }

    /// A toast in two inks: "+12 health" and, dimmer, "from Mender".
    pub(crate) fn toast_from(
        &mut self,
        id: &str,
        tone: Tone,
        lead: impl Into<String>,
        rest: impl Into<String>,
    ) {
        let (lead, rest) = (lead.into(), rest.into());
        self.put_toast(id, false, Toast { tone, lead, rest });
    }

    pub(crate) fn toast_here(&mut self, id: &str, tone: Tone, text: impl Into<String>) {
        let (lead, rest) = (text.into(), String::new());
        self.put_toast(id, true, Toast { tone, lead, rest });
    }

    fn put_toast(&mut self, id: &str, local: bool, toast: Toast) {
        self.put(Notice {
            lane: Lane::Toast,
            priority: NORMAL,
            id: id.to_string(),
            ttl: TOAST_SECS,
            local,
            payload: Payload::Toast(toast),
        });
    }

    /// A toast for a line the chat log already has (the zone's own, as it said it): it is
    /// not written there again.
    pub(crate) fn echo(&mut self, id: &str, tone: Tone, text: impl Into<String>) {
        let logged = self.said.len();
        self.toast(id, tone, text);
        self.said.truncate(logged);
        let q = self.queue(Lane::Toast);
        let there = q.shown.iter_mut().chain(&mut q.waiting);
        for e in there.filter(|e| e.notice.id == id) {
            e.keeps = Some(KEEPS);
        }
    }

    /// A banner for five seconds (a place's name: `place`; a new skill's: `unlock`).
    pub(crate) fn banner(&mut self, id: &str, banner: Banner) {
        self.banner_for(id, banner, BANNER_SECS);
    }

    /// The banner of a new skill, long enough to be read whole.
    pub(crate) fn unlock(&mut self, id: &str, banner: Banner) {
        self.banner_for(id, banner, UNLOCK_SECS);
    }

    fn banner_for(&mut self, id: &str, banner: Banner, ttl: f32) {
        self.put(Notice {
            lane: Lane::Banner,
            priority: NORMAL,
            id: id.to_string(),
            ttl,
            local: false,
            payload: Payload::Banner(banner),
        });
    }

    /// The name of the place one has come to, for three seconds, behind any other banner.
    pub(crate) fn place(&mut self, zone: &str) {
        self.put(Notice {
            lane: Lane::Banner,
            priority: NORMAL - 1,
            id: format!("place.{zone}"),
            ttl: PLACE_SECS,
            local: true,
            payload: Payload::Banner(Banner::place(zone)),
        });
    }

    /// The body stands in `zone` (said every frame it does), at `place` of it (the zone
    /// itself where it is at no place of the journey's): a zone newly come to is named in a
    /// banner, once, by the place one stands at.
    ///
    /// The named place it stands in (`area`, a `gm_area`'s key; empty at none) is named
    /// in a banner once on coming into it (WORLD.md 16, "A place says its name"), and on
    /// arriving in a zone only by the zone's own banner.
    pub(crate) fn arrive(&mut self, zone: &str, place: &str, area: &str) {
        if !zone.is_empty() && self.here != zone {
            self.here = zone.to_string();
            self.place(place);
        } else if self.area != area && !area.is_empty() {
            self.place(area);
        }
        self.area = area.to_string();
    }

    /// The first time in a `zone` that has more to say than its name: in place of that.
    pub(crate) fn arrive_told(&mut self, zone: &str, banner: Banner) {
        self.here = zone.to_string();
        self.withdraw(&format!("place.{zone}"));
        self.unlock(&format!("arrive.{zone}"), banner);
    }

    /// The zone whose name was last said on arrival (none yet: empty).
    pub(crate) fn here(&self) -> &str {
        &self.here
    }

    /// The thing in reach this frame, or none: said every frame by who knows what is in
    /// reach.
    pub(crate) fn prompt(&mut self, prompt: Option<Prompt>) {
        match prompt {
            Some(p) => {
                self.put(Notice {
                    lane: Lane::Prompt,
                    priority: NORMAL,
                    id: format!("{} {}", p.name, p.does),
                    ttl: 0.0,
                    local: true,
                    payload: Payload::Prompt(p),
                });
            }
            None => self.queue(Lane::Prompt).shown.clear(),
        }
    }

    /// The lesson to show (its id and its sentence), or none. It stays until `None` is
    /// said or twenty seconds have passed; one that ran out is not shown again by saying
    /// it again (`ran_out` then names it: `teach.rs` marks it had).
    pub(crate) fn teach(&mut self, lesson: Option<(&str, String)>) {
        let Some((id, text)) = lesson else {
            self.queue(Lane::Teaching).shown.clear();
            self.spent = None;
            return;
        };
        if self.spent.as_deref() == Some(id) {
            return;
        }
        self.spent = None;
        self.put(Notice {
            lane: Lane::Teaching,
            priority: NORMAL,
            id: id.to_string(),
            ttl: TEACH_SECS,
            local: false,
            payload: Payload::Teach(text),
        });
    }

    /// A key of the bar did nothing, and why: a line over the bar for its two seconds, where
    /// the eyes are. The next press's takes its place; a lesson stands behind it and its
    /// clock with it. (Not a toast: those hang at the frame's edge, and a phone has none.)
    pub(crate) fn answer_press(&mut self, text: impl Into<String>) {
        self.answer = Some((text.into(), ANSWER_SECS));
    }

    /// The line over the bar that answers a press.
    pub(crate) fn answered(&self) -> Option<&str> {
        self.answer.as_ref().map(|(text, _)| text.as_str())
    }

    /// Whether the lesson of that id was up for all its twenty seconds.
    pub(crate) fn ran_out(&self, id: &str) -> bool {
        self.spent.as_deref() == Some(id)
    }

    /// Whether a banner is up or waits to be.
    pub(crate) fn announcing(&self) -> bool {
        let q = &self.lanes[Lane::Banner as usize];
        !q.shown.is_empty() || !q.waiting.is_empty()
    }

    /// The lesson that is up, by its id.
    pub(crate) fn teaching(&self) -> Option<&str> {
        self.lanes[Lane::Teaching as usize]
            .shown
            .first()
            .map(|e| e.notice.id.as_str())
    }

    /// Ask for the card slot: the card is up when `card_up` names it (at once when the
    /// lane is free; behind a card of a higher or the same priority until that one is
    /// answered). Asked again by the same id while it is there, the same card comes back.
    pub(crate) fn card(&mut self, id: &str, priority: u8, said: impl Into<String>) -> Card {
        let serial = self.put(Notice {
            lane: Lane::Card,
            priority,
            id: id.to_string(),
            ttl: 0.0,
            local: false,
            payload: Payload::Card { said: said.into() },
        });
        self.promote(Lane::Card);
        Card(serial)
    }

    /// The card that has the slot.
    pub(crate) fn card_up(&self) -> Option<Card> {
        self.lanes[Lane::Card as usize]
            .shown
            .first()
            .map(|e| Card(e.serial))
    }

    /// The card was answered (or is moot): it leaves, up or still waiting, and the next
    /// one takes the slot.
    pub(crate) fn answer(&mut self, card: Card) {
        let q = self.queue(Lane::Card);
        q.shown.retain(|e| e.serial != card.0);
        q.waiting.retain(|e| e.serial != card.0);
        self.promote(Lane::Card);
    }

    /// Everything goes: the zone was left.
    pub(crate) fn clear(&mut self) {
        for q in &mut self.lanes {
            q.shown.clear();
            q.waiting.clear();
        }
        self.spent = None;
        self.answer = None;
        self.here.clear();
    }

    pub(crate) fn in_another_zone(&mut self) {
        for q in &mut self.lanes {
            q.shown.retain(|e| !e.notice.local);
            q.waiting.retain(|e| !e.notice.local);
        }
        self.answer = None;
    }

    /// What was said since this was last asked, for the chat log.
    pub(crate) fn take_said(&mut self) -> Vec<String> {
        std::mem::take(&mut self.said)
    }

    /// Those waiting take the lane's free places, the most urgent first.
    fn promote(&mut self, lane: Lane) {
        let (shown, _) = lane.room();
        let q = self.queue(lane);
        while q.shown.len() < shown && !q.waiting.is_empty() {
            q.shown.push(q.waiting.remove(0));
        }
    }

    /// `dt` seconds passed for the lanes that `runs` names: what ran out leaves (a lesson
    /// is remembered as spent), and who waited moves up. A lane that is not drawn this
    /// frame does not run: nothing is missed behind a window or a card.
    pub(crate) fn tick(&mut self, dt: f32, runs: impl Fn(Lane) -> bool) {
        for lane in Lane::ALL {
            if !runs(lane) {
                let q = &mut self.lanes[lane as usize];
                let held = |e: &mut Entry| match &mut e.keeps {
                    Some(left) => {
                        *left -= dt;
                        *left > 0.0
                    }
                    None => true,
                };
                q.shown.retain_mut(held);
                q.waiting.retain_mut(held);
                continue;
            }
            let q = &mut self.lanes[lane as usize];
            let mut gone = Vec::new();
            for e in &mut q.shown {
                if e.notice.ttl > 0.0 {
                    e.left -= dt;
                    if e.left <= 0.0 {
                        gone.push(e.serial);
                    }
                }
            }
            if lane == Lane::Teaching
                && let Some(e) = q.shown.iter().find(|e| gone.contains(&e.serial))
            {
                self.spent = Some(e.notice.id.clone());
            }
            let q = &mut self.lanes[lane as usize];
            q.shown.retain(|e| !gone.contains(&e.serial));
            self.promote(lane);
        }
    }

    /// What a lane shows now, in its order, each with how often it was said.
    pub(crate) fn shown(&self, lane: Lane) -> impl Iterator<Item = (&Notice, u32)> {
        self.lanes[lane as usize]
            .shown
            .iter()
            .map(|e| (&e.notice, e.count))
    }

    /// How many wait for a lane.
    #[cfg(test)]
    pub(crate) fn waiting(&self, lane: Lane) -> usize {
        self.lanes[lane as usize].waiting.len()
    }
}

/// The chat log's line for a notice; none for what is only of the moment (a prompt).
fn said_of(payload: &Payload) -> Option<String> {
    let line = match payload {
        Payload::Card { said } => said.clone(),
        Payload::Banner(b) => b.said(),
        // (A lesson is no event either: beside its strip the log would only repeat it.)
        Payload::Teach(_) | Payload::Prompt(_) => String::new(),
        Payload::Toast(t) => [t.lead.as_str(), t.rest.as_str()]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" "),
    };
    (!line.is_empty()).then_some(line)
}
