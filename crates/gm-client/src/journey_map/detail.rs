//! The picked place in words: which stage it is and how it stands, what to do there, what
//! it gives, how it is won, where it is; and the way to it.

use super::*;
use crate::ui::{IconState, Seen};
use gm_words::num;

/// What is said of a place, whichever it is.
struct Said {
    /// Which of how many, and how it stands to the character; its ink.
    over: (String, Ink),
    name: &'static str,
    /// What to do.
    task: String,
    /// The rows under it: what it is about, in how many words it takes.
    rows: Vec<Fact>,
    /// The button's words, why it is off, and what it asks for.
    button: (&'static str, Option<String>, MapAction),
}

/// A row: its label, its words, small print under them (dropped where there is no room),
/// and a picture before the words.
struct Fact {
    label: &'static str,
    words: String,
    small: Vec<String>,
    icon: Option<(Option<String>, &'static str)>,
}

fn stage_said(v: &MapView<'_>, i: usize, stage: &StageDef) -> Said {
    let walk = &v.walk;
    let count = say(
        W::UiHudStageOf,
        &[
            ("n", Arg::Int(i as i64 + 1)),
            ("max", Arg::Int(walk.stages().len() as i64)),
        ],
    );
    let state = walk.state(i);
    let (how, ink) = match state {
        State::Done => (w(W::JourneyStateDone).to_string(), Ink::Good),
        State::Now => (w(W::JourneyStateCurrent).to_string(), Ink::Gold),
        // What opens it, said where the eye is and not only by the grey button.
        State::Later => (walk.opens_after(i), Ink::Dim),
    };
    let part = walk.part_rule(stage);
    let opens = walk.opens(stage);
    let gives = Fact {
        label: w(W::UiMapGives),
        words: walk.gives(stage),
        // What it does; of a skill nobody can name yet (the signature, before the Rite),
        // what such a skill is and where it comes from.
        small: opens
            .and_then(|(cell, _, def)| match def {
                Some(def) => find("ability", &def.key, "line"),
                None => find("cell", cell, "source"),
            })
            .map(str::to_string)
            .into_iter()
            .collect(),
        icon: opens.map(|(_, kind, def)| {
            let icon = def.and_then(|def| v.manifest?.ability(&def.key)?.icon.clone());
            (icon, kind)
        }),
    };
    let win = Fact {
        // An act (the first blow, the Rite) is done; a fight is won.
        label: w(match part.is_some() {
            true => W::UiMapWin,
            false => W::UiMapHow,
        }),
        words: match lost(v, i) {
            Some(_) => order::new_when().to_string(),
            None => find("stage", &stage.key, "win").unwrap_or("").to_string(),
        },
        small: part.filter(|_| lost(v, i).is_none()).into_iter().collect(),
        icon: None,
    };
    // What else there is to do at the place (the Yard: any weapon off the rack).
    let also = Fact {
        label: w(W::UiMapAlso),
        words: find("stage", &stage.key, "also").unwrap_or("").to_string(),
        small: Vec::new(),
        icon: None,
    };
    let mut rows = vec![gives, win, place_said(v, i, stage), also];
    rows.retain(|row| !row.words.is_empty());
    let way = v.ways.get(i).copied().flatten();
    // No mark in this map for a stage in another place: the ways out are asked instead.
    let ask = match way {
        None if stage.zone != v.zone => MapAction::Travel(stage.zone.clone()),
        _ => MapAction::ShowWay(stage.key.clone()),
    };
    let off = walk
        .way_off(i)
        .or_else(|| (way.is_none() && stage.zone == v.zone).then(|| w(W::UiMapNoMark).to_string()));
    Said {
        over: ([count, how].join(w(W::RulesJoin)), ink),
        name: find("stage", &stage.key, "name").unwrap_or(""),
        // (The fight won and the wash left: that is what to do, as the objective says.)
        task: match lost(v, i) {
            Some(lost) => order::stage_gone(&stage.key, lost.why),
            None => washing(v, stage)
                .and_then(|()| find("stage", &stage.key, "do_2"))
                .or_else(|| find("stage", &stage.key, "do"))
                .unwrap_or(&stage.task)
                .to_string(),
        },
        rows,
        button: (w(W::UiMapShow), off, ask),
    }
}

fn lost<'a>(v: &MapView<'a>, i: usize) -> Option<&'a Lost> {
    v.lost.get(i)?.as_ref()
}

/// Whether a stage's fight is won and only its wash at the shrine is left.
fn washing(v: &MapView<'_>, stage: &StageDef) -> Option<()> {
    (v.washing == Some(stage.trial.as_str())).then_some(())
}

