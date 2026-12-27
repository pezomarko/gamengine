//! The smith's shop (ITEMS.md 6.6): the shelves on the left, the picked part on the right.

use super::*;

/// The shop's layers, in the order of the shelves.
const SHELVES: [&str; 4] = ["core", "frame", "catalyst", "gem"];
/// The width of what is said of the picked part, in dots.
const TOLD: f32 = 206.0;

/// The smith's shop.
pub struct Smithy {
    hub: Asks,
    /// The smith's face (`app::faces`), for the window's bar, when the bundle has it.
    pub face: Option<String>,
    /// `None` until the hub has said.
    pub(super) wares: Option<Vec<Ware>>,
    /// The picked ware, by its place in the list.
    picked: Option<usize>,
    coin: Option<i64>,
    notice: Notice,
    buying: Asked,
}

/// What was pressed in the shop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Do {
    Buy,
    Essence,
}

/// The shop as it is to be drawn.
struct View {
    /// Each shelf: its layer, its parts, how many slots it has.
    shelves: Vec<(&'static str, Vec<SlotThing>, usize)>,
    have: String,
    /// The picked part: its name, its lines, its price; else one line of what to do.
    told: Result<(String, ui::TipLines), &'static str>,
    essence: String,
    said: (String, [f32; 4]),
    buy_off: Option<String>,
    essence_off: Option<String>,
}

/// The picked part in words.
fn told<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, v: &View) {
    let inner = ui.inset(r);
    let (name, lines) = match &v.told {
        Ok(told) => told,
        Err(nothing) => {
            ui.paragraph(inner, ui::FAINT, nothing);
            return;
        }
    };
    ui.text(Style::Head, Ink::Bone, inner.x, inner.y, name);
    let mut y = inner.y + ui.line_of(Style::Head) + 2.0 * ui.scale;
    for (text, colour) in lines {
        let room = Rect::new(inner.x, y, inner.w, inner.y + inner.h - y);
        y += ui.paragraph(room, *colour, text) + 2.0 * ui.scale;
    }
}

/// The shop into `r`: what was pressed.
fn draw<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    v: &View,
    picked: &mut Option<i64>,
    tip: &dyn Fn(&SlotThing) -> ui::TipLines,
) -> Option<Do> {
    let s = ui.scale;
    let gap = 5.0 * s;
    let (line, h, side) = (ui.line(), ui.button_height(), ui.slot_side());
    let mut col = Column::new(r, gap);
    let top = col.take(line);
    heading(ui, top, w(W::UiSmithWares));
    let wide = ui.text_width(&v.have);
    ui.label(top.x + top.w - wide, top.y, 0.0, ui::TEXT, &v.have);
    // A shelf a layer: its name down the left, its parts as cells with the price under
    // each. Picked by the ware's place in the list, across the shelves.
    let shelf_h = side + line;
    let n = v.shelves.len() as f32;
    let mut cols = Row::new(col.take(n * shelf_h + (n - 1.0) * gap), 12.0 * s);
    told(ui, cols.take_right(TOLD * s), v);
    let mut shelves = Column::new(cols.rest(), gap);
    let before = *picked;
    for (layer, things, slots) in &v.shelves {
        let mut row = Row::new(shelves.take(shelf_h), 0.0);
        let place = row.take_right(grid_wide(ui));
        let name = row.rest();
        let y = name.y + ((side - ui.ascent()) * 0.5).round();
        ui.label(name.x, y, name.w, ui::FAINT, goods::layer_plural(layer));
        let mut at = before.filter(|p| things.iter().any(|t| t.id == *p));
        let was = at;
        let id = Id::of("smithy.shelf", layer);
        ui.grid(id, place, layer, COLS, *slots, things, &mut at, line, tip);
        if at != was {
            *picked = at;
        }
    }
    let said = col.take(line);
    if !v.said.0.is_empty() {
        ui.label(said.x, said.y, said.w, v.said.1, &v.said.0);
    }
    let cells = Row::new(col.take(h), gap).split(2);
    let mut pressed = None;
    let essence = id!("smithy.essence");
    if v.essence_off.is_none() {
        // What it does and what it costs, before it is pressed.
        let line = || ui::wrap(&v.essence, 40).into_iter().map(|l| (l, ui::TEXT));
        ui.tip_on(&essence, cells[0], ui::Side::Above, || line().collect());
    }
    let words = w(W::UiSmithEssence);
    if ui.button_or(essence, cells[0], words, v.essence_off.as_deref()) {
        pressed = Some(Do::Essence);
    }
    let words = w(W::UiSmithBuy);
    if ui.button_or(id!("smithy.buy"), cells[1], words, v.buy_off.as_deref()) {
        pressed = Some(Do::Buy);
    }
    pressed
}

