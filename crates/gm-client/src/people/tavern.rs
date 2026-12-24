//! The tavern (PARTY.md 7 and 8.4): the companions for hire, the ones hired, and the
//! player's own character offered.

use super::*;

/// The page's width inside its window, in dots.
const WIDE: f32 = 510.0;
/// The width of the buttons at the right of what they act on.
const BUTTONS: f32 = 92.0;

/// What was pressed in the tavern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Do {
    Hire,
    Dismiss,
    List,
    Withdraw,
    Back,
}

/// What a person can change on the page.
#[derive(Clone)]
struct Picks {
    row: usize,
    hired: usize,
    price: [String; 2],
}

/// The tavern as it is to be drawn.
struct View {
    /// The rows of who is for hire and of who is hired, and their faces.
    for_hire: Vec<Vec<String>>,
    faces: [Vec<Option<String>>; 2],
    /// The picked companion in full: what they do, and the whole price.
    told: [String; 2],
    hires: Vec<Vec<String>>,
    listed: String,
    said: (String, [f32; 4]),
    /// Why Hire, Send away, Offer and Withdraw are off.
    off: [Option<String>; 4],
}

/// How long until a unix time, in words.
fn until(ends_at: u64, unix: u64) -> String {
    match ends_at.saturating_sub(unix) {
        0 => w(W::UiTavernEnding).to_string(),
        secs => {
            // Whole minutes, one at least.
            let minutes = (secs / 60).clamp(1, 60 * 24 * 7) as u32;
            let time = num::secs(minutes * 60_000);
            say(W::UiTavernEnds, &[("time", (&time).into())])
        }
    }
}

/// The name of a squad role (`Vanguard`) and its line.
fn role(key: &str) -> (&str, &str) {
    match key {
        "tank" => (w(W::RoleTank), w(W::RoleTankLine)),
        "heal" => (w(W::RoleHeal), w(W::RoleHealLine)),
        "dps" => (w(W::RoleDps), w(W::RoleDpsLine)),
        "scout" => (w(W::RoleScout), w(W::RoleScoutLine)),
        other => (other, ""),
    }
}

