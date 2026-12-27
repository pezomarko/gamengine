//! Where to begin (CLIENT.md 4.2, HUB.md 3.12): a hub may run more than one place a
//! character begins in (the valley on the land and today's Town, while both stand). Play
//! asks the hub for its zones first; with one such place nothing is asked of the player
//! and the way in is what it always was, with several a card names them and the one
//! picked is the zone the entry names.

use gm_words::find;

use super::stage;
use super::*;

/// The places to begin in, by their zones' ids as the hub lists them, the one picked, and
/// whose choice it is.
pub(super) struct Begin {
    character: CharacterId,
    places: Vec<String>,
    picked: usize,
}

impl Front {
    /// Play, or Begin on a new character: the hub's zones are asked for, and the entry
    /// follows their answer.
    pub(super) fn play(&mut self, character: CharacterId) {
        self.ask(w(W::UiLoginWayIn));
        let session = self.session();
        let asked = self.hub.call(PlayerRequest::ListZones { session });
        self.zones_asked = Some((character, asked));
        // An answer that is here already is not waited a frame for.
        self.zones_came();
    }

    /// The hub's zones, if they were asked for and have come: one place to begin in (or a
    /// hub that did not say) is entered as ever, several are offered.
    pub(super) fn zones_came(&mut self) {
        let Some((character, asked)) = &self.zones_asked else {
            return;
        };
        let Some(answer) = asked.take() else {
            return;
        };
        let character = *character;
        self.zones_asked = None;
        let zones = match answer {
            Ok(PlayerResponse::Zones(zones)) => zones,
            _ => Vec::new(),
        };
        let places = self.places(character, &zones);
        if places.len() < 2 {
            self.enter(character, String::new());
            return;
        }
        let last = self.last_zone(character);
        let picked = (places.iter())
            .position(|place| Some(place) == last)
            .unwrap_or(0);
        self.busy = "";
        self.begin = Some(Begin {
            character,
            places,
            picked,
        });
        self.screen = Screen::Begin;
    }

    fn last_zone(&self, character: CharacterId) -> Option<&String> {
        let c = self.characters.iter().find(|c| c.id == character)?;
        c.last_zone.as_ref()
    }

    /// The zones `character` may begin in: those that play the map of the journey's first
    /// stage, open to all, and reachable from here. None for a character that was last
    /// somewhere else (a dungeon it lost its line in): it goes back there.
    fn places(&self, character: CharacterId, zones: &[ZoneSummary]) -> Vec<String> {
        let Some(start) = self.content.as_ref().and_then(|p| p.stages.first()) else {
            return Vec::new();
        };
        let places: Vec<String> = zones
            .iter()
            .filter(|z| z.map == start.zone && z.requires.is_empty())
            .filter(|z| z.web || !cfg!(target_arch = "wasm32"))
            .map(|z| z.id.clone())
            .collect();
        match self.last_zone(character) {
            Some(last) if !places.contains(last) => Vec::new(),
            _ => places,
        }
    }

    /// The card: a row a place, its name on a button and what it is under it. A click or
    /// Enter begins there; the arrows go from one to the next; Back and Escape lead to
    /// the characters.
    pub(super) fn begin_screen<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> Action {
        let Some(begin) = &mut self.begin else {
            self.screen = Screen::Characters;
            return Action::None;
        };
        let s = ui.scale;
        let (head, text) = (ui.line_of(Style::Head), ui.line_of(Style::Text));
        let button = ui.button_height();
        // A row: the button, two lines of what the place is, and air.
        let row = button + 2.0 * text + 10.0 * s;
        let wide = (PANEL_UNITS * s).min(ui.size().0 - 16.0 * s);
        let high = head + 12.0 * s + row * begin.places.len() as f32 + button + 16.0 * s;
        let inner = ui.plate(Rect::centred(ui.size(), wide, high));
        stage::centred(ui, Style::Head, Ink::Bone, inner, w(W::UiBeginTitle));
        if ui.key(Key::Up) {
            begin.picked = (begin.picked + begin.places.len() - 1) % begin.places.len();
            ui.focus(&Id::n("begin.place", begin.picked));
        }
        if ui.key(Key::Down) {
            begin.picked = (begin.picked + 1) % begin.places.len();
            ui.focus(&Id::n("begin.place", begin.picked));
        }
        ui.focus_default(&Id::n("begin.place", begin.picked));
        let mut go = None;
        let mut y = inner.y + head + 12.0 * s;
        for (i, place) in begin.places.iter().enumerate() {
            let (name, _) = crate::words::place(place);
            let at = Rect::new(inner.x, y, inner.w, button);
            if ui.button(Id::n("begin.place", i), at, name) {
                go = Some(i);
            }
            if let Some(line) = line_of(place) {
                let under = Rect::new(inner.x, y + button + 2.0 * s, inner.w, 2.0 * text);
                stage::para(ui, Style::Text, Ink::Dim, under, line);
            }
            y += row;
        }
        let back = w(W::UiBeginBack);
        let bw = ui.measure(Style::Text, back) + 24.0 * s;
        let at = Rect::new(inner.x, inner.y + inner.h - button, bw, button);
        if ui.button(id!("begin.back"), at, back) || ui.key(Key::Escape) {
            // (A character made a moment ago stands in the list by now.)
            self.begin = None;
            self.screen = Screen::Characters;
            return Action::None;
        }
        if let Some(i) = go {
            let (character, zone) = (begin.character, begin.places[i].clone());
            self.begin = None;
            self.entering.clear();
            self.screen = Screen::Entering;
            self.enter(character, zone);
        }
        Action::None
    }
}

/// What a place is to one about to begin there: the card's own line for it (the two the
/// card knows are written as a pair, `ui.begin.line`), else the place's own line
/// (CLIENT.md 4.2).
fn line_of(zone: &str) -> Option<&'static str> {
    match zone {
        "monastery_valley" => Some(w(W::UiBeginLineMonasteryValley)),
        "town" => Some(w(W::UiBeginLineTown)),
        _ => find("place", zone, "line"),
    }
}
