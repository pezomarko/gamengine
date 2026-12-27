//! What a pass paid, in words and numbers, and where it paid none, why (ECONOMY.md 12.1).
//! What was paid is the zone's word (`TrialResult::reward`: what went into the inventory);
//! what the stage has to give is the pack's.

use gm_core::build::{Reward, StageDef};
use gm_net::control::TrialResult;
use gm_words::{P, W, count, num, say, w};

use crate::ui::{Canvas, IconState, Ink, Rect, Style, Ui};

/// The template a stage's kits are of.
pub(crate) const KIT: &str = "kit";
/// The picture beside a thing paid, in dots, and the room after its words.
const SIDE: f32 = 16.0;
const APART: f32 = 14.0;

/// What the fight itself gave (`FromZone::Loot`): the things by name, each with its picture's
/// key, and coin; and all of it as one list in words.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Dropped {
    pub list: String,
    pub things: Vec<(String, Option<String>)>,
    pub coin: u32,
}

/// What a pass paid.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Pay {
    pub given: Reward,
    /// The bandage's picture.
    pub kit: Option<String>,
    /// What the fight gave beside it.
    pub dropped: Option<Dropped>,
    /// What came of it beside the things, a sentence each.
    pub also: Vec<String>,
    /// Why something did not come, a sentence each.
    pub why: Vec<String>,
    /// The stage pays coin and this first pass brought none: the zone's sentence on that
    /// comes right after the verdict (`App::on_trial`).
    pub owed: bool,
}

impl Pay {
    /// The pay of a pass (a fight not passed has none and nothing is said of it).
    /// `dropped` is what the fight itself gave.
    /// `held` is how many bandages one had before it, where that is known.
    pub(crate) fn of(
        r: &TrialResult,
        stage: &StageDef,
        dropped: Option<&Dropped>,
        held: Option<u16>,
    ) -> Pay {
        let mut pay = Pay::default();
        if !r.passed {
            return pay;
        }
        if !r.first {
            pay.why.push(w(W::StagecardAgainPays).to_string());
            return pay;
        }
        pay.given = r.reward;
        if r.reward.ammo {
            pay.also.push(w(W::StagecardShot).to_string());
        }
        if stage.reward.kits > 0 && r.reward.kits == 0 {
            // (What finds no room in the inventory is not paid either.)
            let full = held.is_some_and(|n| n >= stage.reward.kits as u16);
            let why = if full {
                W::StagecardKitsFull
            } else {
                W::StagecardKitsNone
            };
            pay.why.push(w(why).to_string());
        }
        pay.dropped = dropped.cloned();
        if dropped.is_none() && stage.reward == Reward::default() {
            pay.why.push(w(W::StagecardNoCoin).to_string());
        }
        pay.owed = stage.reward.coin > 0 && r.reward.coin == 0;
        pay
    }

    /// The zone's word on a coin that went elsewhere.
    pub(crate) fn told(&mut self, why: &str) {
        self.owed = false;
        self.why.insert(0, why.to_string());
    }

    /// The things, each in words with its number: `2 silver`, `3 bandages`.
    fn things(&self) -> Vec<String> {
        let mut list = Vec::new();
        if self.given.coin > 0 {
            list.push(num::coin(self.given.coin.into()));
        }
        if self.given.kits > 0 {
            list.push(count(P::StagecardKits, self.given.kits as i64, &[]));
        }
        list
    }

    /// All of it as sentences: a banner's, the chat log's.
    pub(crate) fn sentences(&self) -> Vec<String> {
        let list = gm_words::joined(&self.things(), W::ListAnd);
        let gets = (!list.is_empty()).then(|| say(W::StagecardGets, &[("list", (&*list).into())]));
        let gave = self
            .dropped
            .as_ref()
            .map(|d| say(W::StagecardDropped, &[("list", d.list.as_str().into())]));
        gets.into_iter()
            .chain(self.also.iter().cloned())
            .chain(gave)
            .chain(self.why.iter().cloned())
            .collect()
    }

    /// The things in a row, each with its picture, and the sentences under them. Returns
    /// the height.
    pub(super) fn draw<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect) -> f32 {
        let mut y = r.y;
        let paid: Vec<Thing<'_>> = self
            .things()
            .into_iter()
            .enumerate()
            .map(|(i, words)| match i == 0 && self.given.coin > 0 {
                true => (words, COIN),
                false => (words, Picture::Of(self.kit.as_deref())),
            })
            .collect();
        y += row(ui, Rect::new(r.x, y, r.w, 0.0), "", &paid);
        let lines = |ui: &mut Ui<'_, C>, y: f32, ink: Ink, lines: &[String]| {
            let mut high = 0.0;
            for text in lines {
                high += ui.words(Style::Text, ink, Rect::new(r.x, y + high, r.w, 0.0), text);
            }
            high
        };
        y += lines(ui, y, Ink::Bone, &self.also);
        if let Some(dropped) = &self.dropped {
            let mut gave: Vec<Thing<'_>> = dropped
                .things
                .iter()
                .map(|(name, icon)| (name.clone(), Picture::Of(icon.as_deref())))
                .collect();
            if dropped.coin > 0 {
                gave.push((num::coin(dropped.coin.into()), COIN));
            }
            y += row(
                ui,
                Rect::new(r.x, y, r.w, 0.0),
                w(W::StagecardDroppedHead),
                &gave,
            );
            if !dropped.things.is_empty() {
                let what_for = [w(W::StagecardDroppedFor).to_string()];
                y += lines(ui, y, Ink::Dim, &what_for);
            }
        }
        y += lines(ui, y, Ink::Dim, &self.why);
        y - r.y
    }
}

/// A thing on the card: its words, and the picture before them.
type Thing<'p> = (String, Picture<'p>);

#[derive(Clone, Copy)]
enum Picture<'p> {
    /// An icon by its key (`None`: the glyph of its kind).
    Of(Option<&'p str>),
    /// A piece of the skin, 12 dots.
    Piece(&'static str),
}

const COIN: Picture<'static> = Picture::Piece("coin_silver");

/// Things side by side from the left of `r` after `head`, each its picture and its words; one
/// that would pass the right edge begins the next row. Returns the height (0 for none).
fn row<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, head: &str, things: &[Thing<'_>]) -> f32 {
    if things.is_empty() {
        return 0.0;
    }
    let s = ui.scale;
    let side = SIDE * s;
    let high = ui.line_of(Style::Text).max(side + 2.0 * s);
    let drop = crate::notice::drop_in(ui, Style::Text, high);
    let (mut x, mut y) = (r.x, r.y);
    if !head.is_empty() {
        x += ui.text(Style::Text, Ink::Bone, x, y + drop, head) + 8.0 * s;
    }
    let from = x;
    for (words, picture) in things {
        let wide = side + 5.0 * s + ui.measure(Style::Text, words);
        if x > from && x + wide > r.x + r.w {
            (x, y) = (from, y + high);
        }
        let py = y + ((high - side) * 0.5).round();
        match picture {
            Picture::Piece(piece) => {
                // The skin's coin is 12 dots: at its own size.
                let (coin, inset) = (12.0 * s, 2.0 * s);
                ui.canvas.image(x, py + inset, coin, coin, piece, [1.0; 4]);
                x += coin + 4.0 * s;
            }
            Picture::Of(key) => {
                ui.icon(Rect::new(x, py, side, side), *key, "item", IconState::Ready);
                x += side + 5.0 * s;
            }
        }
        x += ui.text(Style::Text, Ink::Bone, x, y + drop, words) + APART * s;
    }
    y + high - r.y
}