/// The tavern into `r`: what was pressed.
fn draw<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, v: &View, p: &mut Picks) -> Option<Do> {
    let s = ui.scale;
    // (A finger's buttons are higher: the rows stand closer, and the window as it was.)
    let gap = if ui.touch { 3.0 } else { 5.0 } * s;
    let (line, h) = (ui.line(), ui.button_height());
    let mut pressed = None;
    let mut button = |ui: &mut Ui<'_, C>, id, at, key: W, why: &Option<String>, what| {
        if ui.button_or(id, at, w(key), why.as_deref()) {
            pressed = Some(what);
        }
    };
    let mut col = Column::new(r, gap);
    // What ECONOMY.md 11 rules, said before anybody pays.
    ui.paragraph(col.take(2.0 * line), ui::FAINT, w(W::UiTavernRule));
    heading(ui, col.take(line), w(W::UiTavernForHire));
    let columns = [0.0, 0.38, 0.55, 0.78];
    let place = col.take(ui.face_list_height(4));
    ui.row_keys(v.for_hire.iter().map(|r| r[0].as_str()));
    ui.row_faces(v.faces[0].iter().cloned());
    ui.list(id!("tavern.row"), place, &columns, &v.for_hire, &mut p.row);
    let mut row = Row::new(col.take(2.0 * line), gap);
    let at = row.take_right(BUTTONS * s).centre_in(BUTTONS * s, h);
    button(
        ui,
        id!("tavern.hire"),
        at,
        W::UiTavernHire,
        &v.off[0],
        Do::Hire,
    );
    let text = row.rest();
    ui.label(text.x, text.y, text.w, ui::TEXT, &v.told[0]);
    if !v.told[1].is_empty() {
        ui.label(text.x, text.y + line, text.w, ui::FAINT, &v.told[1]);
    }

    heading(ui, col.take(line), w(W::UiTavernYours));
    let mut row = Row::new(col.take(ui.face_list_height(2)), gap);
    let at = row.take_right(BUTTONS * s).centre_in(BUTTONS * s, h);
    let place = row.rest();
    if v.hires.is_empty() {
        let inner = ui.inset(place);
        ui.paragraph(inner, ui::FAINT, w(W::UiTavernNone));
    } else {
        let columns = [0.0, 0.48, 0.7];
        ui.row_keys(v.hires.iter().map(|r| r[0].as_str()));
        ui.row_faces(v.faces[1].iter().cloned());
        ui.list(id!("tavern.hired"), place, &columns, &v.hires, &mut p.hired);
    }
    let why = &v.off[1];
    button(
        ui,
        id!("tavern.dismiss"),
        at,
        W::UiTavernDismiss,
        why,
        Do::Dismiss,
    );

    let mut at = col.take(line);
    let own = w(W::UiTavernSelf);
    heading(ui, at, own);
    at.cut_left(ui.measure(Style::Text, own) + 10.0 * s);
    ui.label(at.x, at.y, at.w, ui::TEXT, &v.listed);
    let mut row = Row::new(col.take(ui.field_height()), gap);
    let foot = |at: Rect| Rect::new(at.x, at.y + at.h - h, at.w, h);
    let withdraw = foot(row.take_right(BUTTONS * s));
    let list = foot(row.take_right(BUTTONS * s));
    coin_fields(ui, &id!("tavern.price"), row.rest(), gap, &mut p.price);
    button(
        ui,
        id!("tavern.list"),
        list,
        W::UiTavernList,
        &v.off[2],
        Do::List,
    );
    let why = &v.off[3];
    button(
        ui,
        id!("tavern.withdraw"),
        withdraw,
        W::UiTavernWithdraw,
        why,
        Do::Withdraw,
    );

    let mut row = Row::new(col.take(h), gap);
    let back = row.take_right(BUTTONS * s);
    button(
        ui,
        id!("tavern.back"),
        back,
        W::UiTavernBack,
        &None,
        Do::Back,
    );
    let said = row.rest();
    if !v.said.0.is_empty() {
        let y = said.y + ((h - ui.ascent()) * 0.5).round();
        ui.label(said.x, y, said.w, v.said.1, &v.said.0);
    }
    pressed
}

impl People {
    pub(super) fn read_tavern(&mut self, hub: &dyn HubApi) {
        self.ask(hub, What::Tavern, PlayerEcon::Tavern);
        self.ask(hub, What::Hires, PlayerEcon::Hires);
        self.ask(hub, What::Listed, PlayerEcon::HireListed);
    }

    fn tavern_view(
        &self,
        picked: Option<&TavernRow>,
        unix: u64,
        looks: crate::bag::ItemLooks<'_>,
    ) -> View {
        let t = &self.tavern;
        let for_hire = t.list.as_deref().unwrap_or_default();
        let hires = t.hires.as_deref().unwrap_or_default();
        let told = match picked {
            Some(row) => {
                let (name, line) = role(&row.role);
                let coin = num::coin(row.price);
                let price = [("who", (&row.name).into()), ("coin", (&coin).into())];
                [
                    say(
                        W::UiTavernDoes,
                        &[("role", name.into()), ("line", line.into())],
                    ),
                    say(W::UiTavernPrice, &price),
                ]
            }
            None if t.list.is_none() => Default::default(),
            None if for_hire.is_empty() => [w(W::UiTavernNobody).to_string(), String::new()],
            None => [w(W::UiTavernPick).to_string(), String::new()],
        };
        let listed = match t.listed {
            Some(0) => w(W::UiTavernNotListed).to_string(),
            Some(price) => {
                let coin = num::coin(price);
                say(W::UiTavernListed, &[("coin", (&coin).into())])
            }
            None => String::new(),
        };
        // What is not on the screen yet is waited for, as an answer is.
        let wait = (self.busy() || t.list.is_none()).then_some(W::UiTavernWhyWait);
        let hire = match picked {
            None if t.list.is_some() && for_hire.is_empty() => Some(W::UiTavernWhyNone),
            None => Some(W::UiTavernWhyPick),
            Some(_) => None,
        };
        let dismiss = match t.hired {
            None if hires.is_empty() => Some(W::UiTavernWhyNoHire),
            None => Some(W::UiTavernWhyPickHire),
            Some(_) => None,
        };
        let price = silver_of(&t.price).filter(|p| *p > 0);
        let list = price.is_none().then_some(W::UiTavernWhyPrice);
        let withdraw = (!t.listed.is_some_and(|p| p > 0)).then_some(W::UiTavernWhyNotListed);
        View {
            faces: [
                for_hire
                    .iter()
                    .map(|r| looks.face(r.body, r.frame))
                    .collect(),
                hires.iter().map(|r| looks.face(r.body, r.frame)).collect(),
            ],
            for_hire: for_hire
                .iter()
                .map(|r| {
                    let hired = match r.hires {
                        0 => String::new(),
                        n => count(P::UiTavernHiredTimes, n, &[]),
                    };
                    let price = crate::describe::coin_short(r.price);
                    vec![r.name.clone(), role(&r.role).0.to_string(), price, hired]
                })
                .collect(),
            told,
            hires: hires
                .iter()
                .map(|r| {
                    let left = until(r.ends_at, unix);
                    vec![r.name.clone(), role(&r.role).0.to_string(), left]
                })
                .collect(),
            listed,
            said: self.said(),
            off: [hire, dismiss, list, withdraw].map(|why| why.or(wait).map(|k| w(k).to_string())),
        }
    }

