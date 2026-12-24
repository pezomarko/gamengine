//! The screens between starting the client and playing (CLIENT.md 4.1 to 4.3): log in, pick
//! or make a character, enter. One state machine asks the hub and waits for its answers; a
//! command line that already named the account and the character is the same machine with
//! nobody clicking (`Auto`), so a gate that enters by command line runs what a person
//! clicks through.

use crate::id;
use gm_core::build::{Build, ContentPack};
use gm_core::tick::TickRate;
use gm_core::vocab::ArchetypeFrame;
use gm_hub_proto::player::{PlayerRequest, PlayerResponse};
use gm_hub_proto::protocol::{
    BuildChoice, CharacterId, CharacterSummary, HubError, LocationSummary,
    MAX_CHARACTERS_PER_ACCOUNT, PLACES, SessionId, ZoneTicket,
};
use gm_model::ModelId;
use web_time::{Duration, Instant};

use crate::character::{creation_editor, editor_height, panel_width, verdict};
use crate::hub::{Account, Answer, HubApi, Pending, RpcError};
use crate::showcase::{self, Shown};
use crate::ui::{self, Canvas, Column, Field, Key, Rect, Ui};
use gm_core::matrix::Attributes;
use gm_core::vocab::Mode;
use gm_hub_proto::protocol::BodyChoice;

mod words;
pub use words::*;
mod create;
mod login;
mod roster;
mod session;

/// A zone takes a moment to put a character away after it left (its last save): an entry
/// the hub refuses as `Busy`, and a list that still shows the character in its zone, are
/// asked for again this often, this many times.
const RETRY_EVERY: Duration = Duration::from_millis(if cfg!(test) { 5 } else { 1000 });
const RETRIES: u32 = 20;

/// The widest panel of these screens, in units (pixels at scale 1).
pub const PANEL_UNITS: f32 = 340.0;

/// What the command line (or the page) already said: the screens are skipped as far as it
/// reaches.
#[derive(Clone, Debug, Default)]
pub struct Auto {
    pub email: String,
    pub password: String,
    pub register: bool,
    /// Empty: stop at the characters and let a person choose.
    pub character: String,
    /// The archetype of a character that does not exist yet.
    pub preset: Option<String>,
    /// Empty: where the character was, else the hub's start zone.
    pub zone: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Login,
    Characters,
    NewCharacter,
    /// The new character's points, elements and spells (BODIES.md 3.5), after its body.
    NewBuild,
    Entering,
}

impl Screen {
    /// The backdrop's camera behind it (`gm_camera`'s `name`): `creation` looks at the
    /// stage a shown body stands on.
    pub fn view(self) -> &'static str {
        match self {
            Screen::Login => "title",
            Screen::Characters | Screen::NewCharacter | Screen::NewBuild | Screen::Entering => {
                "creation"
            }
        }
    }

    /// The name a UI script waits for (CLIENT.md 9).
    pub fn name(self) -> &'static str {
        match self {
            Screen::Login => "login",
            Screen::Characters => "characters",
            Screen::NewCharacter => "new character",
            Screen::NewBuild => "new build",
            Screen::Entering => "entering",
        }
    }
}

/// The request the machine is waiting on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Register,
    Login,
    Characters,
    Content,
    Create,
    Enter,
}

/// What the app must do after a frame of the screens.
#[derive(Debug, PartialEq)]
pub enum Action {
    None,
    /// The hub gave a ticket: connect to the zone as this character.
    Enter {
        ticket: Box<ZoneTicket>,
        name: String,
    },
    /// The session began or ended.
    Session(Option<Account>),
    /// The person gave up waiting for a zone: hang up on it.
    CancelEntering,
    Quit,
    /// On autopilot a refusal ends the program, as it always did.
    Failed(String),
}

pub struct Front {
    hub: Box<dyn HubApi>,
    pub screen: Screen,
    pub account: Option<Account>,
    auto: Option<Auto>,
    wait: Option<(Step, Pending<Answer>)>,
    /// A request to make again in a moment: when, which, how many more times after it.
    retry: Option<(Instant, Step, PlayerRequest, u32)>,
    /// What the screen says under its fields: the last refusal, in words.
    notice: String,
    /// What it says instead while the hub is being asked something a person waits for.
    busy: &'static str,
    // The login form.
    email: String,
    password: String,
    again: String,
    registering: bool,
    /// The passwords are shown as typed (a long one cannot be typed blind twice).
    show: bool,
    // The account's characters and the one picked.
    characters: Vec<CharacterSummary>,
    picked: usize,
    /// The character to pick once the list is here: the one played last.
    prefer: String,
    content: Option<ContentPack>,
    /// What each preset is, in the content's order.
    blurbs: Vec<String>,
    /// When the content was last asked for: it is asked again while it is missing.
    content_asked: Option<Instant>,
    // The new character's form: its name, the body picked (an index into the
    // content's bodies) and the build drafted on it (BODIES.md 3.5).
    name: String,
    archetype: usize,
    draft: Option<Build>,
    /// The kit's row picked in the selector, whose words are read (CLIENT.md 4.2).
    ability_at: usize,
    /// The zone being entered, for the screen that says so.
    entering: String,
}

