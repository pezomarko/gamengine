//! The rite's card (mockup 18, START.md 3.2): the build as the hub holds it, in plain
//! words; the form the Essence takes in which weapon; what cannot be undone; a box to tick.
//! The keyboard starts on "Not yet", which leaves everything as it is; "Bind this build" is
//! off until the box is ticked. The same card, with less to say, wakes the Essence of one
//! who bound without. What the Essence would become in the weapons that are not carried is
//! one press away, in the build's place: it wakes in what one brought, and one may go and
//! bring another first (PLAY-B, B-33).

use gm_core::build::{Build, ContentPack};
use gm_net::control::RiteCard;
use gm_words::{W, find, say, w};

use super::{CardAction, height, plain, rule, unarmed};
use crate::id;
use crate::keys::{self, Action};
use crate::notice::{self, Frame};
use crate::ui::{self, Canvas, IconState, Ink, Key, Rect, Style, Ui};

/// The card's breadth in dots; it is the largest there is and fills a 720p frame.
const WIDE: f32 = 600.0;
/// The weapons one may choose from at once: one of a kind, the one in hand first.
const MOST: usize = 4;
/// The portrait and the form's picture, in dots.
const FACE: f32 = 64.0;
const ICON: f32 = 44.0;

/// A weapon the Essence may wake in, and what it becomes there.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Form {
    /// What a `Bind` names.
    pub item: i64,
    /// The weapon's key (its button's id) and name.
    pub template: String,
    pub weapon: String,
    pub name: String,
    pub line: String,
    pub icon: Option<String>,
    /// How long until it is ready again.
    pub again: String,
}

/// A row of the build: what it is, what it is set to, and small print under it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Row {
    pub label: &'static str,
    pub value: String,
    pub under: Vec<String>,
    /// Pictures before the value (the elements').
    pub icons: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    pub over: String,
    /// The character: its name, its body's, its face.
    pub name: String,
    pub body: String,
    pub portrait: Option<String>,
    pub rows: Vec<Row>,
    pub forms: Vec<Form>,
    /// What it would become in the kinds of weapon that are not carried: the weapon's name
    /// and the form's.
    pub others: Vec<(String, String)>,
    /// They stand in the build's place.
    pub others_up: bool,
    pub picked: usize,
    /// The Essence that is awake already, which the rite keeps.
    pub kept: Option<Form>,
    /// The key the signature will have.
    pub key: Option<Action>,
    /// Bound already: only the Essence is still to wake.
    pub late: bool,
    pub ticked: bool,
    /// Asked, and not answered yet.
    pub asking: bool,
    /// Why the last asking was refused.
    pub refused: String,
}

/// What the client knows beside the hub's card.
pub(crate) struct Around<'a> {
    pub pack: &'a ContentPack,
    /// The rate `pack` was compiled at.
    pub rate: gm_core::tick::TickRate,
    pub name: &'a str,
    pub portrait: Option<String>,
    /// What is in the right hand, in words.
    pub in_hand: String,
    pub key: Option<Action>,
}

