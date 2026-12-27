//! The own death (mockup 09): what killed one, the last blows, what to try, where and when
//! one gets up. The zone says how (`Death`); the blows are kept here from what it told of
//! each as it landed (`Hit`): a short log of the client's own.

use std::collections::{HashMap, VecDeque};

use gm_core::build::{ContentPack, StageDef};
use gm_core::sim::tick_delta;
use gm_core::vocab::{Ability, AreaEffect, DamageType, Guard, Origin, Status, Trigger, Verb};
use gm_net::client::ClientState;
use gm_net::control::{Advice, Delivery};
use gm_words::{W, find, num, say, w};

use super::{CardAction, height, lead, plain, rule, sentence, unarmed};
use crate::id;
use crate::keys::{self, Action, Platform};
use crate::notice::Frame;
use crate::ui::{Canvas, IconState, Ink, Key, LAYER_INK, LAYER_PLATES, Rect, Style, Ui};

/// Whether a character that fell in `zone` has nothing before it but the rite, which is
/// performed there: the Town has an altar as well, and it is told so.
pub(crate) fn at_the_rite(pack: &ContentPack, zone: &str, passed: &[String]) -> bool {
    let next = pack.current_stage(passed);
    next.is_some_and(|(_, s)| s.trial == gm_net::control::RITE && s.zone == zone)
}

/// The most lines of advice the card has.
pub(crate) const TRIES: usize = 2;

/// The rows of "What hit you", and how many blows the log keeps for them.
pub(crate) const ROWS: usize = 3;
const KEPT: usize = 12;
/// How long after a body was last seen acting an ability a blow of its is still read as
/// that ability's: a bolt's flight.
const ACT_SECS: f32 = 2.0;
/// How many abilities a body was seen at are kept: a chain's stages follow one another
/// faster than a slow frame.
const ACTS: usize = 3;
/// The picture beside a row, in dots.
const ICON: f32 = 22.0;
/// The skull at the card's head: the skin's own size.
const MARK: f32 = 32.0;

/// What a blow was of, as far as the client saw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum By {
    /// An ability of the pack, by its index.
    Ability(u16),
    /// Damage over time, by the effect.
    Effect(Status),
    Unseen,
}

/// A blow the own body took; the ticks of one effect are one blow, counted.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Blow {
    pub from: u32,
    pub by: By,
    pub amount: u32,
    pub times: u32,
    /// What its body was at in the moments before it, the last first: the killing blow is of
    /// the one that fits what the zone says of it (`can_be`).
    pub acts: Vec<u16>,
}

/// Whether a blow the zone tells of, by how it was delivered and what kind it was, can be of
/// that ability: of its arc, of its bolt, or of an area, its own or its bolt's. (A spell
/// takes its caster's element, so an element of the pack's fits any.)
pub(crate) fn can_be(ability: &Ability, by: Delivery, dtype: DamageType) -> bool {
    use DamageType::{Blunt, Pierce, Slash};
    let steel = |kind| matches!(kind, Slash | Pierce | Blunt);
    let fits = |kind| kind == dtype || (!steel(kind) && !steel(dtype));
    let area = |a: &AreaEffect| a.damage.is_some_and(|d| fits(d.dtype));
    ability.steps.iter().any(|step| match (&step.verb, by) {
        (Verb::MeleeArc(arc), Delivery::Melee) => fits(arc.damage.dtype),
        (Verb::Projectile(bolt), Delivery::Projectile) => fits(bolt.damage.dtype),
        (Verb::AreaEffect(a), Delivery::Area) => area(a),
        (Verb::Projectile(bolt), Delivery::Area) => bolt
            .on_hit
            .iter()
            .chain(&bolt.on_expire)
            .any(|t| matches!(t, Trigger::Area(a) if area(a))),
        _ => false,
    })
}

/// The last blows the own body took in this life, and what everybody in sight was last seen
/// doing.
#[derive(Default)]
pub(crate) struct Blows {
    taken: VecDeque<Blow>,
    /// By body: the abilities, the last first, and when each was last seen.
    acts: HashMap<u32, Vec<(u16, f32)>>,
    who: HashMap<u32, Who>,
}