impl Smithy {
    pub fn open(
        hub: &dyn HubApi,
        session: SessionId,
        character: CharacterId,
        _now: Instant,
    ) -> Smithy {
        let mut s = Smithy {
            hub: Asks::new(session, character),
            face: None,
            wares: None,
            picked: None,
            coin: None,
            notice: Notice::default(),
            buying: Asked::default(),
        };
        s.hub.ask(hub, Ask::Wares, PlayerEcon::Smithy);
        s.hub.ask(hub, Ask::Inventory, PlayerEcon::Inventory);
        s
    }

    pub fn name(&self) -> &'static str {
        "smithy"
    }

    /// The zone answered a buy of `material`. `Some`: this screen was not waiting for
    /// it; here is what to say of it where the game says such things.
    pub fn bought(
        &mut self,
        hub: &dyn HubApi,
        material: &str,
        result: Result<(), String>,
    ) -> Option<String> {
        let about = self
            .wares
            .as_ref()
            .and_then(|w| w.iter().position(|w| w.material == material))
            .map_or(-1, |i| i as i64);
        let item = goods::material_name(material);
        if !self.buying.answered(about) {
            return Some(match result {
                Ok(()) => with_item(W::UiSmithLateOk, &item),
                Err(why) => not_done(W::UiSmithLateNo, &why),
            });
        }
        match result {
            Ok(()) => self.notice.say(with_item(W::UiSmithBought, &item), false),
            Err(why) => self.notice.say(why, true),
        }
        self.hub.ask(hub, Ask::Inventory, PlayerEcon::Inventory);
        None
    }

    fn answers(&mut self) {
        for (what, answer) in self.hub.take() {
            match (what, answer) {
                (Ask::Wares, Ok(PlayerResponse::Econ(PlayerEconReply::Smithy { wares, .. }))) => {
                    self.picked = self.picked.filter(|i| *i < wares.len());
                    self.wares = Some(wares);
                }
                (
                    Ask::Inventory,
                    Ok(PlayerResponse::Econ(PlayerEconReply::Holder { coin, .. })),
                ) => {
                    self.coin = Some(coin);
                }
                (_, Err(e)) => self.notice.say(goods::refusal(&e), true),
                (_, Ok(_)) => {}
            }
        }
    }

    fn view(
        &self,
        looks: &ItemLooks<'_>,
        essence: Option<&(String, bool)>,
        fee: i64,
        now: Instant,
    ) -> View {
        let wares = self.wares.as_deref().unwrap_or_default();
        let picked = self.picked.and_then(|i| wares.get(i));
        let shelves = SHELVES.map(|layer| {
            let of = |w: &Ware| w.material.split('/').next() == Some(layer);
            let things: Vec<SlotThing> = wares
                .iter()
                .enumerate()
                .filter(|(_, w)| of(w))
                .map(|(i, w)| {
                    let price = crate::describe::coin_short(w.price);
                    SlotThing {
                        id: i as i64,
                        under: price.clone(),
                        under_colour: ui::FOCUS,
                        fixed: true,
                        ..goods::thing(looks, &w.item, &price)
                    }
                })
                .collect();
            // A shelf with no parts yet (the hub has not said) draws its wells.
            let slots = match self.wares {
                Some(_) => things.len().max(1),
                None => COLS,
            };
            (layer, things, slots)
        });
        let told = match picked {
            Some(ware) => {
                let item = &ware.item;
                let mut lines = vec![(goods::kind(item).to_string(), ui::FAINT)];
                lines.extend(goods::line(item).map(|l| (l.to_string(), ui::TEXT)));
                lines.extend(goods::facts(item).iter().map(|f| (f.clone(), ui::TEXT)));
                let price = num::coin(ware.price);
                lines.push((
                    say(W::ItemfactPrice, &[("coin", (&price).into())]),
                    ui::FOCUS,
                ));
                Ok((goods::item_name(item), lines))
            }
            None => Err(match (&self.wares, wares.is_empty()) {
                (None, _) => "",
                (Some(_), true) => w(W::UiSmithNothing),
                (Some(_), false) => w(W::UiSmithPick),
            }),
        };
        let said = if self.buying.waiting() {
            (w(W::UiSmithAsking).to_string(), ui::FAINT)
        } else {
            self.notice.drawn()
        };
        let wait = (!self.buying.free(now) || self.hub.waiting())
            .then(|| w(W::UiSmithWhyWait).to_string());
        let buy_off = match picked {
            None => Some(w(W::UiSmithWhyPick).to_string()),
            Some(ware) => too_dear(W::UiSmithWhyCoin, ware.price, self.coin).or(wait.clone()),
        };
        // The Essence (SKILLS.md 4): into the weapon in hand, for the content's fee.
        let essence_off = match essence {
            None => Some(w(W::UiSmithEssenceNone).to_string()),
            Some((_, true)) => Some(w(W::UiSmithEssenceHere).to_string()),
            Some(_) => too_dear(W::UiSmithWhyCoin, fee, self.coin).or(wait),
        };
        View {
            shelves: shelves.into(),
            have: self.coin.map_or(String::new(), |coin| {
                say(W::UiSmithYouHave, &[("coin", (&num::coin_in(coin)).into())])
            }),
            told,
            essence: say(W::UiSmithEssenceLine, &[("coin", (&num::coin(fee)).into())]),
            said,
            buy_off,
            essence_off,
        }
    }

    /// One frame. `ui` was begun for `self.name()`. `fee` is what the smith takes to move
    /// an Essence (the pack's `essence_fee`, a row of journey.toml): shown, and asked.
    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        _hub: &dyn HubApi,
        looks: ItemLooks<'_>,
        (essence, fee): (Option<(String, bool)>, i64),
        now: Instant,
    ) -> SmithyAction {
        if self.buying.gave_up(now) {
            self.notice.say(w(W::SaidNoAnswerText), true);
        }
        let v = self.view(&looks, essence.as_ref(), fee, now);
        let wares = self.wares.as_deref().unwrap_or_default();
        // (The picked one is told beside the shelves: a tip would say it twice.)
        let tip = |t: &SlotThing| {
            let at = Some(t.id as usize).filter(|i| self.picked != Some(*i));
            let ware = at.and_then(|i| wares.get(i));
            ware.map(|w| goods::tip(&w.item)).unwrap_or_default()
        };
        let mut picked = self.picked.map(|i| i as i64);
        let names = SHELVES.map(|layer| ui.text_width(goods::layer_plural(layer)));
        let names = names.into_iter().fold(0.0, f32::max) + 10.0 * ui.scale;
        let wide = names + grid_wide(ui) + (12.0 + TOLD) * ui.scale;
        let size = ui.dry_run(|ui| {
            draw(ui, endless(wide), &v, &mut picked.clone(), &tip);
        });
        let title = (Style::Title, w(W::UiSmithTitle));
        let (at, face) = (around(ui, size), self.face.as_deref());
        let window = ui.window_of(&id!("smithy"), at, face, title, &[], &mut 0);
        let pressed = draw(ui, window.inner, &v, &mut picked, &tip);
        let chosen = self.picked.and_then(|i| wares.get(i));
        let chosen = chosen.map(|w| (w.material.clone(), w.price));
        let about = self.picked;
        self.picked = picked.map(|i| i as usize);
        if window.closed {
            return SmithyAction::Close;
        }
        self.answers();
        match (pressed, chosen, about) {
            (Some(Do::Buy), Some((material, price)), Some(i)) => {
                self.buying.begin(i as i64, now);
                self.notice.clear();
                SmithyAction::Buy { material, price }
            }
            (Some(Do::Essence), ..) => {
                self.notice.say(w(W::UiSmithEssenceAsked), false);
                SmithyAction::Infuse { fee }
            }
            _ => SmithyAction::None,
        }
    }
}