impl Facts {
    pub(crate) fn of(
        card: &RiteCard,
        around: &Around<'_>,
        icon: impl Fn(&str) -> Option<String>,
    ) -> Facts {
        let pack = around.pack;
        let name = |key: &str| {
            let def = pack.abilities.iter().find(|a| a.key == key);
            crate::words::ability_name(key, def.map_or("", |a| a.ability.name.as_str()))
        };
        let form = |key: &str| {
            let def = pack.abilities.iter().find(|a| a.key == key);
            // What it is and does; and what it costs, the wait, which a miss pays as well.
            let line = find("ability", key, "line").unwrap_or_default();
            let again = def.and_then(|a| crate::describe::cooldown(a, around.rate));
            let again = again.map(|secs| say(W::RiteAgain, &[("secs", secs.as_str().into())]));
            Form {
                name: name(key),
                again: again.unwrap_or_default(),
                line: say(W::RiteForm, &[("line", line.into())]),
                icon: icon(key),
                ..Form::default()
            }
        };
        // One of a kind: two swords wake the same form, and the first is the one in hand.
        let mut forms: Vec<Form> = Vec::new();
        for f in &card.forms {
            if forms.len() < MOST && !forms.iter().any(|known| known.template == f.template) {
                forms.push(Form {
                    item: f.item,
                    template: f.template.clone(),
                    weapon: crate::words::item_name(&f.template),
                    ..form(&f.form)
                });
            }
        }
        // (Counted within its part: START.md 5, "Stages in parts".)
        let rite = pack.stage_of(gm_net::control::RITE);
        let all = pack.stages.len();
        let (at, n) = rite.map_or((all, all), |(i, _)| pack.in_part(i));
        Facts {
            over: say(W::RiteOver, &[("n", at.into()), ("max", n.into())]),
            name: around.name.to_string(),
            body: card.build.body_def(pack).map_or_else(String::new, |b| {
                find("body", &b.key, "name").unwrap_or(&b.name).to_string()
            }),
            portrait: around.portrait.clone(),
            rows: rows(&card.build, pack, &around.in_hand),
            forms,
            others: card
                .others
                .iter()
                .map(|o| (crate::words::item_name(&o.template), name(&o.form)))
                .collect(),
            kept: card.essence.as_deref().map(form),
            key: around.key,
            late: card.bound,
            ..Facts::default()
        }
    }

    /// The hub said no: said on the card, and the box is to be ticked again.
    pub(crate) fn refuse(&mut self, why: String) {
        self.asking = false;
        self.ticked = false;
        self.refused = why;
    }

    /// What the button asks for: the weapon picked, or none (an Essence awake already is kept).
    fn choice(&self) -> Option<i64> {
        let picked = self.forms.get(self.picked).filter(|_| self.kept.is_none());
        picked.map(|f| f.item)
    }
}

/// The build in plain words: the control style, the elements, the points and what they
/// come to, what is in the hand.
fn rows(build: &Build, pack: &ContentPack, in_hand: &str) -> Vec<Row> {
    let join = w(W::RulesJoin);
    let style = find("style", build.mode.name(), "name").unwrap_or_default();
    let elements: Vec<_> = build.aspects.iter().collect();
    let named: Vec<&str> = elements
        .iter()
        .filter_map(|e| find("element", e.name(), "name"))
        .collect();
    let points: Vec<String> = crate::describe::attribute_rows(build.attributes)
        .iter()
        .map(|row| format!("{} {}", row.name, row.value))
        .collect();
    // What tells two builds apart, on two lines: the pools and the two damages, then the two
    // defences and how it moves.
    let comes_to: Vec<String> = crate::describe::build_rows(&build.derived_in(pack))
        .iter()
        .filter(|row| row.name != w(W::StatStaminaName))
        .take(8)
        .map(|row| format!("{} {}", row.name, row.value))
        .collect();
    let comes_to: Vec<String> = comes_to.chunks(4).map(|four| four.join(join)).collect();
    vec![
        Row {
            label: w(W::RiteRowStyle),
            value: style.to_string(),
            ..Row::default()
        },
        Row {
            label: w(W::RiteRowElement),
            value: if named.is_empty() {
                w(W::ElementscreenNone).to_string()
            } else {
                named.join(join)
            },
            icons: elements
                .iter()
                .map(|e| format!("elem_{}", e.name()))
                .collect(),
            ..Row::default()
        },
        Row {
            label: w(W::RiteRowPoints),
            value: points.join(join),
            under: comes_to,
            ..Row::default()
        },
        Row {
            label: w(W::RiteRowHand),
            value: in_hand.to_string(),
            ..Row::default()
        },
    ]
}

