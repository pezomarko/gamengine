//! The result of a stage (mockup 08): what happened, whether it counted and why, what one
//! got, what is next; who did what behind a button. Every number is the zone's
//! (`TrialResult`).

use gm_core::build::{ContentPack, StageDef};
use gm_net::control::{ARRIVAL, Did, RoleLens, TrialFailure, TrialResult, Wash};
use gm_words::{Arg, P, W, count, find, num, part, say, w};

use super::pay::Pay;
use super::{CardAction, height, lead, middle, plain, rule, unarmed};
use crate::id;
use crate::keys::{self, Action};
use crate::notice::{Banner, Frame};
use crate::ui::{self, Canvas, Ink, Key, Rect, Style, Ui};

/// Foes that are back within this can be waited for; for longer the card says so, and that
/// one may go on (a stage may be passed out of its order: START.md 5).
const SOON_SECS: u32 = 60;
/// The least own part that is a number on the card, per mille: under it a player reads "0%".
const LEAST_SAID: u16 = 5;
/// The rows of "Who did what": the player's, and the five who did the most.
const ROWS: usize = 6;
/// The tick at the head of a stage passed, in dots: the skin's own size.
const MARK: f32 = 32.0;

/// A row of "Who did what": a name; what it did, in points of health (`Did`); and its part of
/// all its side did, in percent.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Share {
    pub name: String,
    pub did: Did,
    pub part: u32,
    /// The player's own.
    pub own: bool,
}

/// What the card says, made once from the verdict.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    /// The stage's key, and its trial's.
    pub stage: String,
    pub trial: String,
    pub passed: bool,
    pub over: String,
    pub title: String,
    /// Two or three facts: a value and what it is of.
    pub tiles: Vec<(String, String)>,
    /// Whether it counts and why; empty for a stage that asks nothing.
    pub why: String,
    /// Not passed: what would have counted, a line each.
    pub how: Vec<String>,
    /// Not passed: when its keepers stand there again, in the frames' own seconds, by the
    /// zone's word (`TrialResult::back`); none: they stood there already.
    pub back: Option<f32>,
    /// Not passed, in a place that is made new when it is empty (START.md 5, "Doors"): a
    /// room is fought once until then.
    pub once: bool,
    /// What the pass opened (told a moment after the verdict).
    pub unlock: Option<super::unlock::Facts>,
    /// What it leads to, for a pass that opens no cell and pays nothing: a sentence.
    pub gives: String,
    /// What it paid, and why where it paid none.
    pub pay: Pay,
    /// The next stage: its name, and what to do there.
    pub next: Option<(String, String)>,
    pub shares: Vec<Share>,
    /// The health the player's own blows took off his own side.
    pub own_side: u16,
    /// "Who did what" is unfolded.
    pub open: bool,
}

/// What a verdict is read against.
pub(crate) struct Around<'a> {
    pub pack: &'a ContentPack,
    /// The trials passed before this one was told.
    pub passed: &'a [String],
    /// The zone one stands in.
    pub here: &'a str,
    /// The frames' own seconds now.
    pub now: f32,
    /// What the fight itself gave (`FromZone::Loot`), in words.
    pub dropped: Option<&'a super::pay::Dropped>,
    /// The bandage's picture, and how many one had, where that is known.
    pub kit: Option<String>,
    pub held: Option<u16>,
}

/// A per mille as a player reads it.
fn pct(per_mille: u16) -> String {
    num::pct(per_mille as f32 / 1000.0)
}