impl Blows {
    /// What the zone's newest snapshots say `body` is at, and was. Not what is drawn: a blow
    /// is told as it lands (`FromZone::Hit`), and the last picture is a render delay and a
    /// frame older, where frames are slow a dagger's whole wind-up.
    pub(crate) fn told(&mut self, body: u32, zone: &ClientState, now: f32) {
        let Some(track) = zone.tracks().get(&body) else {
            return;
        };
        let dt = zone.rate.dt();
        for (tick, sample) in &track.samples {
            if let Some(ability) = sample.acting.checked_sub(1) {
                let ago = tick_delta(zone.newest_tick, *tick).max(0) as f32 * dt;
                self.acting(body, ability, now - ago);
            }
        }
        // (One that stands still through a long act has no newer sample than its first.)
        let last = track
            .samples
            .back()
            .and_then(|(_, s)| s.acting.checked_sub(1));
        if let Some(ability) = last.filter(|_| track.removed_at.is_none()) {
            self.acting(body, ability, now);
        }
    }

    pub(crate) fn struck_by(&mut self, body: u32, who: Option<Who>) {
        if let Some(who) = who {
            self.who.insert(body, who);
        }
    }

    pub(crate) fn who(&self, body: u32) -> Option<Who> {
        self.who.get(&body).cloned()
    }

    /// `body` was at an ability (its index in the pack) at `now`.
    pub(crate) fn acting(&mut self, body: u32, ability: u16, now: f32) {
        let acts = self.acts.entry(body).or_default();
        acts.retain(|(seen, _)| *seen != ability);
        acts.insert(0, (ability, now));
        acts.truncate(ACTS);
    }

    /// A blow on the own body: `effects` are the harmful effects over time it carries, with
    /// who put each there and what it takes a tick.
    pub(crate) fn took(
        &mut self,
        from: u32,
        amount: u32,
        effects: &[(Status, u32, u32)],
        now: f32,
    ) {
        if amount == 0 {
            return;
        }
        // A tick of an effect: from whoever put it there, no more than it takes a tick.
        let tick = effects
            .iter()
            .find(|(_, source, most)| *source == from && amount <= *most)
            .map(|(status, _, _)| By::Effect(*status));
        let acts: Vec<u16> = self
            .acts
            .get(&from)
            .into_iter()
            .flatten()
            .filter(|(_, at)| now - at <= ACT_SECS)
            .map(|(ability, _)| *ability)
            .collect();
        let act = acts.first().map_or(By::Unseen, |last| By::Ability(*last));
        self.push(Blow {
            from,
            by: tick.unwrap_or(act),
            amount,
            times: 1,
            acts,
        });
    }

    fn push(&mut self, blow: Blow) {
        let same = self
            .taken
            .iter()
            .position(|b| b.from == blow.from && b.by == blow.by)
            .filter(|_| matches!(blow.by, By::Effect(_)));
        // An effect's ticks are one row, in the place of its last tick.
        let times = match same.and_then(|at| self.taken.remove(at)) {
            Some(before) => before.times + 1,
            None => blow.times,
        };
        self.taken.push_back(Blow { times, ..blow });
        while self.taken.len() > KEPT {
            self.taken.pop_front();
        }
    }

    /// The last blows, the last of all first.
    pub(crate) fn last(&self) -> impl Iterator<Item = &Blow> {
        self.taken.iter().rev().take(ROWS)
    }

    /// A new life, another zone: nothing is remembered.
    pub(crate) fn clear(&mut self) {
        self.taken.clear();
        self.acts.clear();
        self.who.clear();
    }
}

/// Who struck, in words.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Who {
    /// On a label: "Cutthroat", "Mirela".
    pub name: String,
    /// In a sentence: "a cutthroat", "the Warden"; a player's name as it is.
    pub a: String,
    /// The table's advice against this creature, where it has one.
    key: Option<String>,
}

impl Who {
    /// A creature by its key in the content; `name` is the pack's own.
    pub(crate) fn creature(key: &str, name: &str) -> Who {
        let text = |field| find("creature", key, field).filter(|t| !t.is_empty());
        let name = text("name").unwrap_or(name);
        Who {
            name: name.to_string(),
            a: text("a").unwrap_or(name).to_string(),
            key: Some(key.to_string()),
        }
    }