pub(super) fn draw<C: Canvas>(
    facts: &mut Facts,
    ui: &mut Ui<'_, C>,
    slot: Rect,
    f: &Frame<'_>,
    armed: bool,
) -> CardAction {
    let s = ui.scale;
    let mut dry = facts.clone();
    let high = height(ui, slot, WIDE, |ui, r| top(&mut dry, ui, r, f, armed));
    let foot_h = foot_height(ui);
    let r = super::paper(ui, slot, WIDE, high + foot_h);
    top(facts, ui, r, f, armed);
    let mut foot = r;
    let foot = foot.cut_bottom(foot_h);
    ui.rule(Rect::new(r.x, (foot.y + 2.0 * s).round(), r.w, s));
    let row = Rect::new(foot.x, foot.y + 7.0 * s, foot.w, super::LEAD_H * s);
    let action = buttons(facts, ui, row, f, armed);
    // Under the buttons: what "Not yet" leaves, or why the altar said no.
    let y = row.y + row.h + 3.0 * s;
    let (ink, words) = if facts.refused.is_empty() {
        let left = match facts.late {
            true => W::RiteLateNotYetLine,
            false => W::RiteNotYetLine,
        };
        (Ink::Dim, w(left))
    } else {
        (Ink::Bad, facts.refused.as_str())
    };
    ui.words(Style::Small, ink, Rect::new(foot.x, y, foot.w, 0.0), words);
    action
}

fn foot_height<C: Canvas>(ui: &Ui<'_, C>) -> f32 {
    (7.0 + super::LEAD_H + 3.0) * ui.scale + ui.line_of(Style::Small)
}

/// The box to tick at the left, "Not yet" and the gold button at the right.
fn buttons<C: Canvas>(
    facts: &mut Facts,
    ui: &mut Ui<'_, C>,
    mut row: Rect,
    _f: &Frame<'_>,
    armed: bool,
) -> CardAction {
    let s = ui.scale;
    let not_yet = id!("rite.not_yet");
    let asking = facts.asking.then(|| w(W::RiteAsking));
    let off = asking
        .or(unarmed(armed))
        .or((!facts.ticked).then(|| w(W::RiteTickFirst)));
    let words = w(if facts.late { W::RiteWake } else { W::RiteBind });
    let mut action = CardAction::None;
    // (No key's cap on it: Enter is not the way to a thing that cannot be undone.)
    let wide = (ui.measure(Style::Head, words) + 28.0 * s).round();
    let at = row.cut_right(wide);
    row.cut_right(6.0 * s);
    if ui.button_lead(&id!("rite.bind"), at, words, off) {
        action = CardAction::Bind(facts.choice());
        facts.asking = true;
        facts.refused.clear();
    }
    let close = asking.or(unarmed(armed));
    let words = w(W::RiteNotYet);
    if plain(ui, &not_yet, &mut row, false, words, keys::ESCAPE, close) {
        action = CardAction::Done;
    }
    tick(facts, ui, row, armed && !facts.asking);
    if armed && !facts.asking {
        ui.focus_default(&not_yet);
        if ui.key(Key::Escape) {
            action = CardAction::Done;
        }
    }
    action
}

/// The box and what one says by ticking it.
fn tick<C: Canvas>(facts: &mut Facts, ui: &mut Ui<'_, C>, row: Rect, live: bool) {
    let s = ui.scale;
    let words = w(match facts.late {
        true => W::RiteLateTick,
        false => W::RiteTick,
    });
    let wide = (ui.measure(Style::Text, words) + 22.0 * s).min(row.w);
    let high = super::PLAIN_H * s;
    let y = (row.y + (row.h - high) * 0.5).round();
    let mut ticked = facts.ticked;
    let at = Rect::new(row.x, y, wide.round(), high);
    ui.checkbox(id!("rite.tick"), at, words, &mut ticked);
    if live {
        facts.ticked = ticked;
    }
}

