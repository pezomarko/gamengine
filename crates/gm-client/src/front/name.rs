//! Creation, step 3 (CLIENT.md 4.3, mockup 04): the name. The field has the keyboard; the
//! name is held to the hub's own rule as it is typed and, a moment after the last letter,
//! asked about at the hub; the line under the field says that it is free, or why not.
//! Under it what one begins as and what one arrives with, read from the content as the
//! hub's grant reads it. Begin makes the character and asks to enter at once.

use gm_core::build::BodyDef;
use gm_hub_proto::names::check_name;

use super::stage::{self, Arrival};
use super::*;

/// The window's width, in dots.
const WINDOW: f32 = 330.0;

/// What the line under the field says of the name as it stands.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Verdict {
    /// Nothing typed yet.
    Empty,
    /// It is no name, and why (the sentence).
    Fault(&'static str),
    /// The hub is being asked, or will be in a moment.
    Checking,
    Free,
    Taken,
    /// Sound by the rule; the hub did not say (it was busy): Begin asks it.
    Unknown,
}

impl Front {
    /// What is known of the name as it stands this frame.
    pub(super) fn verdict(&self) -> Verdict {
        let typed = self.name.trim();
        if typed.is_empty() {
            return Verdict::Empty;
        }
        let name = match check_name(typed) {
            Ok(name) => name,
            Err(fault) => return Verdict::Fault(name_fault(fault)),
        };
        match &self.check.answered {
            Some((of, NameAnswer::Free)) if *of == name => Verdict::Free,
            Some((of, NameAnswer::Taken)) if *of == name => Verdict::Taken,
            Some((of, NameAnswer::Invalid(fault))) if *of == name => {
                Verdict::Fault(name_fault(*fault))
            }
            _ if self.check.unasked == name => Verdict::Unknown,
            _ => Verdict::Checking,
        }
    }

