//! The ways out (CLIENT.md 4.6): one card on paper for `E` at a signpost or a door of the
//! world and for Travel in the menu. The places are the hub's zones; what is locked, and
//! by which trials, is what the hub's list says of each (`ZoneSummary::requires`) held
//! against what the hub says this character has passed: the hub is who lets one in.

use winit::keyboard::KeyCode;

use super::pages::mid;
use super::*;

/// A row of the list is this many dots high: a name and two lines of small print, which
/// under fingers is set in the text face.
const ROW: f32 = 40.0;
const FINGER_ROW: f32 = 48.0;
/// The card: its breadth, the list's, and the most rows shown at once.
const CARD: f32 = 596.0;
const LIST: f32 = 356.0;
const MOST: usize = 6;

#[derive(Default)]
pub struct Travel {
    zones: Vec<ZoneSummary>,
    /// The trials this character has passed, as the hub's list of characters says;
    /// `None` until it has answered.
    passed: Option<Vec<String>>,
    picked: usize,
    asked: [Option<Pending<Answer>>; 2],
    /// The hub did not say: there is nothing to pick from.
    failed: bool,
    /// The zone the door it was opened at leads to.
    want: Option<String>,
    /// Opened at a sign in the world: closing it closes the menu.
    at_sign: bool,
    /// The opening pick was made.
    placed: bool,
    /// The zone asked for and where one stood then, until the zone's answer.
    going: Option<(String, String)>,
    /// The zone's refusal of the last asking: its sentence.
    refusal: Option<String>,
}

/// Why a place cannot be gone to now.
#[derive(Clone, Debug, PartialEq)]
enum Shut {
    Here,
    Full,
    NoBrowser,
    /// With the sentence that says when it opens.
    Locked(String),
}

/// When a zone that asks for `requires` opens, as a sentence: any one of them opens it
/// (COMPANIONS.md 11), so two are joined by "or". A trial the table has no stage for
/// leaves the word alone.
fn lock_words(requires: &[String], stages: &[StageDef]) -> String {
    let names: Option<Vec<String>> = requires
        .iter()
        .map(|trial| {
            let stage = stages.iter().find(|s| s.trial == *trial)?;
            find("stage", &stage.key, "name").map(gm_words::in_sentence)
        })
        .collect();
    match names.filter(|n| !n.is_empty()) {
        Some(names) => {
            let stage = gm_words::joined(&names, W::ListOr);
            say(W::UiTravelLockStage, &[("stage", (&stage).into())])
        }
        None => w(W::UiTravelLocked).to_string(),
    }
}

impl Travel {
    /// Ask the hub for the zones and for this account's characters (whose journeys say
    /// what is open to each), and start from nothing.
    pub fn open(
        &mut self,
        hub: &dyn HubApi,
        session: SessionId,
        want: Option<String>,
        at_sign: bool,
    ) {
        *self = Travel {
            picked: ui::NONE,
            asked: [
                Some(hub.call(PlayerRequest::ListZones { session })),
                Some(hub.call(PlayerRequest::Characters { session })),
            ],
            want,
            at_sign,
            ..Travel::default()
        };
    }

    /// The zone refused the travel asked for (`FromZone::TravelRefused`): the card says
    /// so. False when no travel of the card's was waiting (the words go where they went).
    pub fn refused(&mut self, reason: &str) -> bool {
        match self.going.take() {
            Some(_) => {
                self.refusal = Some(reason.to_string());
                true
            }
            None => false,
        }
    }

    /// What the hub answered since the last frame.
    fn hear(&mut self, place: Place<'_>) {
        for i in 0..2 {
            let Some(answer) = self.asked[i].as_ref().and_then(|a| a.take()) else {
                continue;
            };
            self.asked[i] = None;
            match answer {
                Ok(PlayerResponse::Zones(zones)) => self.zones = zones,
                Ok(PlayerResponse::Characters(list)) => {
                    self.passed = list
                        .into_iter()
                        .find(|c| Some(c.id) == place.character)
                        .map(|c| c.journey.passed);
                }
                _ => self.failed = true,
            }
        }
    }