    fn tip(&self, field: &str) -> Option<String> {
        let tip = find("creature", self.key.as_deref()?, field)?;
        (!tip.is_empty()).then(|| tip.to_string())
    }

    /// A player, or a companion by its name.
    pub(crate) fn person(name: &str) -> Who {
        Who {
            name: name.to_string(),
            a: name.to_string(),
            key: None,
        }
    }
}

/// A row of "What hit you".
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Row {
    pub who: String,
    /// The ability or the effect; empty where the client did not see which.
    pub what: String,
    /// The picture of it, and the glyph that stands in for one.
    pub icon: Option<String>,
    pub amount: String,
    /// The blow that killed.
    pub last: bool,
}

/// `7 Slash damage`, `7 damage` where the kind was not seen, `3 a second` for an effect.
pub(crate) fn amount(n: u32, kind: Option<DamageType>, over_time: bool) -> String {
    match (over_time, kind) {
        (true, _) => say(W::DeathEach, &[("n", n.into())]),
        (_, Some(kind)) => crate::describe::damage_of(n, kind),
        _ => say(W::DeathDamage, &[("n", n.into())]),
    }
}

/// The sentence of a death: who, and with what where that is known.
pub(crate) fn sentence_of(killer: Option<&Who>, by: Option<&str>, over_time: bool) -> String {
    let Some(who) = killer else {
        return w(W::DeathByUnknown).to_string();
    };
    let a = gm_words::capital(&who.a);
    match by {
        Some(effect) if over_time => say(
            W::DeathByEffect,
            &[("effect", effect.into()), ("a", a.as_str().into())],
        ),
        Some(ability) => say(
            W::DeathByCreature,
            &[("a", a.as_str().into()), ("ability", ability.into())],
        ),
        None => say(W::DeathByName, &[("who", a.as_str().into())]),
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Last<'a> {
    pub effect: Option<Status>,
    pub of: &'a [&'a Ability],
}

impl Last<'_> {
    fn every(&self, is: impl Fn(&Ability) -> bool) -> bool {
        !self.of.is_empty() && self.of.iter().all(|a| is(a))
    }
}

pub(crate) fn blows_of<'a>(
    seen: Option<&'a Ability>,
    kit: &'a [Ability],
    by: Delivery,
    dtype: DamageType,
) -> Vec<&'a Ability> {
    match seen {
        Some(seen) => vec![seen],
        None => kit.iter().filter(|a| can_be(a, by, dtype)).collect(),
    }
}

fn can_be_parried(blow: &Ability) -> bool {
    blow.steps.iter().all(|step| match &step.verb {
        Verb::MeleeArc(arc) => arc.parryable,
        _ => true,
    })
}

fn harms(blow: &Ability) -> impl Iterator<Item = &AreaEffect> {
    blow.steps.iter().filter_map(|step| match &step.verb {
        Verb::AreaEffect(area) if area.damage.is_some() => Some(area),
        _ => None,
    })
}

fn marks_the_ground(blow: &Ability) -> bool {
    let marked = |area: &AreaEffect| area.delay > 0 || area.duration > 0;
    harms(blow).next().is_some() && harms(blow).all(marked)
}

fn hits_all_round(blow: &Ability) -> bool {
    let round = |area: &AreaEffect| {
        let own = matches!(area.origin, Origin::SelfFeet | Origin::SelfEyes);
        own && area.delay == 0 && area.duration == 0
    };
    harms(blow).next().is_some() && harms(blow).all(round)
}

#[derive(Clone, Copy)]
pub(crate) struct Own<'a> {
    /// The own skill that washes an effect off, where one has it.
    pub cleanse: Option<&'a str>,
    /// What the own body turns a blow with.
    pub guard: Option<&'a Guard>,
    pub kit: Option<Action>,
    pub style: keys::Style,
    pub platform: Platform,
}

