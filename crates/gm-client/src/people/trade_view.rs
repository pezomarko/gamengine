//! How a trade is drawn (PARTY.md 8.3): the two offers one above the other on the left,
//! what is carried on the right, the coin to give, what is said, the buttons.

use super::trade::Since;
use super::*;

/// Six slots across: an offer's row and the inventory's four.
const COLS: usize = 6;
const CARRIED_ROWS: usize = 4;

/// What was asked of the trade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Do {
    Offer(i64),
    TakeBack(i64),
    SetCoin,
    Accept,
    /// Cancel; or Close, when it is over.
    Cancel,
}

/// Every thing on the page with the word that is said of it, for the tips.
pub(super) type Marks = Vec<(ItemSummary, &'static str)>;

/// One side's offer.
pub(super) struct Offer {
    pub whose: String,
    pub accepted: bool,
    pub coin: String,
    pub things: Vec<SlotThing>,
}

pub(super) struct View {
    pub mine: Offer,
    pub theirs: Offer,
    pub carried: Vec<SlotThing>,
    pub marks: Marks,
    pub said: (String, [f32; 4]),
    /// Why Offer, Take back, Set coin and Accept are off.
    pub off: [Option<String>; 4],
    pub over: bool,
}

/// What a person can change on the page.
#[derive(Clone)]
pub(super) struct Picks {
    pub picked: [Option<i64>; 3],
    pub coin: [String; 2],
}

impl View {
    /// A thing's tip, with the word said of it under its name.
    fn tip(&self, id: i64) -> ui::TipLines {
        let Some((item, word)) = self.marks.iter().find(|(i, _)| i.id == id) else {
            return Vec::new();
        };
        let mut lines = goods::tip(item);
        if !word.is_empty() {
            // What was swapped or taken back is a warning; the rest is a word.
            let alarm = [Since::Changed, Since::Taken]
                .iter()
                .any(|s| s.word() == *word);
            let colour = if alarm { ui::WARN } else { ui::GOOD };
            lines.insert(1, (word.to_string(), colour));
        }
        lines
    }
}

/// How wide a row of six slots is.
fn grid_wide<C: Canvas>(ui: &Ui<'_, C>) -> f32 {
    COLS as f32 * ui.slot_side() + (COLS - 1) as f32 * 2.0 * ui.scale
}

/// One offer: whose, whether they accepted, its things, its coin.
fn offer<C: Canvas>(
    ui: &mut Ui<'_, C>,
    col: &mut Column,
    (id, name): (ui::Id, &str),
    o: &Offer,
    picked: &mut Option<i64>,
    tip: &dyn Fn(&SlotThing) -> ui::TipLines,
) {
    let line = ui.line();
    let head = col.take(line);
    let mut room = head.w;
    if o.accepted {
        let word = w(W::UiTradeAccepted);
        let wide = ui.measure(Style::Text, word);
        let x = head.x + head.w - wide;
        ui.text(Style::Text, Ink::Good, x, head.y, word);
        room -= wide + 6.0 * ui.scale;
    }
    ui.label(head.x, head.y, room, ui::FOCUS, &o.whose);
    let place = col.take(ui.slot_side());
    let things = &o.things;
    ui.grid(id, place, name, COLS, COLS, things, picked, 0.0, tip);
    let coin = col.take(line);
    ui.label(coin.x, coin.y, coin.w, ui::TEXT, &o.coin);
}

/// The page into `r`: what was asked of it.
pub(super) fn draw<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, v: &View, p: &mut Picks) -> Option<Do> {
    let s = ui.scale;
    // (A finger's buttons are higher: the rows stand closer, the window as it was.)
    let gap = if ui.touch { 4.0 } else { 5.0 } * s;
    let (line, h) = (ui.line(), ui.button_height());
    let tip = |t: &SlotThing| v.tip(t.id);
    let mut col = Column::new(r, gap);
    let wide = grid_wide(ui);
    let carried_h = CARRIED_ROWS as f32 * (ui.slot_side() + 2.0 * s);
    let mut cols = Row::new(col.take(line + gap + carried_h), 0.0);
    let mut left = Column::new(cols.take(wide), gap);
    let [mine, theirs, carried] = &mut p.picked;
    let yours = (id!("trade.yours"), "yours");
    offer(ui, &mut left, yours, &v.mine, mine, &tip);
    let others = (id!("trade.theirs"), "theirs");
    offer(ui, &mut left, others, &v.theirs, theirs, &tip);
    let mut right = Column::new(cols.take_right(wide), gap);
    heading(ui, right.take(line), w(W::UiTradeYours));
    let place = right.take(carried_h);
    let event = ui.grid(
        id!("trade.carried"),
        place,
        "carried",
        COLS,
        COLS * CARRIED_ROWS,
        &v.carried,
        carried,
        0.0,
        &tip,
    );
    // A drag from the inventory onto the offer offers, one from the offer into the
    // inventory takes back; so does a double press on a thing carried.
    let mut asked = None;
    if event == ListEvent::Activated {
        asked = carried.map(Do::Offer);
    }
    if let Some((from, id)) = ui.dropped("yours")
        && from == "carried"
    {
        asked = Some(Do::Offer(id));
    }
    if let Some((from, id)) = ui.dropped("carried")
        && from == "yours"
    {
        asked = Some(Do::TakeBack(id));
    }
    let (mine, carried) = (*mine, *carried);
    if let Some(what) = foot(ui, &mut col, v, &mut p.coin) {
        asked = Some(what);
    }
    let said = col.take(2.0 * line);
    ui.paragraph(said, v.said.1, &v.said.0);
    let row = col.take(h);
    if v.over {
        let close = Row::new(row, gap).take_right(100.0 * s);
        if ui.button(id!("trade.leave"), close, w(W::UiTradeClose)) {
            asked = Some(Do::Cancel);
        }
        return asked;
    }
    let cells = Row::new(row, gap).split(4);
    let why = |i: usize| v.off[i].as_deref();
    if ui.button_or(id!("trade.offer"), cells[0], w(W::UiTradeOffer), why(0)) {
        asked = carried.map(Do::Offer);
    }
    if ui.button_or(
        id!("trade.take_back"),
        cells[1],
        w(W::UiTradeTakeBack),
        why(1),
    ) {
        asked = mine.map(Do::TakeBack);
    }
    if ui.button_or(id!("trade.accept"), cells[2], w(W::UiTradeAccept), why(3)) {
        asked = Some(Do::Accept);
    }
    if ui.button(id!("trade.cancel"), cells[3], w(W::UiTradeCancel)) {
        asked = Some(Do::Cancel);
    }
    asked
}

/// The coin to give: two fields, and at the end of their row the button that sends them.
fn foot<C: Canvas>(
    ui: &mut Ui<'_, C>,
    col: &mut Column,
    v: &View,
    coin: &mut [String; 2],
) -> Option<Do> {
    let gap = 5.0 * ui.scale;
    // (The window is as high as the frame: under fingers this row keeps the desk's height,
    // and a finger's reach beside a thing makes up for it.)
    let less = if ui.touch { 7.0 * ui.scale } else { 0.0 };
    let h = ui.button_height() - less;
    let words = w(W::UiTradeSetCoin);
    let mut row = Row::new(col.take(ui.field_height() - less), gap);
    let at = row.take_right(ui.measure(Style::Text, words) + 16.0 * ui.scale);
    let at = Rect::new(at.x, at.y + at.h - h, at.w, h);
    coin_fields(ui, &id!("trade.coin"), row.rest(), gap, coin);
    let why = v.off[2].as_deref();
    ui.button_or(id!("trade.set_coin"), at, words, why)
        .then_some(Do::SetCoin)
}