/// Why a fight did not count, in the table's words.
pub(crate) fn why_not(failure: TrialFailure) -> String {
    let secs = |s: u32| num::secs(s.saturating_mul(1000));
    match failure {
        // (Never told as a verdict: a fight won and not washed off waits for the shrine.)
        TrialFailure::Unwashed => String::new(),
        TrialFailure::TooSlow { secs: s, limit } => say(
            W::TrialcardTooSlow,
            &[
                ("secs", secs(s).as_str().into()),
                ("limit", secs(limit).as_str().into()),
            ],
        ),
        TrialFailure::Deaths { deaths, limit } => count(
            P::TrialcardDeaths,
            deaths as i64,
            &[("limit", (limit as u32).into())],
        ),
        TrialFailure::Humans { .. } => w(W::TrialcardHumans).to_string(),
        TrialFailure::Role { lens, have, need } => say(
            match lens {
                RoleLens::Damage => W::TrialcardDamage,
                RoleLens::Tank => W::TrialcardTank,
                RoleLens::Healing => W::TrialcardHealing,
                RoleLens::Command => W::TrialcardCommand,
            },
            &[
                ("have", pct(have).as_str().into()),
                ("need", pct(need).as_str().into()),
            ],
        ),
        TrialFailure::Practised => w(W::TrialcardPractised).to_string(),
        // (Which stage comes first is the pack's to say, and what he did is the result's:
        // `Facts::lost`.)
        TrialFailure::OutOfTurn { .. } | TrialFailure::OwnShare { .. } | TrialFailure::NotThere => {
            String::new()
        }
    }
}

/// The stage after this verdict, by name, and what to do there; nothing when all are done.
pub(crate) fn next_stage(
    pack: &ContentPack,
    passed: &[String],
    just: &str,
    here: &str,
) -> Option<(String, String)> {
    let mut done = passed.to_vec();
    // (Who has passed a fight has landed a blow: the zone's word of the first one may be a
    // round trip behind.)
    done.extend([just, ARRIVAL].map(str::to_string));
    let (_, stage) = pack.current_stage(&done)?;
    let name = find("stage", &stage.key, "name").unwrap_or(&stage.name);
    let todo = crate::words::objective(&stage.key, &stage.zone, here)
        .unwrap_or_else(|| stage.task.clone());
    Some((name.to_string(), todo))
}

/// "Next: The Hall."
pub(crate) fn next_line(name: &str) -> String {
    say(W::StagecardNext, &[("stage", name.into())])
}

impl Facts {
    /// The card of a stage's verdict; `None` for a trial that is no stage (a role's).
    pub(crate) fn of(r: &TrialResult, around: &Around<'_>) -> Option<Facts> {
        let pack = around.pack;
        let (n, stage) = pack.stage_of(&r.key)?;
        let name = find("stage", &stage.key, "name").unwrap_or(&stage.name);
        let (n, max) = pack.in_part(n);
        let numbered = [("n", n.into()), ("max", max.into())];
        let (over, title) = if r.passed {
            let done = find("stage", &stage.key, "done").unwrap_or(name);
            (say(W::StagecardOverDone, &numbered), done.to_string())
        } else {
            let title = say(W::StagecardTitleNot, &[("stage", name.into())]);
            (say(W::StagecardOverNot, &numbered), title)
        };
        // The own part is asked for by some stages only (`trials.toml` `own`): where it is
        // not, neither the part nor a rule is shown.
        let asks = pack.trials.iter().any(|t| t.key == r.key && t.own > 0);
        let mut facts = Facts {
            stage: stage.key.clone(),
            trial: r.key.clone(),
            passed: r.passed,
            over,
            title,
            tiles: tiles(r, asks),
            shares: shares(r),
            own_side: r.own_side,
            ..Facts::default()
        };
        if r.passed {
            facts.won(r, stage, around, asks);
        } else {
            facts.lost(r, around.pack, around.now);
        }
        Some(facts)
    }

    /// The banner that says it: of a pass nobody fought in beside one, and of any while there
    /// is no time for a card. The skill it opened with what was done, paid and is next; else
    /// what it paid, or why it did not count.
    pub(crate) fn news(&self) -> Banner {
        let pay = self.pay.sentences().join(" ");
        let Some(unlock) = &self.unlock else {
            let line = if self.passed { &pay } else { &self.why };
            return Banner::news(self.title.clone(), line.clone());
        };
        let mut done = say(
            W::StagecardGetsText,
            &[("text", self.title.as_str().into())],
        );
        if !pay.is_empty() {
            done = format!("{done} {pay}");
        }
        let next = self.next.as_ref().map(|(name, _)| next_line(name));
        unlock.banner(done, next.unwrap_or_default())
    }