/// What the zone advises, in the table's words for who plays: the key caps are left in for
/// the card to draw; under a finger, and for a style that has no such key, a form without
/// one, or nothing.
fn advised(advice: Advice, last: Last<'_>, own: Own<'_>) -> Option<String> {
    let touch = own.platform == Platform::Touch;
    let keyed = keys::first(Action::Guard, own.style, own.platform).is_some();
    Some(match advice {
        Advice::UseKit => match own.kit.filter(|_| !touch) {
            None => w(W::AdviceNeverHealedTouch).to_string(),
            Some(cell) => {
                let key = format!("{{k.{}}}", cell.name());
                w(W::AdviceNeverHealed).replace("{k.item}", &key)
            }
        },
        Advice::Guard => w(match own.guard.filter(|_| keyed) {
            None => W::TeachDodgeText,
            Some(Guard::Block(_)) if touch => W::AdviceNoGuardTouch,
            Some(Guard::Block(_)) => W::AdviceNoGuard,
            Some(Guard::Parry(_)) if last.every(|a| !can_be_parried(a)) => W::AdviceUnparried,
            Some(Guard::Parry(_)) if !last.every(can_be_parried) => return None,
            Some(Guard::Parry(_)) if touch => W::AdviceNoParryTouch,
            Some(Guard::Parry(_)) => W::AdviceNoParry,
        })
        .to_string(),
        Advice::DodgeHeavy => w(W::AdviceDodgeHeavy).to_string(),
        Advice::StepOut if last.every(marks_the_ground) => w(W::AdviceStoodInRing).to_string(),
        Advice::StepOut if last.every(hits_all_round) => w(W::AdviceHitAllRound).to_string(),
        Advice::StepOut => return None,
        Advice::Cleanse => {
            let effect = find("status", last.effect?.name(), "name")?;
            say(W::AdviceEffect, &[("effect", effect.into())])
        }
        Advice::CloseIn => w(W::AdviceCloseIn).to_string(),
        Advice::None => return None,
    })
}

/// "What to try": what answers the blow that killed, then what is known of who struck it,
/// two lines at most and never nothing.
pub(crate) fn tries(
    advice: Advice,
    last: Last<'_>,
    killer: Option<&Who>,
    own: Own<'_>,
) -> Vec<String> {
    let told = |field: &str| killer.and_then(|who| who.tip(field));
    let of_effect = last
        .effect
        .and_then(|effect| told(&format!("tip_{}", effect.name())));
    let first = match (advice, own.cleanse, &of_effect) {
        (Advice::Cleanse, Some(skill), _) => {
            Some(say(W::AdviceOwnCleanse, &[("ability", skill.into())]))
        }
        // The creature's own line says where its poison is washed off.
        (Advice::Cleanse, None, Some(_)) => None,
        _ => advised(advice, last, own),
    };
    let tip = of_effect.or_else(|| told("tip"));
    let mut out: Vec<String> = first.into_iter().chain(tip).collect();
    if out.is_empty() {
        out.push(w(W::AdviceDefault).to_string());
    }
    out
}

/// When one gets up: told by the zone's timer, a fight that still goes on, and the own body
/// standing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Rise {
    /// In so many seconds, by the zone's timer.
    In(f32),
    /// The fight one died in holds its dead until it is over.
    AfterFight,
    #[default]
    Up,
}

impl Rise {
    /// After where one gets up: "In 2 s."
    fn when(self) -> String {
        match self {
            Rise::In(secs) if secs > 0.0 => {
                say(W::DeathWaitSecs, &[("secs", whole(secs).as_str().into())])
            }
            Rise::In(_) => w(W::DeathWaitMoment).to_string(),
            Rise::AfterFight => w(W::DeathWaitFight).to_string(),
            Rise::Up => w(W::DeathWaitOver).to_string(),
        }
    }

    /// Why one cannot get up yet; nothing once one can.
    fn why_not(self) -> Option<String> {
        Some(match self {
            Rise::In(secs) => say(W::DeathReturnsIn, &[("secs", whole(secs).as_str().into())]),
            Rise::AfterFight => w(W::DeathReturnsAfter).to_string(),
            Rise::Up => return None,
        })
    }
}

/// Seconds counted down as a person counts: whole ones, the last of them one.
pub(crate) fn whole(secs: f32) -> String {
    num::secs((secs.ceil().max(1.0) as u32).saturating_mul(1000))
}