/// Everything over the foot, from the top of `r`. Returns the height.
fn top<C: Canvas>(
    facts: &mut Facts,
    ui: &mut Ui<'_, C>,
    r: Rect,
    f: &Frame<'_>,
    armed: bool,
) -> f32 {
    let s = ui.scale;
    // What it does at the right of the title: it is read first.
    let lead_w = r.w * 0.42;
    let title = Rect::new(r.x, r.y, r.w - lead_w, 0.0);
    let mut y = r.y + super::head(ui, title, &facts.over, w(W::RiteTitle));
    let says = w(if facts.late {
        W::RiteLateLead
    } else {
        W::RiteLead
    });
    let line = ui.line_of(Style::Text);
    let lines = ui::wrap_measured(says, lead_w, |t| ui.measure(Style::Text, t));
    let mut ly = r.y + ((y - r.y - line * lines.len() as f32) * 0.5).round();
    for text in &lines {
        let x = r.x + r.w - ui.measure(Style::Text, text);
        ui.text(Style::Text, Ink::Dim, x.round(), ly, text);
        ly += line;
    }
    // The late card says nothing of the build, and has the room of it for the weapons.
    if !facts.late || facts.others_up {
        y = rule(ui, r, y - 3.0 * s);
        let at = Rect::new(r.x, y, r.w, 0.0);
        // (Each as high as the higher of the two: the card does not move under the pointer.)
        let mut high = 0.0f32;
        if !facts.late && !facts.others.is_empty() {
            let room = Rect::new(0.0, 0.0, r.w, 0.0);
            ui.dry_run(|ui| high = build(facts, ui, room).max(others(facts, ui, room)));
        }
        let own = match facts.others_up {
            true => others(facts, ui, at),
            false => build(facts, ui, at),
        };
        y += own.max(high);
        y += 4.0 * s;
    }
    y += wakes(facts, ui, Rect::new(r.x, y, r.w, 0.0), f, armed) + 4.0 * s;
    y += warning(facts, ui, Rect::new(r.x, y, r.w, 0.0));
    y - r.y
}

/// What the Essence becomes in the weapons that are not carried, two columns of them, and what
/// one does who wants one. Returns the height.
fn others<C: Canvas>(facts: &Facts, ui: &mut Ui<'_, C>, r: Rect) -> f32 {
    let s = ui.scale;
    let line = ui.line_of(Style::Text);
    ui.text(Style::Head, Ink::Bone, r.x, r.y, w(W::RiteOthersHead));
    let top = r.y + ui.line_of(Style::Head) + 2.0 * s;
    let rows = facts.others.len().div_ceil(2);
    let half = ((r.w - 14.0 * s) * 0.5).round();
    let widest = |rows: &[(String, String)]| {
        let wide = |(weapon, _): &(String, String)| ui.measure(Style::Text, weapon);
        rows.iter().map(wide).fold(0.0, f32::max) + 9.0 * s
    };
    let columns: Vec<(f32, &[(String, String)])> = facts
        .others
        .chunks(rows.max(1))
        .map(|rows| (widest(rows), rows))
        .collect();
    for (n, (names, rows)) in columns.into_iter().enumerate() {
        let x = r.x + n as f32 * (half + 14.0 * s);
        for (i, (weapon, form)) in rows.iter().enumerate() {
            let y = top + i as f32 * line;
            ui.text(Style::Text, Ink::Dim, x, y, weapon);
            ui.text(Style::Text, Ink::Bone, x + names, y, form);
        }
    }
    let y = top + rows as f32 * line + 2.0 * s;
    let at = Rect::new(r.x, y, r.w, 0.0);
    y + ui.words(Style::Small, Ink::Dim, at, w(W::RiteOthersLine)) - r.y
}

/// Who it is and what is bound. Returns the height.
fn build<C: Canvas>(facts: &Facts, ui: &mut Ui<'_, C>, r: Rect) -> f32 {
    let s = ui.scale;
    let face = Rect::new(r.x, r.y, FACE * s, FACE * s);
    ui.portrait(face, facts.portrait.as_deref(), &facts.name);
    let x = face.x + face.w + 12.0 * s;
    let mut y = r.y;
    let wide = ui.text(Style::Head, Ink::Bone, x, y, &facts.name);
    let small = y + ui.line_of(Style::Head) - ui.line_of(Style::Text) - s;
    ui.text(
        Style::Text,
        Ink::Dim,
        x + wide + 6.0 * s,
        small,
        &facts.body,
    );
    y += ui.line_of(Style::Head);
    let label_w = facts
        .rows
        .iter()
        .map(|row| ui.measure(Style::Text, row.label))
        .fold(0.0, f32::max)
        + 10.0 * s;
    for row in &facts.rows {
        ui.text(Style::Text, Ink::Dim, x, y, row.label);
        let mut vx = x + label_w;
        for icon in &row.icons {
            let side = 12.0 * s;
            let at = Rect::new(vx, y, side, side);
            ui.icon(at, Some(icon), "spell", IconState::Ready);
            vx += side + 4.0 * s;
        }
        let room = r.x + r.w - vx;
        y += ui.words(
            Style::Text,
            Ink::Bone,
            Rect::new(vx, y, room, 0.0),
            &row.value,
        );
        for under in &row.under {
            let at = Rect::new(vx, y - s, room, 0.0);
            y += ui.words(Style::Small, Ink::Dim, at, under);
        }
    }
    (y - r.y).max(face.h)
}