    fn won(&mut self, r: &TrialResult, stage: &StageDef, around: &Around<'_>, asks: bool) {
        if asks {
            let own = crate::words::own(r.own_part, r.need, &r.acts);
            let by_blow = r.last_blow && !own.enough();
            // The last blow makes it one's own whatever the part; the wash is what a stage
            // that asks for one was about (who was only poisoned there and washed it off has
            // no part of the fight); else what most of the part was made of does.
            let mix = [r.mix.fought, r.mix.guarded, r.mix.mended, r.mix.helped];
            self.why = match (r.wash, by_blow) {
                (Wash::Done, _) => w(W::StagecardWashCounts).to_string(),
                (_, true) => w(W::StagecardBlowCounts).to_string(),
                _ => own.counts(mix),
            };
        }
        self.pay = Pay {
            kit: around.kit.clone(),
            ..Pay::of(r, stage, around.dropped, around.held)
        };
        // A pass that opens no cell and pays nothing still leads somewhere.
        let gives = find("stage", &stage.key, "gives").filter(|gives| !gives.is_empty());
        if let Some(gives) = gives
            && stage.opens == 0
            && stage.reward == Default::default()
        {
            self.gives = say(W::StagecardGetsText, &[("text", gives.into())]);
        }
        self.next = next_stage(around.pack, around.passed, &r.key, around.here);
    }

    fn lost(&mut self, r: &TrialResult, pack: &ContentPack, now: f32) {
        if let Some(failure) = r.failure {
            self.why = match failure {
                TrialFailure::OutOfTurn { first } => pack
                    .stages
                    .get(first as usize)
                    .map_or_else(String::new, |s| gm_words::order::out_of_turn(&s.key)),
                TrialFailure::OwnShare { .. } => {
                    crate::words::own(r.own_part, r.need, &r.acts).why_not(true)
                }
                TrialFailure::NotThere => part::Own::default().why_not(false),
                failure => why_not(failure),
            };
            if matches!(
                failure,
                TrialFailure::OwnShare { .. } | TrialFailure::NotThere
            ) {
                self.how.push(part::what_counts(r.role).to_string());
            }
        }
        self.back = r.back.map(|secs| now + secs as f32);
        let map = (pack.trials.iter())
            .find(|t| t.key == r.key)
            .map(|t| &t.map);
        self.once = r.back.is_none() && pack.raids.iter().any(|raid| Some(&raid.map) == map);
    }

    /// Seconds until its keepers stand there again, counted down while the card is read.
    fn back_in(&self, time: f32) -> u32 {
        self.back.map_or(0.0, |at| (at - time).max(0.0)).ceil() as u32
    }
}

/// The two or three facts of the fight.
fn tiles(r: &TrialResult, asks: bool) -> Vec<(String, String)> {
    let died = match r.party_deaths {
        0 => w(W::StagecardNobody).to_string(),
        n => count(P::StagecardSome, n as i64, &[]),
    };
    let mut tiles = vec![
        (
            num::secs(r.secs.saturating_mul(1000)),
            w(W::StagecardTimeOf).to_string(),
        ),
        (died, w(W::StagecardSideOf).to_string()),
    ];
    // (Nothing of one's own is said in words under the tiles and never as "0%", which read
    // as an insult: START.md 5.)
    if asks && r.own_part >= LEAST_SAID {
        tiles.push((part::pct(r.own_part), w(W::StagecardPartOf).to_string()));
    } else if r.last_blow {
        tiles.push((
            w(W::StagecardBlow).to_string(),
            w(W::StagecardBlowOf).to_string(),
        ));
    }
    tiles
}