    pub(super) fn tavern_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: &dyn HubApi,
        unix: u64,
        looks: crate::bag::ItemLooks<'_>,
    ) -> PeopleAction {
        let t = &self.tavern;
        let row = |list: &Option<Vec<TavernRow>>| {
            let list = list.as_deref().unwrap_or_default();
            list.iter().position(|r| Some(r.character) == t.picked)
        };
        let hired = |list: &Option<Vec<HireRow>>| {
            let list = list.as_deref().unwrap_or_default();
            list.iter().position(|r| Some(r.hire) == t.hired)
        };
        let mut p = Picks {
            row: row(&t.list).unwrap_or(NONE),
            hired: hired(&t.hires).unwrap_or(NONE),
            price: t.price.clone(),
        };
        let picked = t.list.as_ref().and_then(|l| l.get(p.row)).cloned();
        let v = self.tavern_view(picked.as_ref(), unix, looks);
        let wide = endless(WIDE * ui.scale);
        let size = ui.dry_run(|ui| {
            draw(ui, wide, &v, &mut p.clone());
        });
        // Escape goes back to the page of people, as Back does; the window's own × closes.
        let escape = ui.key(Key::Escape);
        let title = (Style::Title, w(W::UiTavernTitle));
        let window = ui.window(&id!("tavern"), around(ui, size), title, &[], &mut 0);
        ui.focus_default(&id!("tavern.row"));
        let pressed = draw(ui, window.inner, &v, &mut p);
        let t = &mut self.tavern;
        let list = t.list.as_deref().unwrap_or_default();
        t.picked = list.get(p.row).map(|r| r.character);
        let hires = t.hires.as_deref().unwrap_or_default();
        t.hired = hires.get(p.hired).map(|r| r.hire);
        t.price = p.price;
        if window.closed {
            return PeopleAction::Close;
        }
        if escape || pressed == Some(Do::Back) {
            self.page = Page::People;
            self.notice.clear();
            return PeopleAction::None;
        }
        let op = match (pressed, picked, t.hired, silver_of(&t.price)) {
            // At the price shown: the hub refuses when it is another now.
            (Some(Do::Hire), Some(row), ..) => {
                let hire = PlayerEcon::Hire {
                    avatar: row.character,
                    price: row.price,
                };
                Some((W::SaidHiredText, hire))
            }
            (Some(Do::Dismiss), _, Some(hire), _) => {
                Some((W::UiTavernSentAway, PlayerEcon::Dismiss { hire }))
            }
            (Some(Do::List), _, _, Some(price)) if price > 0 => {
                Some((W::UiTavernDidList, PlayerEcon::HireList { price }))
            }
            (Some(Do::Withdraw), ..) => Some((W::UiTavernDidWithdraw, PlayerEcon::HireUnlist)),
            _ => None,
        };
        if let Some((done, op)) = op {
            self.notice.clear();
            self.ask(hub, What::Tavernly(done), op);
        }
        PeopleAction::None
    }
}