    pub(super) fn create_name<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        looks: Looks<'_>,
    ) -> Action {
        self.ask_content();
        self.dress(looks);
        self.check_name();
        let s = ui.scale;
        let (m, gap) = (stage::MARGIN * s, stage::GAP * s);
        let (fw, fh) = ui.size();
        let top = Rect::new(m, 6.0 * s, fw - 2.0 * m, 24.0 * s);
        let step = stage::steps(ui, top, 2);
        let wide = (WINDOW * s).min(fw - 2.0 * m);
        let pad = 12.0 * s;
        let room = Rect::new(0.0, 0.0, wide - 2.0 * pad, 0.0);
        let y = top.y + top.h + gap;
        let most = fh - m - y;
        let (detail, need) = stage::most_that_fits(1, most - 2.0 * pad, |d| {
            ui.dry_run(|dry| {
                self.name_form(dry, room, looks, d);
            })
            .1
        });
        let high = (need + 2.0 * pad).min(most);
        let window = Rect::new(
            (fw - m - wide - (fw * 0.06).min(60.0 * s)).max(m).round(),
            (y + (most - high) * 0.4).round(),
            wide,
            high,
        );
        // The body, left of the window, as it will arrive.
        let body = Rect::new(m, y, (window.x - gap - m).max(0.0), most);
        if self.draft.is_some() && body.w >= 80.0 * s {
            stage::body(ui, body);
            name_over(ui, body, self.name.trim());
        }
        ui.panel(window, "");
        let inner = Rect::new(window.x + pad, window.y + pad, room.w, need);
        let (begin, back) = self.name_form(ui, inner, looks, detail);
        let entered = self.entered(ui);
        if back || ui.key(Key::Escape) {
            self.screen = Screen::Create(CreateStep::Style);
            self.notice.clear();
            self.check.entered = None;
            self.check.full = false;
        } else if let Some(step) = step {
            // (The name typed stays, as it does on the way through Back.)
            self.screen = Screen::Create(step);
            self.notice.clear();
            self.check.entered = None;
            self.check.full = false;
        } else if begin || entered {
            self.begin();
        }
        Action::None
    }

    /// Enter on a name the hub is still asked about is kept until it has answered: free, and
    /// the character is made; not free, and the line under the field has said why. A letter
    /// more, and it is forgotten: it was for the name as it stood. Whether to begin now.
    fn entered<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> bool {
        let verdict = self.verdict();
        if verdict == Verdict::Checking {
            if ui.key(Key::Enter) {
                self.check.entered = Some(self.name.clone());
            }
            return false;
        }
        if self.check.entered.as_ref() != Some(&self.name) {
            self.check.entered = None;
            return false;
        }
        let sound = matches!(verdict, Verdict::Free | Verdict::Unknown);
        if sound && (self.draft.is_none() || self.busy_reason().is_some()) {
            // (Something else is under way: it waits for that as well.)
            return false;
        }
        self.check.entered = None;
        sound
    }

    /// The window's form, from the top of `r` down: the field and what is known of the
    /// name, what one begins as and arrives with (`detail` 0 leaves the line of what a
    /// name may be out), Back and Begin. Returns whether each was pressed.
    fn name_form<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        r: Rect,
        looks: Looks<'_>,
        detail: u8,
    ) -> (bool, bool) {
        let s = ui.scale;
        let mut y = r.y;
        ui.text(Style::Title, Ink::Gold, r.x, y, w(W::UiCreateNameTitle));
        y += ui.line_of(Style::Title) + 2.0 * s;
        ui.focus_default(&id!("create.name"));
        // The hub counts a name in bytes (24 of them).
        let field = Field {
            max_bytes: 24,
            ..Field::text(24)
        };
        let fh = ui.field_height();
        let typed = ui.text_field(
            id!("create.name"),
            Rect::new(r.x, y, r.w, fh),
            w(W::UiCreateNameName),
            &mut self.name,
            field,
        );
        // What the hub said of the name that was sent is not said of another.
        let dropped = ui.text_dropped();
        if typed || dropped {
            self.notice.clear();
            self.check.full = dropped;
        }
        y += fh + 3.0 * s;
        let verdict = self.verdict();
        y += self.verdict_line(ui, Rect { y, ..r }, &verdict) + 1.0 * s;
        if detail >= 1 {
            let hint = w(W::UiCreateNameHint);
            y += stage::para(ui, Style::Small, Ink::Dim, Rect { y, ..r }, hint);
        }
        y += 3.0 * s;
        if let Some(pack) = self.content.as_ref()
            && let Some(body) = pack.bodies.get(self.body)
        {
            let mode = self.style_now();
            stage::rule(ui, r, y);
            y += 5.0 * s;
            y += begins_as(ui, Rect { y, ..r }, self.name.trim(), body, mode, looks) + 3.0 * s;
            stage::rule(ui, r, y);
            y += 5.0 * s;
            let arrival = Arrival::of(pack, body, mode, looks);
            y += arrives_with(ui, Rect { y, ..r }, &arrival, looks) + 2.0 * s;
            stage::rule(ui, r, y);
            y += 6.0 * s;
        }
        let back = w(W::UiCreateNameBack);
        let bh = ui.button_height();
        let lh = stage::LEAD_H * s;
        let bw = ui.measure(Style::Text, back) + 20.0 * s;
        let back_at = Rect::new(r.x, y + (lh - bh) * 0.5, bw, bh);
        let leave = ui.button(id!("create.back"), back_at, back);
        let begin = w(W::UiCreateNameBegin);
        let lw = (r.w * 0.45).max(stage::lead_width(ui, begin));
        // Gold says "go": Begin is off, with why beside it, until the name can be sent
        // (no name, no name by the rule, the hub still asked, the name taken).
        let off = match &verdict {
            _ if self.draft.is_none() => Some(w(W::UiCreateBodyWaiting)),
            Verdict::Empty => Some(w(W::UiCreateNameTypeFirst)),
            Verdict::Fault(why) => Some(*why),
            Verdict::Checking => Some(w(W::UiCreateNameChecking)),
            Verdict::Taken => Some(w(W::UiNameErrorTaken)),
            Verdict::Free | Verdict::Unknown => self.busy_reason(),
        };
        let lead_at = Rect::new(r.x + r.w - lw, y, lw, lh);
        let mut go = ui.button_lead(&id!("create.begin"), lead_at, begin, off);
        go |= off.is_none() && ui.key(Key::Enter);
        y += lh + 5.0 * s;
        // What "Unbound" will be, before it first stands beside this name.
        let unbound = w(W::UiCreateNameUnbound);
        stage::para(ui, Style::Small, Ink::Dim, Rect { y, ..r }, unbound);
        (go, leave)
    }

    /// The line under the field: the last refusal of the hub, else what is known of the
    /// name. Returns its height (a line is kept for it, so the window does not jump).
    fn verdict_line<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect, verdict: &Verdict) -> f32 {
        let line = ui.line_of(Style::Text);
        if !self.notice.is_empty() || (self.waiting() && !self.busy.is_empty()) {
            return self.notice_line(ui, r).max(line);
        }
        if self.check.full {
            return stage::para(ui, Style::Text, Ink::Bad, r, w(W::UiCreateNameFull)).max(line);
        }
        let free;
        let (ink, words) = match verdict {
            Verdict::Empty | Verdict::Unknown => return line,
            Verdict::Fault(why) => (Ink::Bad, *why),
            Verdict::Checking => (Ink::Dim, w(W::UiCreateNameChecking)),
            Verdict::Taken => (Ink::Bad, w(W::UiNameErrorTaken)),
            Verdict::Free => {
                free = say(W::UiCreateNameFree, &[("name", self.name.trim().into())]);
                (Ink::Good, free.as_str())
            }
        };
        stage::para(ui, Style::Text, ink, r, words).max(line)
    }

    /// Begin: the character is made with the picked body's suggested build in the
    /// picked style and nothing else (START.md 3: the build is not chosen here; the hub
    /// refuses a custom one). Its answer is taken in `poll`, which asks to enter.
    fn begin(&mut self) {
        let Some(pack) = self.content.as_ref() else {
            return;
        };
        let Some(body) = pack.bodies.get(self.body) else {
            return;
        };
        let Ok(name) = check_name(&self.name) else {
            return;
        };
        let choice = BodyChoice {
            body: body.key.clone(),
            mode: self.style_now(),
            attributes: body.suggested,
            aspects: body.element.map_or(
                gm_core::matrix::Aspects::NONE,
                gm_core::matrix::Aspects::one,
            ),
            actives: Vec::new(),
        };
        self.create(name, BuildChoice::Body(choice));
    }
}