/// Who did what: the player first, always, whatever it was ("You 0%" is the point of the page
/// where a fight did not count), then the others by what they did. Empty for one who fought
/// alone.
fn shares(r: &TrialResult) -> Vec<Share> {
    if r.side.len() <= 1 {
        return Vec::new();
    }
    let parts = parts(
        r.own_part,
        &r.side[1..]
            .iter()
            .map(|of| of.did.work())
            .collect::<Vec<_>>(),
    );
    let rows = r.side.iter().zip(parts).enumerate();
    rows.take(ROWS)
        .map(|(i, (of, part))| Share {
            name: match i {
                0 => w(W::StagecardYou).to_string(),
                _ => of.name.clone(),
            },
            did: of.did,
            part,
            own: i == 0,
        })
        .collect()
}

/// The parts of the whole in percent, the own first, that add up to a hundred: the own is what
/// the card says above (`own_part`, per mille), the others share the rest by their work, the
/// ones the rounding cut most getting what it left. All nothing where nobody did anything.
fn parts(own: u16, others: &[u32]) -> Vec<u32> {
    let all: u64 = others.iter().map(|work| *work as u64).sum();
    let mine = u32::from(part::whole(own));
    let rest = if all == 0 {
        0
    } else {
        100 - mine.min(100) as u64
    };
    let mut out: Vec<u32> = vec![mine];
    let share = |work: &u32| (*work as u64 * rest, all.max(1));
    out.extend(others.iter().map(share).map(|(n, of)| (n / of) as u32));
    let left = rest - out[1..].iter().map(|p| *p as u64).sum::<u64>();
    let mut cut: Vec<usize> = (0..others.len()).collect();
    cut.sort_by_key(|i| {
        let (n, of) = share(&others[*i]);
        std::cmp::Reverse(n % of)
    });
    for i in cut.into_iter().take(left as usize) {
        out[i + 1] += 1;
    }
    out
}

/// Draw the card; its height is the taller of its two faces, so that unfolding who did what
/// moves nothing.
pub(super) fn draw<C: Canvas>(
    facts: &mut Facts,
    ui: &mut Ui<'_, C>,
    slot: Rect,
    f: &Frame<'_>,
    armed: bool,
) -> CardAction {
    let s = ui.scale;
    let mut high = height(ui, slot, super::WIDE, |ui, r| top(facts, ui, r, f));
    if !facts.shares.is_empty() {
        let table = height(ui, slot, super::WIDE, |ui, r| {
            table(facts, ui, r, r.y) - r.y + summary(facts, ui, r)
        });
        high = high.max(table);
    }
    let foot_h = (super::LEAD_H + 9.0) * s;
    let r = super::paper(ui, slot, super::WIDE, high + foot_h);
    if facts.open {
        let y = r.y + summary(facts, ui, r);
        table(facts, ui, r, y);
    } else {
        top(facts, ui, r, f);
    }
    let mut foot = r;
    let mut foot = foot.cut_bottom(super::LEAD_H * s);
    buttons(facts, ui, &mut foot, f, armed)
}

fn buttons<C: Canvas>(
    facts: &mut Facts,
    ui: &mut Ui<'_, C>,
    foot: &mut Rect,
    f: &Frame<'_>,
    armed: bool,
) -> CardAction {
    let off = unarmed(armed);
    let go = id!("result.go");
    let soon = !facts.once && facts.back_in(f.time) <= SOON_SECS;
    let words = if !facts.passed && soon {
        W::StagecardAgain
    } else {
        W::StagecardGoOn
    };
    let mut action = CardAction::None;
    if lead(ui, &go, foot, w(words), off) {
        action = CardAction::Done;
    }
    // The journey's map, once there is one to open.
    if keys::screen_key(Action::OpenJourney).is_some() {
        let cap = keys::cap(Action::OpenJourney, f.keys, f.platform);
        let id = id!("result.journey");
        if plain(ui, &id, foot, false, w(W::JourneyTitle), cap, off) {
            action = CardAction::Open(Action::OpenJourney);
        }
    }
    if !facts.shares.is_empty() {
        let words = if facts.open {
            W::StagecardBack
        } else {
            W::StagecardWho
        };
        if plain(ui, &id!("result.who"), foot, true, w(words), "", off) {
            facts.open = !facts.open;
            // Enter stays what the gold button says it is.
            ui.focus(&go);
        }
    }
    if armed {
        ui.focus_default(&go);
        // Enter that no button took, and Escape, are the card's own: it is read.
        if ui.key(Key::Enter) || ui.key(Key::Escape) {
            action = CardAction::Done;
        }
    }
    action
}

