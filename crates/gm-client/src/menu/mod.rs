//! What a person sees while playing when the game itself is not what they are looking at
//! (CLIENT.md 4.4, 4.5, 4.6, 5): the game menu and what it opens (the controls, the
//! settings, the card of the ways out), and the chat.

use crate::id;
use std::collections::VecDeque;

use gm_core::build::StageDef;
use gm_hub_proto::player::{PlayerRequest, PlayerResponse};
use gm_hub_proto::protocol::{CharacterId, SessionId, ZoneSummary};
use gm_words::{P, W, count, find, say, w};
use web_time::Instant;

use crate::hub::{Answer, HubApi, Pending};
use crate::keys::{self, Platform};
use crate::settings::{SENSITIVITY_RANGE, Settings};
use crate::ui::{self, Canvas, Column, Field, Id, Ink, Key, ListEvent, Rect, Row, Style, Ui};

mod pages;
mod title;
pub use title::*;
mod chat;
pub use chat::*;
mod controls;
mod travel;
pub use travel::Travel;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    Travel,
    Settings,
    Keys,
}

impl Page {
    /// The name a UI script waits for (CLIENT.md 9).
    pub fn name(self) -> &'static str {
        match self {
            Page::Main => "menu",
            Page::Travel => "travel",
            Page::Settings => "settings",
            Page::Keys => "keys",
        }
    }
}

/// What the app must do after a frame of the menu.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuAction {
    None,
    /// Close the menu and play on.
    Resume,
    /// Close the menu and do what the action's key does in the game (`keys::screen_key`):
    /// my character, the bag, the people, the game master's page.
    Open(keys::Action),
    /// Ask the zone for the way to this one; the card stays up for the answer.
    Travel(String),
    /// Say goodbye to the zone and show the characters.
    Leave,
    Quit,
    /// A setting changed: apply it now.
    Changed,
    /// Another control style is asked for, on the Controls page (CLIENT.md 4.5): the zone
    /// is asked as my character's window asks it.
    Style(keys::Style),
    /// A page's fullscreen, on or off (WEB.md 3.7): the browser is asked by the page.
    PageFullscreen,
    /// Out of the offline walk, to the page's form or the screen it was begun from.
    PageTitle,
}

/// What the menu may offer: a client that joined a zone directly has no hub to travel
/// through and no characters to go back to. What is not offered is not drawn.
#[derive(Clone, Copy, Debug)]
pub struct Offers {
    /// A character of the hub's is played: it has a window, a bag and people around it.
    pub character: bool,
    pub people: bool,
    /// The zone made this character a game master (GM.md 1), and this client has the page.
    pub gm: bool,
    pub travel: bool,
    pub leave: bool,
    /// In a person's offline walk: back to the first page (`Walk`).
    pub title: bool,
    pub fullscreen: bool,
    /// In a browser: whether the page is fullscreen now, so that the menu offers the
    /// other (WEB.md 3.7). `None` natively, where fullscreen is a setting.
    pub page_fullscreen: Option<bool>,
    /// Not in a browser: its tab is closed by the browser.
    pub quit: bool,
    /// Whose keys the Keys page lists (`keys::PAGE`): the control style of the character
    /// played, and what the hands are on.
    pub style: keys::Style,
    pub platform: Platform,
    /// The body played has a dash (`keys::dodges`): the action style plays it on the jump's
    /// key, and the Keys page says so.
    pub dash: bool,
    /// The control style can be changed on the Controls page: `None` where nobody is asked
    /// (no character of the hub's is played), else why not now (in a fight, an answer is
    /// waited for, the rite bound the build), or nothing: it can.
    pub restyle: Option<Option<&'static str>>,
    /// A pad is plugged in (MODES.md 18): the Controls page has its settings, and lists its
    /// controls where it was the hands' last (`Some(true)`). `None`: no pad, nothing of one.
    pub pad: Option<bool>,
}

/// Where the menu is open: the zone played, whose character, and the journey's stages
/// (the pack's), by which the card of the ways out knows the next one's place.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    pub here: &'a str,
    pub character: Option<CharacterId>,
    pub stages: &'a [StageDef],
}

pub struct GameMenu {
    pub page: Page,
    pub travel: Travel,
    /// Its page was opened from the game (`F1`): put away, it leads back there and not to
    /// the menu's first page.
    alone: bool,
}

impl Default for GameMenu {
    fn default() -> GameMenu {
        GameMenu {
            page: Page::Main,
            travel: Travel::default(),
            alone: false,
        }
    }
}

impl GameMenu {
    /// The card of the ways out alone, as `E` at a signpost or a door opens it (CLIENT.md
    /// 4.6): `want` is the zone a door leads to. Closing it closes the menu.
    pub fn at_sign(hub: &dyn HubApi, session: SessionId, want: Option<String>) -> GameMenu {
        let mut travel = Travel::default();
        travel.open(hub, session, want, true);
        GameMenu {
            page: Page::Travel,
            travel,
            alone: false,
        }
    }

    /// The page of the keys alone, as `F1` opens it. Closing it closes the menu.
    pub fn at_controls() -> GameMenu {
        GameMenu {
            page: Page::Keys,
            alone: true,
            ..GameMenu::default()
        }
    }

    /// One frame of the menu. `ui` was begun for `self.page.name()`.
    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: Option<(&dyn HubApi, SessionId)>,
        offers: Offers,
        place: Place<'_>,
        settings: &mut Settings,
    ) -> MenuAction {
        match self.page {
            Page::Main => self.main(ui, hub, offers, place),
            Page::Travel => {
                let (action, back) = self.travel.frame(ui, offers, place);
                if back {
                    self.page = Page::Main;
                }
                action
            }
            Page::Settings => self.settings(ui, offers, settings),
            Page::Keys => self.keys(ui, offers, settings),
        }
    }
}

/// A style's name for a player ("Classic"), by the words table.
fn style_name(style: keys::Style) -> &'static str {
    find("style", style.name(), "name").unwrap_or_default()
}

/// A hairline across `r`'s middle, between the parts of a window or a card.
fn rule<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect) {
    let y = (r.y + r.h * 0.5).floor();
    ui.canvas.layer(ui::LAYER_PLATES);
    ui.canvas.rect(r.x, y, r.w, ui.scale, ui::EDGE);
    ui.canvas.layer(ui::LAYER_INK);
}

#[cfg(test)]
mod tests;