/// The Essence: in which weapon (a choice where there is one) it wakes as what, with its
/// key; or that it does not, and may later. Returns the height.
fn wakes<C: Canvas>(
    facts: &mut Facts,
    ui: &mut Ui<'_, C>,
    r: Rect,
    f: &Frame<'_>,
    armed: bool,
) -> f32 {
    let s = ui.scale;
    let pad = 7.0 * s;
    let inner = Rect::new(r.x + pad, r.y + pad, r.w - 2.0 * pad, 0.0);
    // Measured, then drawn on its inset.
    let mut dry = facts.clone();
    let mut high = 0.0;
    let room = Rect::new(0.0, 0.0, inner.w, 0.0);
    ui.dry_run(|ui| high = essence(&mut dry, ui, room, f, armed));
    ui.inset(Rect::new(r.x, r.y, r.w, high + 2.0 * pad));
    essence(facts, ui, inner, f, armed);
    high + 2.0 * pad
}

fn essence<C: Canvas>(
    facts: &mut Facts,
    ui: &mut Ui<'_, C>,
    r: Rect,
    f: &Frame<'_>,
    armed: bool,
) -> f32 {
    let s = ui.scale;
    let line = ui.line_of(Style::Text);
    let picked = facts.picked.min(facts.forms.len().saturating_sub(1));
    facts.picked = picked;
    let shown = facts
        .kept
        .clone()
        .or_else(|| facts.forms.get(picked).cloned());
    let Some(form) = shown else {
        ui.text(Style::Text, Ink::Gold, r.x, r.y, w(W::RiteWakesHead));
        others_button(facts, ui, r, armed);
        let at = Rect::new(r.x, r.y + line, r.w, 0.0);
        return line + ui.words(Style::Text, Ink::Bone, at, w(W::RiteWakesNone));
    };
    let mut y = r.y;
    // The choice, where there is more than one weapon to wake it in.
    if facts.kept.is_none() && facts.forms.len() > 1 {
        let choose = w(W::RiteWakesChoose);
        let h = 20.0 * s;
        let drop = notice::drop_in(ui, Style::Text, h);
        let x = r.x + ui.text(Style::Text, Ink::Gold, r.x, y + drop, choose) + 8.0 * s;
        let options: Vec<(&str, &str)> = facts
            .forms
            .iter()
            .map(|f| (f.template.as_str(), f.weapon.as_str()))
            .collect();
        let widest = options
            .iter()
            .map(|(_, words)| ui.measure(Style::Text, words))
            .fold(0.0, f32::max);
        let wide = ((widest + 16.0 * s) * options.len() as f32).min(r.x + r.w - x);
        let mut at = picked;
        ui.segmented(
            &id!("rite.weapon"),
            Rect::new(x, y, wide, h),
            &options,
            &mut at,
        );
        if armed && !facts.asking {
            facts.picked = at;
        }
        y += h + 4.0 * s;
    }
    // One kind carried: that there is a choice, and that this is all there is to choose from
    // (B-33).
    let alone = facts.kept.is_none() && facts.forms.len() == 1;
    if alone {
        let words = say(W::RiteWakesOne, &[("item", form.weapon.as_str().into())]);
        y += ui.words(Style::Text, Ink::Gold, Rect::new(r.x, y, r.w, 0.0), &words) + 3.0 * s;
    }
    let top = y;
    let side = ICON * s;
    let icon = Rect::new(r.x, y, side, side);
    ui.icon(icon, form.icon.as_deref(), "signature", IconState::Ready);
    let cap = facts
        .key
        .map(|action| keys::cap(action, f.keys, f.platform))
        .filter(|cap| !cap.is_empty() && !ui.touch);
    let gap = 9.0 * s;
    let cap_w = cap.map_or(0.0, |cap| notice::cap_width(ui, cap));
    let x = r.x + side + gap;
    let mut room = r.w - side - gap - cap_w - gap;
    let head = if form.weapon.is_empty() {
        w(W::RiteKept).to_string()
    } else {
        say(W::RiteWakesIn, &[("item", form.weapon.as_str().into())])
    };
    // The other weapons' at the right of it, and the key then under that.
    let mut cap_y = top + (side - 16.0 * s) * 0.5;
    if let Some(at) = others_button(facts, ui, Rect { y: top, ..r }, armed) {
        cap_y = at.y + at.h + 3.0 * s;
        // (Under a head the form's line stands lower than both.)
        room = match alone {
            true => at.x - gap - x,
            false => r.w - side - gap,
        };
    }
    if !alone {
        ui.text(Style::Text, Ink::Gold, x, y, &head);
        y += line;
    }
    let named = ui.text(Style::Head, Ink::Bone, x, y, &form.name);
    if !form.again.is_empty() {
        let foot = y + ui.line_of(Style::Head) - ui.line_of(Style::Small) - s;
        ui.text(
            Style::Small,
            Ink::Dim,
            x + named + 8.0 * s,
            foot,
            &form.again,
        );
    }
    y += ui.line_of(Style::Head);
    y += ui.words(
        Style::Text,
        Ink::Bone,
        Rect::new(x, y, room, 0.0),
        &form.line,
    );
    if let Some(cap) = cap {
        ui.keycap_told(r.x + r.w - cap_w, cap_y.round(), cap);
    }
    (y - r.y).max(top + side - r.y)
}

