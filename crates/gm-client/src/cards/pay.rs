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

/// What a pass paid.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Pay {
    pub given: Reward,
    /// The bandage's picture.
    pub kit: Option<String>,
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
        dropped: Option<&str>,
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
        if let Some(list) = dropped {
            pay.also
                .push(say(W::StagecardDropped, &[("list", list.into())]));
        } else if stage.reward == Reward::default() {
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
        let list = match self.things().as_slice() {
            [] => None,
            [one] => Some(one.clone()),
            [a, b, ..] => Some(say(
                W::StagecardAnd,
                &[("a", a.as_str().into()), ("b", b.as_str().into())],
            )),
        };
        list.map(|list| say(W::StagecardGets, &[("list", list.as_str().into())]))
            .into_iter()
            .chain(self.also.iter().chain(&self.why).cloned())
            .collect()
    }

    /// The things in a row, each with its picture, and the sentences under them. Returns
    /// the height.
    pub(super) fn draw<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect) -> f32 {
        let s = ui.scale;
        let line = ui.line_of(Style::Text);
        let mut y = r.y;
        let things = self.things();
        if !things.is_empty() {
            let side = SIDE * s;
            let row = line.max(side + 2.0 * s);
            let drop = crate::notice::drop_in(ui, Style::Text, row);
            let py = y + ((row - side) * 0.5).round();
            let mut x = r.x;
            for (i, words) in things.iter().enumerate() {
                if i == 0 && self.given.coin > 0 {
                    // The skin's coin is 12 dots: at its own size.
                    let (coin, inset) = (12.0 * s, 2.0 * s);
                    ui.canvas
                        .image(x, py + inset, coin, coin, "coin_silver", [1.0; 4]);
                    x += coin + 4.0 * s;
                } else {
                    let at = Rect::new(x, py, side, side);
                    ui.icon(at, self.kit.as_deref(), "item", IconState::Ready);
                    x += side + 5.0 * s;
                }
                x += ui.text(Style::Text, Ink::Bone, x, y + drop, words) + APART * s;
            }
            y += row;
        }
        for (ink, lines) in [(Ink::Bone, &self.also), (Ink::Dim, &self.why)] {
            for text in lines {
                y += ui.words(Style::Text, ink, Rect::new(r.x, y, r.w, 0.0), text);
            }
        }
        y - r.y
    }
}
