//! What a person sees while playing when the game itself is not what they are looking at
//! (CLIENT.md 4.4, 4.5, 5): the game menu and what it opens, and the chat.

use crate::id;
use std::collections::VecDeque;

use gm_hub_proto::player::{PlayerRequest, PlayerResponse};
use gm_hub_proto::protocol::{SessionId, ZoneSummary};
use web_time::Instant;

use crate::hub::{Answer, HubApi, Pending};
use crate::keys::{self, Platform, Style};
use crate::settings::{SENSITIVITY_RANGE, Settings};
use crate::ui::{self, Canvas, Column, Field, Key, ListEvent, Rect, Ui};

mod pages;
mod title;
pub use title::*;
mod chat;
pub use chat::*;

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
    /// Close the menu and open the inventory (ITEMS.md 6).
    Inventory,
    /// Close the menu and open the equipment (EQUIPMENT.md 4).
    Equipment,
    /// Close the menu and open the page of people (PARTY.md 8).
    People,
    /// Close the menu and open the character's page (MATRIX.md 9.1).
    Character,
    /// Close the menu and open the game master's page (GM.md 4).
    #[cfg(not(target_arch = "wasm32"))]
    Gm,
    Travel(String),
    /// Say goodbye to the zone and show the characters.
    Leave,
    Quit,
    /// A setting changed: apply it now.
    Changed,
    /// A page's fullscreen, on or off (WEB.md 3.7): the browser is asked by the page.
    PageFullscreen,
}

/// What the menu may offer: a client that joined a zone directly has no hub to travel
/// through and no characters to go back to.
#[derive(Clone, Copy, Debug)]
pub struct Offers {
    pub inventory: bool,
    pub equipment: bool,
    pub people: bool,
    /// The zone made this character a game master (GM.md 1), and this client has the page.
    pub gm: bool,
    pub travel: bool,
    pub leave: bool,
    pub fullscreen: bool,
    /// In a browser: whether the page is fullscreen now, so that the menu offers the
    /// other (WEB.md 3.7). `None` natively, where fullscreen is a setting.
    pub page_fullscreen: Option<bool>,
    /// Not in a browser: its tab is closed by the browser.
    pub quit: bool,
    /// Whose keys the Keys page lists (`keys::page`): the control style of the character
    /// played, and what the hands are on.
    pub style: Style,
    pub platform: Platform,
}

pub struct GameMenu {
    pub page: Page,
    zones: Vec<ZoneSummary>,
    picked: usize,
    wait: Option<Pending<Answer>>,
    notice: String,
}

impl Default for GameMenu {
    fn default() -> GameMenu {
        GameMenu {
            page: Page::Main,
            zones: Vec::new(),
            picked: 0,
            wait: None,
            notice: String::new(),
        }
    }
}

impl GameMenu {
    /// One frame of the menu. `ui` was begun for `self.page.name()`. `here` is the zone
    /// being played, which is not somewhere to travel to.
    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: Option<(&dyn HubApi, SessionId)>,
        offers: Offers,
        here: &str,
        settings: &mut Settings,
    ) -> MenuAction {
        match self.page {
            Page::Main => self.main(ui, hub, offers),
            Page::Travel => self.travel(ui, here),
            Page::Settings => self.settings(ui, offers, settings),
            Page::Keys => self.keys(ui, offers),
        }
    }
}

#[cfg(test)]
mod tests;