/// The small button that puts what the other weapons wake in the build's place, and back, at the
/// right of the inset's first line. Returns where it is; `None`: there are none to tell of.
fn others_button<C: Canvas>(
    facts: &mut Facts,
    ui: &mut Ui<'_, C>,
    r: Rect,
    armed: bool,
) -> Option<Rect> {
    if facts.others.is_empty() {
        return None;
    }
    let s = ui.scale;
    let words = w(match facts.others_up {
        true => W::RiteOthersBack,
        false => W::RiteOthers,
    });
    let wide = (ui.measure(Style::Text, words) + 16.0 * s).round();
    let high = if ui.touch { 22.0 * s } else { 17.0 * s };
    let at = Rect::new(r.x + r.w - wide, r.y - 2.0 * s, wide, high);
    let off = unarmed(armed).or(facts.asking.then_some(""));
    if ui.button_or(id!("rite.others"), at, words, off) {
        facts.others_up = !facts.others_up;
    }
    Some(at)
}

/// What cannot be undone, in red beside a padlock, and what may still change. Returns the
/// height.
fn warning<C: Canvas>(facts: &Facts, ui: &mut Ui<'_, C>, r: Rect) -> f32 {
    let s = ui.scale;
    let side = 16.0 * s;
    ui.canvas.layer(ui::LAYER_INK);
    let red = ui::ink_of(Ink::Bad, ui::Ground::Paper);
    ui.canvas.image(r.x, r.y + s, side, side, "lock", red);
    let x = r.x + side + 7.0 * s;
    let room = r.x + r.w - x;
    let wakes = facts.kept.is_some() || !facts.forms.is_empty();
    let gear = w(match wakes {
        true => W::RiteAfter2,
        false => W::RiteAfter2None,
    });
    let (head, under) = if facts.late {
        (w(W::RiteLateOnce).to_string(), gear.to_string())
    } else {
        let more = [gear, w(W::RiteAfter3)].join(" ");
        (w(W::RiteAfter1).to_string(), more)
    };
    // The largest words the card has room for: this is what one agrees to.
    let style = if ui.measure(Style::Head, &head) <= room {
        Style::Head
    } else {
        Style::Text
    };
    let mut y = r.y + ui.words(style, Ink::Bad, Rect::new(x, r.y, room, 0.0), &head);
    y += ui.words(Style::Small, Ink::Bone, Rect::new(x, y, room, 0.0), &under);
    y - r.y
}