/// The head, the facts of the fight and whether it counts. Returns the height.
fn summary<C: Canvas>(facts: &Facts, ui: &mut Ui<'_, C>, r: Rect) -> f32 {
    let s = ui.scale;
    let side = MARK * s;
    let title = Rect::new(r.x, r.y, r.w - side - 6.0 * s, 0.0);
    let high = super::head(ui, title, &facts.over, &facts.title);
    if facts.passed {
        let at = Rect::new(
            r.x + r.w - side,
            r.y + ((high - side) * 0.5).round(),
            side,
            side,
        );
        super::mark(ui, at, "card_done", Ink::Good);
    }
    let mut y = r.y + high + 5.0 * s;
    let gap = 6.0 * s;
    let n = facts.tiles.len().max(1) as f32;
    let wide = ((r.w - gap * (n - 1.0)) / n).floor();
    // (A line of a face has its air under its letters: more is kept over them.)
    let pad = 6.0 * s;
    let high = pad + 3.0 * s + ui.line_of(Style::Head) + ui.line_of(Style::Small);
    for (i, (value, of)) in facts.tiles.iter().enumerate() {
        let t = Rect::new((r.x + i as f32 * (wide + gap)).round(), y, wide, high);
        ui.inset(t);
        middle(ui, Style::Head, Ink::Bone, t, y + pad, value);
        let under = y + pad + ui.line_of(Style::Head);
        middle(ui, Style::Small, Ink::Dim, t, under, of);
    }
    y += high + 5.0 * s;
    if !facts.why.is_empty() {
        let at = Rect::new(r.x, y, r.w, 0.0);
        let ink = if facts.passed { Ink::Good } else { Ink::Bad };
        y += ui.words(Style::Text, ink, at, &facts.why);
    }
    y - r.y
}

/// The card's first face from the top of `r`: the summary, then what one got and what is
/// next, or what to do about it. Returns the height.
fn top<C: Canvas>(facts: &Facts, ui: &mut Ui<'_, C>, r: Rect, f: &Frame<'_>) -> f32 {
    let s = ui.scale;
    let mut y = r.y + summary(facts, ui, r);
    let line = |ui: &mut Ui<'_, C>, ink: Ink, y: f32, text: &str| {
        ui.words(Style::Text, ink, Rect::new(r.x, y, r.w, 0.0), text)
    };
    if !facts.passed {
        y = rule(ui, r, y);
        ui.text(Style::Text, Ink::Gold, r.x, y, w(W::DeathTryHead));
        y += ui.line_of(Style::Text);
        for how in &facts.how {
            y += line(ui, Ink::Bone, y, how);
        }
        let now = match facts.back_in(f.time) {
            _ if facts.once => w(W::StagecardBackNew).to_string(),
            0 => w(W::StagecardBackNow).to_string(),
            secs => part::back_in(secs),
        };
        y += line(ui, Ink::Bone, y, &now);
        // (And what to do about it: when the dungeon is new.)
        if facts.once {
            y += line(ui, Ink::Bone, y, gm_words::order::new_when());
        }
    }
    if let Some(unlock) = &facts.unlock {
        y = rule(ui, r, y);
        y += unlock.draw(ui, Rect::new(r.x, y, r.w, 0.0), f);
    }
    let pays = facts.passed && (!facts.gives.is_empty() || facts.pay != Pay::default());
    if pays {
        if facts.unlock.is_none() {
            y = rule(ui, r, y);
            ui.text(Style::Text, Ink::Gold, r.x, y, w(W::StagecardGetsHead));
            y += ui.line_of(Style::Text);
        } else {
            y += 3.0 * s;
        }
        if !facts.gives.is_empty() {
            y += line(ui, Ink::Bone, y, &facts.gives);
        }
        y += facts.pay.draw(ui, Rect::new(r.x, y, r.w, 0.0));
    }
    if let Some((name, todo)) = &facts.next {
        y = rule(ui, r, y);
        let name = next_line(name);
        let x = r.x + ui.text(Style::Text, Ink::Bone, r.x, y, &name) + 5.0 * s;
        // What to do there beside the name where it fits, else under it.
        if x + ui.measure(Style::Text, todo) <= r.x + r.w {
            ui.text(Style::Text, Ink::Dim, x, y, todo);
            y += ui.line_of(Style::Text);
        } else {
            y += ui.line_of(Style::Text);
            y += line(ui, Ink::Dim, y, todo);
        }
    }
    y - r.y
}