    /// What a place is to this character: once the journey is done, what is there for whoever
    /// has walked it ("Your journey runs through it" is no reason to go down again).
    fn about(&self, zone: &ZoneSummary) -> &'static str {
        let walked = |passed: &Vec<String>| passed.iter().any(|t| t == gm_net::control::RITE);
        self.passed
            .as_ref()
            .filter(|passed| walked(passed))
            .and_then(|_| find("place", &zone.id, "line_bound"))
            .or_else(|| find("place", &zone.id, "line"))
            .unwrap_or_default()
    }

    fn shut(&self, zone: &ZoneSummary, place: Place<'_>) -> Option<Shut> {
        // Locked for this character unless the hub said it passed one of the trials.
        let open = zone.requires.is_empty()
            || self
                .passed
                .as_ref()
                .is_some_and(|passed| passed.iter().any(|t| zone.requires.contains(t)));
        if zone.id == place.here {
            Some(Shut::Here)
        } else if !open {
            Some(Shut::Locked(lock_words(&zone.requires, place.stages)))
        } else if zone.players >= zone.max_players {
            Some(Shut::Full)
        } else if cfg!(target_arch = "wasm32") && !zone.web {
            Some(Shut::NoBrowser)
        } else {
            None
        }
    }

    /// The zone the journey's next stage is played in, when that is not here. (Here is
    /// also a zone that plays the stage's map under an id of its own: the valley beside the
    /// Town, HUB.md 3.12. The other zone of that map is not where the journey leads.)
    fn next(&self, place: Place<'_>) -> Option<&ZoneSummary> {
        let passed = self.passed.as_ref()?;
        let stage = place.stages.iter().find(|s| !passed.contains(&s.trial))?;
        let here = self.zones.iter().find(|z| z.id == place.here);
        if here.is_some_and(|z| z.map == stage.zone) {
            return None;
        }
        self.zones
            .iter()
            .find(|z| z.map == stage.zone && z.id != place.here)
    }

    /// The row picked as the card opens: the next stage's place, else where the door
    /// leads, else the first place one can go to; never one that is shut.
    fn opening_pick(&self, place: Place<'_>) -> usize {
        let open = |z: &ZoneSummary| self.shut(z, place).is_none();
        let at = |id: &str| self.zones.iter().position(|z| z.id == id && open(z));
        self.next(place)
            .and_then(|z| at(&z.id))
            .or_else(|| self.want.as_deref().and_then(at))
            .or_else(|| self.zones.iter().position(open))
            .unwrap_or(ui::NONE)
    }

    /// What the card says under the picked place, and whether it is bad news: a
    /// refusal, the travel under way, why the place is shut.
    fn status(&self, shut: Option<&Shut>) -> Option<(String, Ink)> {
        if let Some(reason) = &self.refusal {
            return Some((reason.clone(), Ink::Bad));
        }
        if let Some((zone, _)) = &self.going {
            let the = crate::words::place(zone).1;
            return Some((say(W::UiTravelGoing, &[("the", the.into())]), Ink::Dim));
        }
        match shut? {
            Shut::Here => Some((w(W::UiTravelHere).to_string(), Ink::Dim)),
            Shut::Full => Some((w(W::UiTravelFull).to_string(), Ink::Bad)),
            Shut::NoBrowser => Some((w(W::UiTravelNotInBrowser).to_string(), Ink::Bad)),
            Shut::Locked(when) => Some((when.clone(), Ink::Bad)),
        }
    }

    /// One frame of the card. The action for the app, and whether to go back to the menu.
    pub(super) fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        offers: Offers,
        place: Place<'_>,
    ) -> (MenuAction, bool) {
        self.hear(place);
        let answered = self.asked.iter().all(Option::is_none);
        if answered && !self.placed {
            self.placed = true;
            self.picked = self.opening_pick(place);
        }
        // The travel asked for has happened: the card has done its part.
        if matches!(&self.going, Some((_, from)) if from != place.here) {
            return (MenuAction::Resume, false);
        }
        let s = ui.fit_window(CARD, 352.0);
        let (row, most) = if ui.touch {
            (FINGER_ROW, MOST - 1)
        } else {
            (ROW, MOST)
        };
        let rows = self.zones.len().clamp(3, most) as f32;
        let tall = (16.0 + 40.0 + rows * row + 12.0) * s;
        ui.dim();
        let card = Rect::centred(ui.size(), CARD * s, tall);
        let mut inner = ui.paper(card).inset(4.0 * s);
        let head = inner.cut_top(40.0 * s);
        ui.text(
            Style::Display,
            Ink::Bone,
            head.x,
            head.y,
            w(W::UiTravelTitle),
        );
        let list = inner.cut_left(LIST * s);
        inner.cut_left(12.0 * s);
        let event = self.list(ui, list, answered, place);
        let (go, close) = self.detail(ui, inner, offers, place);
        if close || ui.key(Key::Escape) {
            return match self.at_sign {
                true => (MenuAction::Resume, false),
                false => (MenuAction::None, true),
            };
        }
        let target = self
            .zones
            .get(self.picked)
            .filter(|z| self.shut(z, place).is_none() && self.going.is_none());
        // Enter that no button took is the card's own: Go.
        let go = go || event == ListEvent::Activated || ui.key(Key::Enter);
        match (go, target) {
            (true, Some(zone)) => {
                let zone = zone.id.clone();
                self.refusal = None;
                self.going = Some((zone.clone(), place.here.to_string()));
                (MenuAction::Travel(zone), false)
            }
            _ => (MenuAction::None, false),
        }
    }

    /// The places as rows: name, what it is for or when it opens, who is there.
    fn list<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        r: Rect,
        answered: bool,
        place: Place<'_>,
    ) -> ListEvent {
        let s = ui.scale;
        if self.zones.is_empty() {
            let (words, ink) = match (answered, self.failed) {
                (false, false) => (W::UiTravelAsking, Ink::Dim),
                _ => (W::UiTravelNoAnswer, Ink::Bad),
            };
            ui.text(Style::Text, ink, r.x, r.y + 4.0 * s, w(words));
            return ListEvent::None;
        }
        let next = self.next(place).map(|z| z.id.clone());
        ui.focus_default(&id!("travel.rows"));
        let n = self.zones.len();
        let row_h = if ui.touch { FINGER_ROW } else { ROW } * s;
        let (rows, event) = ui.rows(&id!("travel.rows"), r, n, row_h, &mut self.picked);
        // Another place picked: what the zone said of the last one is of the last one.
        if event == ListEvent::Picked {
            self.refusal = None;
        }
        for (i, at) in rows {
            let zone = &self.zones[i];
            let shut = self.shut(zone, place);
            let is_next = next.as_deref() == Some(zone.id.as_str());
            let says = row(ui, at, zone, self.about(zone), shut.as_ref(), is_next);
            // A row by its zone (`travel.row.town`), whatever its place in the list
            // (`Ui::rows` numbers its own): its name and what the row says of it. A shut
            // row is pressed like any other; that it is shut is in what it says.
            ui.saw(ui::Seen {
                kind: ui::SeenKind::Label,
                id: Some(Id::of("travel.row", &zone.id)),
                text: [crate::words::place(&zone.id).0, &says].join(w(W::RulesJoin)),
                rect: at,
                style: Style::Head,
                ground: ui::Ground::Paper,
                off: false,
                picked: self.picked == i,
            });
        }
        event
    }

    /// The picked place beside the list: its name, what it is, what stands in the way,
    /// and the two buttons. Whether Go and whether Close were pressed.
    fn detail<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        r: Rect,
        offers: Offers,
        place: Place<'_>,
    ) -> (bool, bool) {
        let s = ui.scale;
        let mut inner = ui.inset(r).inset(4.0 * s);
        let mut buttons = Row::new(inner.cut_bottom(24.0 * s), 6.0 * s);
        let caps = offers.platform != Platform::Touch;
        let picked = self.zones.get(self.picked);
        let shut = picked.and_then(|z| self.shut(z, place));
        let mut y = inner.y;
        if let Some(zone) = picked {
            ui.text(
                Style::Head,
                Ink::Bone,
                inner.x,
                y,
                crate::words::place(&zone.id).0,
            );
            y += ui.line_of(Style::Head);
            let line = self.about(zone);
            y = para(ui, Style::Text, Ink::Bone, (inner.x, y, inner.w), line) + 3.0 * s;
        }
        if let Some((words, ink)) = self.status(shut.as_ref()) {
            para(ui, Style::Small, ink, (inner.x, y, inner.w), &words);
        } else if picked.is_none() && !self.zones.is_empty() {
            let pick = w(W::UiTravelPick);
            para(ui, Style::Text, Ink::Dim, (inner.x, y, inner.w), pick);
        }
        let close_words = if self.at_sign {
            W::UiTravelClose
        } else {
            W::UiTravelBack
        };
        let close_at = buttons.take(78.0 * s);
        let close = key_button(
            ui,
            (id!("travel.close"), close_at),
            w(close_words),
            None,
            caps.then_some(KeyCode::Escape),
            false,
        );
        // Why Go is off, said by the button itself: the place's own reason, or none picked.
        let off = match (&self.going, picked) {
            (Some(_), _) => self.status(None).map(|(words, _)| words),
            (None, None) => Some(w(W::UiTravelPick).to_string()),
            (None, Some(_)) => shut
                .as_ref()
                .and_then(|shut| self.status(Some(shut)))
                .map(|(words, _)| words),
        };
        let go = key_button(
            ui,
            (id!("travel.go"), buttons.rest()),
            w(W::UiTravelGo),
            off.as_deref(),
            caps.then_some(KeyCode::Enter),
            true,
        );
        (go, close)
    }
}