/// Where a stage is: its place and how far, or the place of the world it is in and how one
/// gets there.
fn place_said(v: &MapView<'_>, i: usize, stage: &StageDef) -> Fact {
    let key = match stage.trial.as_str() {
        gm_net::control::RITE => "altar",
        _ if washing(v, stage).is_some() => "shrine",
        _ => &stage.key,
    };
    // "The Gate", "The training dummies": the place as a sentence has it, at its head.
    let place =
        find("place", key, "the").map_or_else(|| stage_name(stage).to_string(), gm_words::capital);
    let place = place.as_str();
    let way = v.ways.get(i).copied().flatten();
    let at = |place: &str, far: Option<f32>| {
        let far = far.map_or_else(|| w(W::UiHudHere).to_string(), num::metres);
        say(
            W::UiHudGoal,
            &[("place", place.into()), ("dist", far.as_str().into())],
        )
    };
    let (words, small) = match (lost(v, i), way) {
        (Some(lost), _) => (
            way.map_or_else(String::new, |way| at(&lost.out, way.far)),
            None,
        ),
        (None, Some(Way { in_map: true, far })) => (at(place, far), None),
        (None, None) if stage.zone == v.zone => (place.to_string(), None),
        (None, _) => {
            let the = crate::words::place(&stage.zone).1;
            let small = match way.and_then(|way| way.far) {
                Some(far) => say(
                    W::UiMapWayThere,
                    &[("dist", num::metres(far).as_str().into())],
                ),
                None => w(W::UiMapByTravel).to_string(),
            };
            (
                say(
                    W::UiMapInPlace,
                    &[("place", place.into()), ("the", the.into())],
                ),
                Some(small),
            )
        }
    };
    Fact {
        label: w(W::UiMapWhere),
        words,
        small: small.into_iter().collect(),
        icon: None,
    }
}

/// What the world offers after the last stage.
fn after_said(v: &MapView<'_>) -> Said {
    let bound = v.walk.bound();
    let rite = v.walk.stages().last().map_or("", |stage| stage_name(stage));
    let rite = gm_words::in_sentence(rite);
    let shut = say(W::UiTravelLockStage, &[("stage", rite.as_str().into())]);
    let after = &v.walk.pack.after;
    let zone = after
        .iter()
        .map(|a| &a.zone)
        .find(|zone| *zone != v.zone)
        .cloned();
    let foot =
        |zone: &str| on_foot(v.foot, zone).map(|the| say(W::UiMapOnFoot, &[("the", the.into())]));
    let walk = zone.as_deref().and_then(foot);
    let rows = after
        .iter()
        .map(|a| Fact {
            label: find("stage", "after", &format!("{}_at", a.key)).unwrap_or(""),
            words: find("stage", "after", &format!("{}_do", a.key))
                .unwrap_or(&a.text)
                .to_string(),
            small: foot(&a.zone)
                .filter(|_| a.zone != v.zone)
                .into_iter()
                .collect(),
            icon: None,
        })
        .collect();
    Said {
        over: match bound {
            true => (w(W::BindingBound).to_string(), Ink::Good),
            false => (shut.clone(), Ink::Dim),
        },
        name: w(W::UiMapAfter),
        task: w(W::UiMapAfterDo).to_string(),
        rows,
        button: (
            w(W::UiMenuTravel),
            (!bound).then_some(shut).or(walk),
            zone.map_or(MapAction::Close, MapAction::Travel),
        ),
    }
}

/// The picked place's description, and what its button asked for. The keyboard is the
/// button's while nothing else has it, and as a place is `pressed`: Enter again is the way.
/// (One that is off never gets it: the words over the name say why it is.)
pub(super) fn draw<C: Canvas>(
    ui: &mut Ui<'_, C>,
    plan: &Plan,
    v: &MapView<'_>,
    picked: usize,
    pressed: bool,
) -> MapAction {
    let s = ui.scale;
    let stage = v.walk.stages().get(picked);
    let said = match stage {
        Some(stage) => stage_said(v, picked, stage),
        None => after_said(v),
    };
    ui.set_ground(Ground::Paper);
    let mut inner = ui.inset(plan.detail).inset(2.0 * s);
    let button_h = 28.0 * s;
    let (left, right) = if plan.wide {
        // The head over the rows, the button across the foot.
        let button = inner.cut_bottom(button_h);
        let mut rows = inner;
        let head = head(
            ui,
            inner,
            &said,
            stage.map(|stage| medal::picture(v, stage)),
        );
        rows.cut_top(head + 3.0 * s);
        ui.rule(Rect::new(rows.x, rows.y, rows.w, s));
        rows.cut_top(5.0 * s);
        (button, rows)
    } else {
        // Side by side: the head and the button, a rule, the rows.
        let mut left = inner.cut_left((inner.w * 0.42).round());
        inner.cut_left(9.0 * s);
        ui.rule(Rect::new(inner.x, inner.y, s, inner.h));
        inner.cut_left(9.0 * s);
        let button = left.cut_bottom(button_h);
        head(ui, left, &said, stage.map(|stage| medal::picture(v, stage)));
        (button, inner)
    };
    rows(ui, right, &said.rows);
    let (words, off, ask) = said.button;
    let way = id!("journey.way");
    match (&off, pressed) {
        (None, true) => ui.focus(&way),
        (None, false) => ui.focus_default(&way),
        (Some(_), _) => {}
    }
    let asked = match v.hands.platform {
        Platform::Touch => ui.button_lead(&way, left, words, off.as_deref()),
        _ => {
            let cap = keys::cap_of(keys::Input::Key(KeyCode::Enter));
            ui.button_lead_key(&way, left, words, cap, off.as_deref())
        }
    };
    match asked {
        true => ask,
        false => MapAction::None,
    }
}