/// Whether a death in `zone` is a card: where the journey is walked it is; where it has no
/// stage (the arena) one is back in the fight in three seconds, and a line does. (Not by the
/// team: a player is of one in the town and in the dungeon as well.)
pub(crate) fn is_a_card(stages: &[StageDef], zone: &str) -> bool {
    stages.iter().any(|stage| stage.zone == zone)
}

/// What the card says.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    /// How one died, a sentence.
    pub said: String,
    pub rows: Vec<Row>,
    pub tries: Vec<String>,
    /// The zone it was in: where one gets up.
    pub zone: String,
    /// Said again every frame by the app.
    pub rise: Rise,
    /// The build is still free, and there is a page to change it on: the button is there.
    pub unbound: bool,
    /// The bandages used are given back where one gets up.
    pub bandages: bool,
}

impl Facts {
    fn place(&self) -> &'static str {
        w(match self.zone.as_str() {
            "town" => W::DeathUpTown,
            "dungeon" => W::DeathUpDungeon,
            _ => W::DeathUpHere,
        })
    }
}

/// The red over the dimmed world (mock.css `.shade.red`).
const RED: [f32; 4] = [0.13, 0.004, 0.002, 0.35];

pub(super) fn draw<C: Canvas>(
    facts: &mut Facts,
    ui: &mut Ui<'_, C>,
    slot: Rect,
    f: &Frame<'_>,
    armed: bool,
) -> CardAction {
    let s = ui.scale;
    let (w_, h_) = ui.size();
    ui.canvas.layer(LAYER_PLATES);
    ui.canvas.rect(0.0, 0.0, w_, h_, RED);
    ui.canvas.layer(LAYER_INK);
    let high = height(ui, slot, super::WIDE, |ui, r| top(facts, ui, r, f));
    let foot_h = (super::LEAD_H + 8.0) * s;
    let r = super::paper(ui, slot, super::WIDE, high + foot_h);
    top(facts, ui, r, f);
    let mut foot = r;
    let mut foot = foot.cut_bottom(super::LEAD_H * s);
    buttons(facts, ui, &mut foot, f, armed)
}

fn buttons<C: Canvas>(
    facts: &Facts,
    ui: &mut Ui<'_, C>,
    foot: &mut Rect,
    f: &Frame<'_>,
    armed: bool,
) -> CardAction {
    let go = id!("death.up");
    let wait = facts.rise.why_not();
    let up = wait.is_none();
    let mut action = CardAction::None;
    let off = wait.as_deref().or(unarmed(armed));
    if lead(ui, &go, foot, w(W::DeathGetUp), off) {
        action = CardAction::Done;
    }
    if facts.unbound {
        let cap = keys::cap(Action::OpenCharacter, f.keys, f.platform);
        let id = id!("death.build");
        let words = w(W::DeathChangeBuild);
        if plain(ui, &id, foot, false, words, cap, unarmed(armed)) {
            action = CardAction::Open(Action::OpenCharacter);
        }
    }
    // Until one is up the card may be put away: the fight goes on behind it.
    if !up {
        let id = id!("death.close");
        let words = w(W::DeathClose);
        if plain(ui, &id, foot, false, words, keys::ESCAPE, unarmed(armed)) {
            action = CardAction::Done;
        }
    }
    // What is left of the foot: that nothing is lost by it.
    let line = ui.line_of(Style::Small);
    let kept = match facts.bandages {
        true => [w(W::DeathLoseNothing), w(W::DeathBandages)].join(" "),
        false => w(W::DeathLoseNothing).to_string(),
    };
    let lines = crate::ui::wrap_measured(&kept, foot.w, |t| ui.measure(Style::Small, t));
    let y = foot.y + ((foot.h - line * lines.len() as f32) * 0.5).round();
    ui.words(
        Style::Small,
        Ink::Dim,
        Rect::new(foot.x, y, foot.w, 0.0),
        &kept,
    );
    if armed {
        if up {
            ui.focus_default(&go);
        }
        if ui.key(Key::Escape) || (up && ui.key(Key::Enter)) {
            action = CardAction::Done;
        }
    }
    action
}