/// Who did what, from `y`: a row each, the player's on a band of its own; the points of what
/// each did by its kinds, which are all of its work, and its part of the whole. (A kind nobody
/// did anything of is no column, but for the first three: that a side healed nothing is
/// news.) Returns the foot.
fn table<C: Canvas>(facts: &Facts, ui: &mut Ui<'_, C>, r: Rect, y: f32) -> f32 {
    let s = ui.scale;
    let mut y = rule(ui, r, y);
    let row = ui.line_of(Style::Text);
    type Kind = (W, fn(&Did) -> u32);
    let kinds: [Kind; 4] = [
        (W::StagecardDamage, |did| did.damage),
        (W::StagecardMixGuarded, |did| did.guarded),
        (W::StagecardHealing, |did| did.healed),
        (W::StagecardMixHelped, |did| did.helped),
    ];
    let helped = facts.shares.iter().any(|share| share.did.helped > 0);
    let kinds = &kinds[..if helped { 4 } else { 3 }];
    let columns = kinds.len() + 1;
    let wide = (62.0 * s).min((r.w * 0.7 / columns as f32).floor());
    let cells = |ui: &mut Ui<'_, C>, y: f32, ink: Ink, name: &str, cells: &[String]| {
        ui.text(Style::Text, ink, r.x, y, name);
        for (i, text) in cells.iter().enumerate() {
            let right = r.x + r.w - (columns - 1 - i) as f32 * wide;
            let x = (right - ui.measure(Style::Text, text)).round();
            ui.text(Style::Text, ink, x, y, text);
        }
    };
    let heads = kinds.iter().map(|(head, _)| w(*head).to_string());
    let heads: Vec<String> = heads.chain([w(W::StagecardPart).to_string()]).collect();
    cells(ui, y, Ink::Gold, w(W::StagecardBeside), &heads);
    y += row;
    for share in &facts.shares {
        if share.own {
            let band = Rect::new(r.x - 4.0 * s, y - 2.0 * s, r.w + 8.0 * s, row);
            ui.canvas.layer(ui::LAYER_PLATES);
            ui.canvas
                .frame(band.x, band.y, band.w, band.h, "row_on_paper", s, [1.0; 4]);
            ui.canvas.layer(ui::LAYER_INK);
        }
        let points = kinds.iter().map(|(_, of)| of(&share.did).to_string());
        let points: Vec<String> = points
            .chain([num::pct(share.part as f32 / 100.0)])
            .collect();
        cells(ui, y, Ink::Bone, &share.name, &points);
        y += row;
        // Under his own row, and no work of his: the wounds he gave his own side.
        if share.own && facts.own_side > 0 {
            let n = Arg::Int(facts.own_side as i64);
            let said = say(W::StagecardOwnSide, &[("n", n)]);
            y += ui.words(Style::Text, Ink::Bad, Rect::new(r.x, y, r.w, 0.0), &said);
        }
    }
    y
}