/// What the selector draws (CLIENT.md 4.2): the build, the model worn and the templates
/// worn in the three places (`None` for an archetype: nothing yet).
pub type Doll<'a> = (&'a Build, Option<ModelId>, Option<&'a [String; PLACES]>);

impl Front {
    /// The screens on `hub`. `email` fills the login form (the last one used); with `auto`
    /// the steps it names are taken at once.
    pub fn new(hub: Box<dyn HubApi>, email: String, prefer: String, auto: Option<Auto>) -> Front {
        let mut front = Front {
            hub,
            screen: Screen::Login,
            account: None,
            auto: None,
            wait: None,
            retry: None,
            notice: String::new(),
            busy: "",
            email,
            password: String::new(),
            again: String::new(),
            registering: false,
            show: false,
            characters: Vec::new(),
            picked: 0,
            prefer,
            content: None,
            blurbs: Vec::new(),
            content_asked: None,
            name: String::new(),
            archetype: 0,
            draft: None,
            ability_at: 0,
            entering: String::new(),
        };
        if let Some(auto) = auto {
            front.email = auto.email.clone();
            front.password = auto.password.clone();
            let step = if auto.register {
                Step::Register
            } else {
                Step::Login
            };
            front.auto = Some(auto);
            front.sign_in(step);
        }
        front
    }

    /// Whether nobody is clicking: the command line named the steps.
    pub fn on_autopilot(&self) -> bool {
        self.auto.is_some()
    }

    /// The character picked, by name.
    #[cfg(test)]
    fn picked_name(&self) -> Option<&str> {
        self.characters.get(self.picked).map(|c| c.name.as_str())
    }

    /// One frame: the hub's answer if it came, then the screen (drawn in every frame: a
    /// click that falls into the frame of an answer is not lost). `ui` was begun for
    /// `self.screen.name()`. What the answer asks of the app, then what the screen does.
    pub fn frame<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> [Action; 2] {
        let answered = self.poll();
        // Nobody is clicking: say what is being waited for and draw no form.
        if self.auto.is_some() && self.screen != Screen::Entering {
            let s = ui.scale;
            let panel = Rect::centred(ui.size(), 200.0 * s, ui.panel_height(ui.line(), true));
            let inner = ui.panel(panel, "gamengine");
            ui.label(inner.x, inner.y, 0.0, ui::FAINT, self.busy);
            return [answered, Action::None];
        }
        let clicked = match self.screen {
            Screen::Login => self.login(ui),
            Screen::Characters => self.characters(ui),
            Screen::NewCharacter => self.new_character(ui),
            Screen::NewBuild => self.new_build(ui),
            Screen::Entering => self.entering(ui),
        };
        [answered, clicked]
    }

    /// The hub's content pack, once it came: what a build's body index names (BODIES.md 3.1).
    pub fn pack(&self) -> Option<&ContentPack> {
        self.content.as_ref()
    }

    /// The build the selector shows this frame (CLIENT.md 4.2), for the body the app
    /// draws into it: a character's, with the model it wears, or an archetype's.
    pub fn shown(&self) -> Option<Doll<'_>> {
        match self.screen {
            Screen::Characters => self
                .characters
                .get(self.picked)
                .map(|c| (&c.build, c.model, Some(&c.worn))),
            Screen::NewCharacter | Screen::NewBuild => self.draft.as_ref().map(|b| (b, None, None)),
            _ => None,
        }
    }

    /// A person is waiting for an answer: the buttons that would ask another are off.
    /// The list being asked for again behind the screen is nothing a person waits for: a
    /// button that went grey for the length of it would swallow the click that met it.
    fn waiting(&self) -> bool {
        let behind = match &self.wait {
            Some((Step::Characters, _)) => {
                matches!(self.retry, Some((_, Step::Characters, _, _)))
            }
            // The archetypes are fetched behind the characters' screen as well.
            Some((Step::Content, _)) => true,
            _ => false,
        };
        (self.wait.is_some() && !behind) || matches!(self.retry, Some((_, Step::Enter, _, _)))
    }

    /// The line under a screen's fields: what is being asked, else the last refusal.
    /// Drawn after the screen's buttons were handled, so that it is never a frame late.
    fn notice_line<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect) {
        if self.waiting() && !self.busy.is_empty() {
            ui.paragraph(r, ui::FAINT, self.busy);
        } else if !self.notice.is_empty() {
            ui.paragraph(r, ui::WARN, &self.notice);
        }
    }

    fn entering<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> Action {
        let s = ui.scale;
        let gap = 6.0 * s;
        let inner = ui.line() + gap + ui.button_height();
        let panel = Rect::centred(ui.size(), 200.0 * s, ui.panel_height(inner, true));
        let inner = ui.panel(panel, &format!("entering {}", self.entering));
        let mut col = Column::new(inner, gap);
        let line = col.take(ui.line());
        ui.label(line.x, line.y, line.w, ui::FAINT, "waiting for the zone");
        let row = ui.buttons(col.take(ui.button_height()), &["Cancel"]);
        if ui.button(id!("front.cancel"), row[0], "Cancel") || ui.key(Key::Escape) {
            // Whoever cancels is a person: from here they choose.
            self.auto = None;
            self.back_to_characters("");
            return Action::CancelEntering;
        }
        Action::None
    }
}

#[cfg(test)]
mod tests;