/// Which stage, its name, what to do, and its picture at the right. Returns its height.
fn head<C: Canvas>(
    ui: &mut Ui<'_, C>,
    mut at: Rect,
    said: &Said,
    picture: Option<(Option<&str>, &str)>,
) -> f32 {
    let s = ui.scale;
    let top = at.y;
    let mut foot = top;
    if let Some((key, kind)) = picture {
        let side = 40.0 * s;
        let r = Rect::new(at.x + at.w - side, at.y, side, side);
        ui.canvas.layer(crate::ui::LAYER_PLATES);
        ui.canvas
            .frame(r.x, r.y, r.w, r.h, "portrait_frame", s, [1.0; 4]);
        let was = ui.set_ground(Ground::Wood);
        ui.icon(r.inset(3.0 * s), key, kind, IconState::Ready);
        ui.set_ground(was);
        ui.saw(Seen {
            id: Some(id!("journey.portrait")),
            rect: r,
            ..Seen::default()
        });
        at.cut_right(side + 6.0 * s);
        foot = r.y + r.h;
    }
    let (over, ink) = &said.over;
    let over = ui.words(Style::Text, *ink, Rect { h: 0.0, ..at }, over);
    at.cut_top(over - s);
    ui.text(Style::Title, Ink::Bone, at.x, at.y, said.name);
    at.cut_top(ui.line_of(Style::Title) - 2.0 * s);
    at.h = 0.0;
    let task = ui.words(Style::Text, Ink::Bone, at, &said.task);
    foot.max(at.y + task) - top
}

/// The rows: the labels in a column, the words beside them; and of the small print what
/// there is room for, the way there before the rest.
fn rows<C: Canvas>(ui: &mut Ui<'_, C>, at: Rect, facts: &[Fact]) {
    let s = ui.scale;
    let label_w = facts
        .iter()
        .map(|f| ui.measure(Style::Text, f.label))
        .fold(0.0, f32::max)
        + 8.0 * s;
    // Which of the rows say their small print.
    let mut small = vec![false; facts.len()];
    let way = facts.iter().position(|f| f.label == w(W::UiMapWhere));
    for i in way.into_iter().chain(0..facts.len()) {
        small[i] = !facts[i].small.is_empty();
        if small[i] && height(ui, at.w - label_w, facts, &small) > at.h {
            small[i] = false;
        }
    }
    let mut y = at.y;
    for (fact, small) in facts.iter().zip(&small) {
        ui.text(Style::Text, Ink::Dim, at.x, y, fact.label);
        let mut x = at.x + label_w;
        if let Some((key, kind)) = &fact.icon {
            let r = Rect::new(x, y - 2.0 * s, 15.0 * s, 15.0 * s);
            ui.icon(r, key.as_deref(), kind, IconState::Ready);
            x += 19.0 * s;
        }
        let room = Rect::new(x, y, at.x + at.w - x, 0.0);
        y += ui.words(Style::Text, Ink::Bone, room, &fact.words);
        if *small {
            y += under(fact, s);
            for line in &fact.small {
                let room = Rect::new(at.x + label_w, y - s, at.w - label_w, 0.0);
                y += ui.words(Style::Small, Ink::Dim, room, line) - s;
            }
        }
        y += 3.0 * s;
    }
}

/// The air between a row's words and its small print: the picture before them is the taller.
fn under(fact: &Fact, s: f32) -> f32 {
    if fact.icon.is_some() { 2.0 * s } else { 0.0 }
}

/// How high `rows` draws these, their words `wide` pixels wide.
fn height<C: Canvas>(ui: &Ui<'_, C>, wide: f32, facts: &[Fact], small: &[bool]) -> f32 {
    let s = ui.scale;
    let lines = |style: Style, room: f32, text: &str| {
        crate::ui::wrap_measured(text, room, |t| ui.measure(style, t)).len() as f32
            * ui.line_of(style)
    };
    facts
        .iter()
        .zip(small)
        .map(|(fact, small)| {
            let icon = if fact.icon.is_some() { 19.0 * s } else { 0.0 };
            let mut h = lines(Style::Text, wide - icon, &fact.words) + 3.0 * s;
            if *small {
                h += under(fact, s);
                h += fact
                    .small
                    .iter()
                    .map(|l| lines(Style::Small, wide, l) - s)
                    .sum::<f32>();
            }
            h
        })
        .sum()
}