/// "You begin as": the body's face, the name as typed, and the body and style in a line.
fn begins_as<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    name: &str,
    body: &BodyDef,
    mode: Mode,
    looks: Looks<'_>,
) -> f32 {
    let s = ui.scale;
    ui.text(Style::Head, Ink::Gold, r.x, r.y, w(W::UiCreateNameBeginAs));
    let y = r.y + ui.line_of(Style::Head) + 2.0 * s;
    let side = 28.0 * s;
    let face = looks.portrait(Some(&body.key), body.frame);
    ui.portrait(Rect::new(r.x, y, side, side), face.as_deref(), &body.name);
    let x = r.x + side + 8.0 * s;
    let what = say(
        W::UiCreateNameSummary,
        &[
            ("body", body.name.as_str().into()),
            ("style", stage::style_name(mode).into()),
        ],
    );
    // A name from a person is in the head face (the title faces lack letters), or in
    // the text face where it is too long for that.
    let room = r.x + r.w - x;
    if name.is_empty() {
        ui.text(Style::Text, Ink::Bone, x, y + 7.0 * s, &what);
    } else if ui.measure(Style::Head, name) <= room {
        ui.text(Style::Head, Ink::Bone, x, y, name);
        ui.text(Style::Text, Ink::Dim, x, y + ui.line_of(Style::Head), &what);
    } else {
        let shown = ui.fit_text(room, name);
        ui.text(Style::Text, Ink::Bone, x, y, &shown);
        ui.text(Style::Text, Ink::Dim, x, y + ui.line_of(Style::Head), &what);
    }
    ui.line_of(Style::Head) + 2.0 * s + side
}

/// "You arrive at the Yard with": what is held, what is carried, the bandages, the shot
/// and the purse, two to a row.
fn arrives_with<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    arrival: &Arrival,
    looks: Looks<'_>,
) -> f32 {
    let s = ui.scale;
    ui.text(Style::Head, Ink::Gold, r.x, r.y, w(W::UiCreateNameArrive));
    let top = r.y + ui.line_of(Style::Head) + 2.0 * s;
    let mut things: Vec<(Option<String>, String)> = Vec::new();
    for template in [&arrival.hand, &arrival.off]
        .into_iter()
        .chain(&arrival.carried)
    {
        if !template.is_empty() {
            things.push((looks.item(template), crate::words::item_name(template)));
        }
    }
    for stack in [&arrival.kits, &arrival.shot].into_iter().flatten() {
        things.push((looks.item(&stack.0), Arrival::stack(stack)));
    }
    // The purse last, under the skin's coin and not an item's picture.
    let purse = (arrival.purse > 0).then(|| crate::describe::coin(arrival.purse as i64));
    let half = ((r.w - 8.0 * s) * 0.5).floor();
    let cell = |n: usize, y: f32| Rect::new(r.x + (n % 2) as f32 * (half + 8.0 * s), y, half, 0.0);
    let mut y = top;
    let mut high: f32 = 0.0;
    for (n, (icon, name)) in things.iter().enumerate() {
        let used = stage::thing(ui, cell(n, y), (icon.as_deref(), "item"), name, None);
        high = high.max(used);
        if n % 2 == 1 {
            y += std::mem::take(&mut high);
        }
    }
    if let Some(words) = purse {
        let piece = if arrival.purse >= 100 {
            "coin_gold"
        } else {
            "coin_silver"
        };
        high = high.max(stage::coin(ui, cell(things.len(), y), piece, &words));
    }
    y + high - r.y
}

/// The name as it is typed, over the body it will be called by: a nametag, as the world
/// shows one. Left out where it would not fit whole.
fn name_over<C: Canvas>(ui: &mut Ui<'_, C>, body: Rect, name: &str) {
    let s = ui.scale;
    let wide = ui.measure(Style::Head, name);
    if name.is_empty() || wide + 20.0 * s > body.w {
        return;
    }
    let plate = Rect::new(
        (body.x + (body.w - wide) * 0.5 - 10.0 * s).round(),
        body.y,
        wide + 20.0 * s,
        ui.title_line() + 4.0 * s,
    );
    ui.plate(plate);
    let at = Rect::new(
        plate.x + 9.0 * s,
        plate.y + 2.0 * s,
        wide + 2.0 * s,
        plate.h,
    );
    ui.heading(at, ui::FOCUS, name);
}