/// Everything over the foot, from the top of `r`. Returns the height.
fn top<C: Canvas>(facts: &Facts, ui: &mut Ui<'_, C>, r: Rect, f: &Frame<'_>) -> f32 {
    let s = ui.scale;
    // The skull beside the title and how it happened.
    let side = MARK * s;
    let x = r.x + side + 10.0 * s;
    let beside = Rect::new(x, r.y, r.x + r.w - x, 0.0);
    let mut y = r.y + super::head(ui, beside, "", w(W::DeathTitle));
    let at = Rect::new(beside.x, y, beside.w, 0.0);
    y += ui.words(Style::Text, Ink::Bone, at, &facts.said);
    let at = Rect::new(r.x, r.y + ((y - r.y - side) * 0.5).round(), side, side);
    super::mark(ui, at, "card_dead", Ink::Bad);
    if !facts.rows.is_empty() {
        y = rule(ui, r, y);
        ui.text(Style::Text, Ink::Gold, r.x, y, w(W::DeathHitsHead));
        y += ui.line_of(Style::Text) + s;
        for one in &facts.rows {
            y += row(one, ui, Rect::new(r.x, y, r.w, 0.0)) + 3.0 * s;
        }
        y -= s;
    }
    y = rule(ui, r, y);
    ui.text(Style::Text, Ink::Gold, r.x, y, w(W::DeathTryHead));
    y += ui.line_of(Style::Text);
    // On an inset of the paper, measured first.
    let (pad_x, pad_y) = (8.0 * s, 4.0 * s);
    let room = Rect::new(r.x + pad_x, y + s + pad_y, r.w - 2.0 * pad_x, 0.0);
    let lines = |ui: &mut Ui<'_, C>| {
        facts.tries.iter().fold(0.0, |high, text| {
            let at = Rect::new(room.x, room.y + high, room.w, 0.0);
            high + sentence(ui, Ink::Bone, at, text, f)
        })
    };
    let mut high = 0.0;
    ui.dry_run(|ui| high = lines(ui));
    ui.inset(Rect::new(r.x, y + s, r.w, high + 2.0 * pad_y));
    lines(ui);
    y += high + 2.0 * pad_y + 2.0 * s;
    y = rule(ui, r, y);
    // Where, and when; once up, that.
    let mut x = r.x;
    let mut ink = Ink::Good;
    if facts.rise != Rise::Up {
        x += ui.text(Style::Text, Ink::Bone, x, y, facts.place()) + 5.0 * s;
        ink = Ink::Dim;
    }
    ui.text(Style::Text, ink, x, y, &facts.rise.when());
    y + ui.line_of(Style::Text) - r.y
}

/// A blow: its picture, who, with what under it, how much at the right, the last one
/// marked. Returns its height.
fn row<C: Canvas>(row: &Row, ui: &mut Ui<'_, C>, r: Rect) -> f32 {
    let s = ui.scale;
    let side = ICON * s;
    ui.icon(
        Rect::new(r.x, r.y, side, side),
        row.icon.as_deref(),
        "attack",
        IconState::Ready,
    );
    let x = r.x + side + 7.0 * s;
    let line = ui.line_of(Style::Text);
    // Who and with what on two lines; who alone stands in the middle of the picture.
    let (top, under) = if row.what.is_empty() {
        (r.y + crate::notice::drop_in(ui, Style::Text, side), None)
    } else {
        (r.y, Some(r.y + line - 2.0 * s))
    };
    ui.text(Style::Text, Ink::Bone, x, top, &row.who);
    if let Some(under) = under {
        ui.text(Style::Small, Ink::Dim, x, under, &row.what);
    }
    let mid = r.y + crate::notice::drop_in(ui, Style::Text, side);
    let right = r.x + r.w - ui.measure(Style::Text, &row.amount);
    ui.text(Style::Text, Ink::Bone, right.round(), mid, &row.amount);
    if row.last {
        let words = w(W::DeathLast);
        let wide = ui.measure(Style::Small, words) + 8.0 * s;
        let y = r.y + ((side - 13.0 * s) * 0.5).round();
        ui.chip((right - wide - 7.0 * s).round(), y, words, false);
    }
    side
}