/// A button with the cap of the screens' key that presses it at its right end (mockup
/// 17's "Close [Esc]", "Go [Enter]"), off for a reason or on. The kit's `button_key` and
/// `button_lead_key` (its second pull request) take its place in a line each.
fn key_button<C: Canvas>(
    ui: &mut Ui<'_, C>,
    (id, at): (Id, Rect),
    words: &str,
    off: Option<&str>,
    key: Option<KeyCode>,
    lead: bool,
) -> bool {
    let cap = key.map(|code| keys::cap_of(keys::Input::Key(code)));
    match (lead, cap) {
        (true, Some(cap)) => ui.button_lead_key(&id, at, words, cap, off),
        (true, None) => ui.button_lead(&id, at, words, off),
        (false, Some(cap)) => ui.button_key(&id, at, words, cap, off),
        (false, None) => ui.button_or(id, at, words, off),
    }
}

/// The mark of the journey's next place at the right of its row, its right edge at
/// `right`: a chip, as mockup 17 draws it. Returns its left edge.
fn next_mark<C: Canvas>(ui: &mut Ui<'_, C>, right: f32, y: f32) -> f32 {
    let s = ui.scale;
    let words = w(W::UiTravelNext);
    let x = (right - ui.measure(Style::Small, words) - 8.0 * s).round();
    // A chip is 13 dots high and its words 3 dots down in it: `y` is the words' top.
    ui.chip(x, y - 3.0 * s, words, true);
    x
}

