//! The smithy (ITEMS.md 6.6): the smith's shop and the forge. Two screens, each opened with
//! `E` standing at its place in the town, built as the bag's are (`bag.rs`): every list is
//! asked for when the screen opens and after something the person did; what is picked is
//! picked by what it is; nothing is said that the hub did not say. Buying and forging
//! are said to the zone, which knows where the body stands; what a craft would make,
//! and its fee, the hub says before anything is paid (`PlayerEcon::CraftView`).
//!
//! The **shop** (`shop.rs`): the smith's wares, a row a layer, each part with its price
//! under it; the picked one in words beside them; **Buy**. The **forge** (`forge.rs`, drawn
//! by `forge_view.rs`): the templates the forge makes, the picked one's layers as slots,
//! the parts of the inventory as a grid beside them; a part clicked goes into the first
//! free slot of its layer, dragged it goes where it is dropped, dragged back out it is a
//! part again; the words of what the slots would make and the fee, as the hub reads them;
//! **Forge**.

use gm_hub_proto::player::{PlayerEcon, PlayerEconReply, PlayerRequest, PlayerResponse};
use gm_hub_proto::protocol::{
    CharacterId, CraftTemplate, ItemSummary, PLACE_NONE, SessionId, Ware,
};
use gm_words::{Arg, P, W, count, num, say, w};
use web_time::Instant;

use crate::bag::{Asked, ItemLooks};
use crate::goods::{self, around, endless};
use crate::hub::{Answer, HubApi, Pending};
use crate::id;
use crate::ui::{self, Canvas, Column, Id, Ink, ListEvent, NONE, Rect, Row, SlotThing, Style, Ui};

mod forge;
mod forge_view;
mod shop;
pub use forge::Forge;
pub use shop::Smithy;

/// Six slots across, a shelf's (the content's widest layer has six) and the parts'.
const COLS: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub enum SmithyAction {
    None,
    Close,
    /// Said to the zone (`FromClient::SmithBuy`).
    Buy {
        material: String,
        price: i64,
    },
    /// Said to the zone (`FromClient::Infuse`): the Essence into the weapon in hand.
    Infuse {
        fee: i64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum ForgeAction {
    None,
    Close,
    /// Said to the zone (`FromClient::Forge`).
    Forge {
        template: String,
        components: Vec<i64>,
        fee: i64,
    },
}

/// What the hub was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    Wares,
    Inventory,
    /// A preview, by its number: an older one's answer is not taken.
    Preview(u32),
}

/// The asks of a screen and their answers: the hub's part of both screens.
struct Asks {
    session: SessionId,
    character: CharacterId,
    asks: Vec<(Ask, Pending<Answer>)>,
    serial: u32,
}

impl Asks {
    fn new(session: SessionId, character: CharacterId) -> Asks {
        Asks {
            session,
            character,
            asks: Vec::new(),
            serial: 0,
        }
    }

    fn ask(&mut self, hub: &dyn HubApi, what: Ask, op: PlayerEcon) {
        let req = PlayerRequest::Econ {
            session: self.session,
            character: self.character,
            op,
        };
        self.asks.push((what, hub.call(req)));
    }

    /// The answers that have come, each with what it answers.
    fn take(&mut self) -> Vec<(Ask, Answer)> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < self.asks.len() {
            match self.asks[i].1.take() {
                Some(answer) => {
                    let (what, _) = self.asks.remove(i);
                    out.push((what, answer));
                }
                None => i += 1,
            }
        }
        out
    }

    fn waiting(&self) -> bool {
        !self.asks.is_empty()
    }
}

/// The last thing said on a screen, and whether it is a refusal.
#[derive(Default)]
struct Notice {
    text: String,
    bad: bool,
}

impl Notice {
    fn say(&mut self, text: impl Into<String>, bad: bool) {
        self.text = text.into();
        self.bad = bad;
    }

    fn clear(&mut self) {
        self.say("", false);
    }

    fn drawn(&self) -> (String, [f32; 4]) {
        (
            self.text.clone(),
            if self.bad { ui::WARN } else { ui::TEXT },
        )
    }
}

/// A sentence with one name in it.
fn with_item(key: W, item: &str) -> String {
    say(key, &[("item", item.into())])
}

fn not_done(key: W, why: &str) -> String {
    say(key, &[("why", (&goods::heard(why)).into())])
}

/// The price of a thing against the purse, when it is too dear: why the button is off.
fn too_dear(key: W, price: i64, have: Option<i64>) -> Option<String> {
    let have = have.filter(|have| *have < price)?;
    let (price, have) = (num::coin(price), num::coin(have));
    Some(say(
        key,
        &[("coin", (&price).into()), ("have", (&have).into())],
    ))
}

/// How wide a row of six slots is.
fn grid_wide<C: Canvas>(ui: &Ui<'_, C>) -> f32 {
    COLS as f32 * ui.slot_side() + (COLS - 1) as f32 * 2.0 * ui.scale
}

fn heading<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, text: &str) {
    ui.text(Style::Text, Ink::Gold, r.x, r.y, text);
}

#[cfg(test)]
mod tests;