/// `text` wrapped to `room.2` pixels from `(room.0, room.1)`, a line of the style under
/// another. Returns where the next line would start.
fn para<C: Canvas>(
    ui: &mut Ui<'_, C>,
    style: Style,
    ink: Ink,
    (x, mut y, wide): (f32, f32, f32),
    text: &str,
) -> f32 {
    for line in ui::wrap_measured(text, wide, |t| ui.measure(style, t)) {
        ui.text(style, ink, x, y, &line);
        y += ui.line_of(style) - ui.scale;
    }
    y
}

/// A row of the list in `at`: the place's mark and name; under it what it is for, or the
/// padlock and when it opens; at the right who is there. Returns what the row says of the
/// place's state: when it opens for a locked one, else the words at the right.
fn row<C: Canvas>(
    ui: &mut Ui<'_, C>,
    at: Rect,
    zone: &ZoneSummary,
    about: &str,
    shut: Option<&Shut>,
    next: bool,
) -> String {
    let s = ui.scale;
    let locked = matches!(shut, Some(Shut::Locked(_)));
    let ink = if locked { Ink::Off } else { Ink::Bone };
    let x = at.x + 26.0 * s;
    // The mark: where one stands, a padlock, or nothing.
    let mark = match shut {
        Some(Shut::Here) => Some(("mark_here", 10.0)),
        Some(Shut::Locked(_)) => Some(("lock", 16.0)),
        _ => None,
    };
    if let Some((piece, side)) = mark {
        let side = side * s;
        let (mx, my) = (at.x + (26.0 * s - side) * 0.5, at.y + 6.0 * s);
        ui.canvas.layer(ui::LAYER_INK);
        // (The mark is white in the atlas: on paper it takes the paper's ink.)
        let tint = match piece {
            "mark_here" => ui::ink_of(Ink::Bone, ui::Ground::Paper),
            _ => [1.0; 4],
        };
        ui.canvas.image(mx.round(), my, side, side, piece, tint);
    }
    ui.text(
        Style::Head,
        ink,
        x,
        at.y + 4.0 * s,
        crate::words::place(&zone.id).0,
    );
    // At the right: where one is, the journey's next place, or who is there.
    let note = match shut {
        Some(Shut::Here) => (w(W::UiTravelHere).to_string(), Ink::Bone),
        Some(Shut::Full) => (w(W::UiTravelFull).to_string(), Ink::Bad),
        _ if next => (w(W::UiTravelNext).to_string(), Ink::Bad),
        _ if zone.players == 0 => (w(W::UiTravelEmpty).to_string(), Ink::Dim),
        _ => (
            count(P::UiTravelPlayers, zone.players as i64, &[]),
            Ink::Dim,
        ),
    };
    let (right, y) = (at.x + at.w - 6.0 * s, mid(ui, Style::Small, at));
    let note_x = if next && shut.is_none() {
        next_mark(ui, right, y)
    } else {
        let x = (right - ui.measure(Style::Small, &note.0)).round();
        ui.text(Style::Small, note.1, x, y, &note.0);
        x
    };
    let room = (x, at.y + 18.0 * s, note_x - 8.0 * s - x);
    match shut {
        Some(Shut::Locked(when)) => {
            para(ui, Style::Small, Ink::Bad, room, when);
            when.clone()
        }
        _ => {
            para(ui, Style::Small, Ink::Dim, room, about);
            note.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(id: &str, map: &str) -> ZoneSummary {
        ZoneSummary {
            id: id.into(),
            map: map.into(),
            players: 0,
            max_players: 64,
            web: true,
            min_trust: 0,
            requires: Vec::new(),
            addr: "127.0.0.1:1".parse().unwrap(),
            cert_hash: 0,
            up_secs: 60,
        }
    }

    /// HUB.md 3.12: the valley's zone plays the map `town` under an id of its own, beside
    /// the Town. A stage of `town` is played where one stands in either; the card points
    /// at the other zone of that map from neither, and at the Dungeon from both.
    #[test]
    fn the_next_stage_is_here_in_either_zone_that_plays_its_map() {
        let stage = |key: &str, zone: &str| StageDef {
            key: key.into(),
            trial: key.into(),
            zone: zone.into(),
            ..StageDef::default()
        };
        let stages = [stage("yard", "town"), stage("gate", "dungeon")];
        let mut travel = Travel {
            zones: vec![
                zone("dungeon", "dungeon"),
                zone("monastery_valley", "town"),
                zone("town", "town"),
            ],
            passed: Some(Vec::new()),
            ..Travel::default()
        };
        let at = |here| Place {
            here,
            character: None,
            stages: &stages,
        };
        for here in ["monastery_valley", "town"] {
            assert!(travel.next(at(here)).is_none(), "{here}");
        }
        travel.passed = Some(vec!["yard".into()]);
        for here in ["monastery_valley", "town"] {
            assert_eq!(
                travel.next(at(here)).map(|z| z.id.as_str()),
                Some("dungeon")
            );
        }
    }
}
