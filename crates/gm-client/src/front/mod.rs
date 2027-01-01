//! The screens between starting the client and playing (CLIENT.md 4.1 to 4.4): the title
//! and the login, creation in three steps (who are you, how do you play, your name), the
//! account's characters, entering. One state machine asks the hub and waits for its
//! answers; a command line that already named the account and the character is the same
//! machine with nobody clicking (`Auto`), so a gate that enters by command line runs what
//! a person clicks through.

use crate::id;
use gm_core::build::{Build, ContentPack};
use gm_core::vocab::{ArchetypeFrame, Mode};
use gm_hub_proto::player::{PlayerRequest, PlayerResponse};
use gm_hub_proto::protocol::{
    BodyChoice, BuildChoice, CharacterId, CharacterSummary, HubError, LocationSummary,
    MAX_CHARACTERS_PER_ACCOUNT, NameAnswer, PLACES, SessionId, ZoneSummary, ZoneTicket,
};
use gm_model::ModelId;
use gm_words::{W, say, w};
use web_time::{Duration, Instant};

use crate::hub::{Account, Answer, HubApi, Pending, RpcError};
use crate::ui::{self, Canvas, Field, Id, Ink, Key, Rect, Style, Ui};

mod words;
pub use words::*;
mod begin;
mod create;
mod login;
mod name;
mod roster;
mod session;
mod stage;
mod style;
pub use stage::Looks;

/// A zone takes a moment to put a character away after it left (its last save): an entry
/// the hub refuses as `Busy`, and a list that still shows the character in its zone, are
/// asked for again this often, this many times.
const RETRY_EVERY: Duration = Duration::from_millis(if cfg!(test) { 5 } else { 1000 });
const RETRIES: u32 = 20;
/// The same for a character this client has not just left: a window closed a moment ago
/// lets go of it within these. Whoever still has it then is playing it (CLIENT.md 4.2).
const RETRIES_ELSEWHERE: u32 = 2;

/// A name is asked about this long after its last letter was typed (leads/ui.md 3.3).
const NAME_PAUSE: Duration = Duration::from_millis(if cfg!(test) { 0 } else { 400 });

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

/// A step of creation (START.md 3): what a newcomer can judge, in the order asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreateStep {
    Body,
    Style,
    Name,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Login,
    Characters,
    /// A new character: one state, three steps; what was chosen is kept between them.
    Create(CreateStep),
    /// Where to begin: asked only when the hub runs more than one place to begin in
    /// (CLIENT.md 4.2, HUB.md 3.12).
    Begin,
    Entering,
}

impl Screen {
    /// The backdrop's camera behind it (`gm_camera`'s `name`, BUILDING.md "The title
    /// scene"): the title's road; and the views of the stage a shown body stands on, one for
    /// each place the screens draw it in.
    pub fn view(self) -> &'static str {
        match self {
            Screen::Login => "title",
            Screen::Create(CreateStep::Style) => "creation_style",
            Screen::Create(CreateStep::Name) => "creation_name",
            Screen::Characters | Screen::Create(_) | Screen::Begin | Screen::Entering => "creation",
        }
    }

    /// The name a UI script waits for (CLIENT.md 9).
    pub fn name(self) -> &'static str {
        match self {
            Screen::Login => "login",
            Screen::Characters => "characters",
            Screen::Create(CreateStep::Body) => "create body",
            Screen::Create(CreateStep::Style) => "create style",
            Screen::Create(CreateStep::Name) => "create name",
            Screen::Begin => "begin",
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
    /// Play it here: whoever plays it in another window is sent away first.
    PlayHere,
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

/// What is known of the name being typed: the hub's word on it, and the question that is
/// on its way.
#[derive(Default)]
struct NameCheck {
    /// The name as it stood last frame, and when it last changed.
    seen: String,
    changed: Option<Instant>,
    /// The name the hub answered about, and its answer.
    answered: Option<(String, NameAnswer)>,
    /// The name being asked about.
    asking: Option<(String, Pending<Answer>)>,
    /// A name the hub would not be asked about again (it was busy, or did not answer).
    unasked: String,
    /// The name Enter was pressed on while the hub was still asked about it: Begin, once it
    /// has answered.
    entered: Option<String>,
    full: bool,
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
    // The login form: which tab (0 log in, 1 a new account), and what was typed.
    email: String,
    password: String,
    again: String,
    tab: usize,
    /// The passwords are shown as typed (a long one cannot be typed blind twice).
    show: bool,
    // The account's characters and the one picked.
    characters: Vec<CharacterSummary>,
    picked: usize,
    /// The character to pick once the list is here: the one played last.
    prefer: String,
    /// This client itself has just left a zone, which may still be saving.
    left: bool,
    /// The other window was asked to let go: what is waited for is that.
    taking_over: bool,
    /// The character no zone let go of when Play was pressed: another window or device is
    /// playing it (CLIENT.md 4.2), and the button plays it here instead.
    elsewhere: Option<CharacterId>,
    content: Option<ContentPack>,
    /// When the content was last asked for: it is asked again while it is missing.
    content_asked: Option<Instant>,
    // The new character: the body picked (an index into the content's bodies), the style
    // picked (`None`: the body's own suggestion), its name.
    body: usize,
    style: Option<Mode>,
    /// What of the body's start was asked about, on a card with no room to say what each
    /// thing does (a phone's): `create.about.<weapon|off|skill>`.
    about: Option<&'static str>,
    name: String,
    check: NameCheck,
    /// The body on the stage (CLIENT.md 4.3): the picked body's suggested build in the
    /// picked style, what it starts with in its hands, and what both were made for.
    draft: Option<Build>,
    wears: [String; PLACES],
    dressed: Option<(usize, Mode)>,
    /// Fingers were seen (WEB.md 3.5): Classic is offered first.
    touch: bool,
    /// The zone being entered, for the screen that says so.
    entering: String,
    /// Play was pressed: the hub's zones are asked for, and the way in waits for them
    /// (`play`).
    zones_asked: Option<(CharacterId, Pending<Answer>)>,
    /// The places the character may begin in, when the hub runs several, and the one
    /// picked.
    begin: Option<begin::Begin>,
}

/// What the stage draws (CLIENT.md 4.2): the build, the model worn and the templates
/// worn in the places.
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
            tab: 0,
            show: false,
            characters: Vec::new(),
            picked: 0,
            prefer,
            left: false,
            taking_over: false,
            elsewhere: None,
            content: None,
            content_asked: None,
            body: 0,
            style: None,
            about: None,
            name: String::new(),
            check: NameCheck::default(),
            draft: None,
            wears: Default::default(),
            dressed: None,
            touch: false,
            entering: String::new(),
            zones_asked: None,
            begin: None,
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
    pub fn frame<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, looks: Looks<'_>) -> [Action; 2] {
        let answered = self.poll();
        self.touch = ui.touch;
        // Nobody is clicking: say what is being waited for and draw no form.
        if self.auto.is_some() && self.screen != Screen::Entering {
            let words = if self.busy.is_empty() {
                w(W::UiLoginConnecting)
            } else {
                self.busy
            };
            said(ui, words);
            return [answered, Action::None];
        }
        let clicked = match self.screen {
            Screen::Login => self.login(ui),
            Screen::Characters => self.characters(ui, looks),
            Screen::Create(CreateStep::Body) => self.create_body(ui, looks),
            Screen::Create(CreateStep::Style) => self.create_style(ui, looks),
            Screen::Create(CreateStep::Name) => self.create_name(ui, looks),
            Screen::Begin => self.begin_screen(ui),
            Screen::Entering => self.entering(ui),
        };
        [answered, clicked]
    }

    /// The hub's content pack, once it came: what a build's body index names (BODIES.md 3.1).
    pub fn pack(&self) -> Option<&ContentPack> {
        self.content.as_ref()
    }

    /// The build the stage shows this frame (CLIENT.md 4.2), for the body the app draws
    /// into it: a character's, with the model and the things it wears, or the body being
    /// made, with what it will arrive holding.
    pub fn shown(&self) -> Option<Doll<'_>> {
        match self.screen {
            Screen::Characters => self
                .characters
                .get(self.picked)
                .map(|c| (&c.build, c.model, Some(&c.worn))),
            Screen::Create(_) => self.draft.as_ref().map(|b| (b, None, Some(&self.wears))),
            _ => None,
        }
    }

    pub fn hands(&self, looks: Looks<'_>) -> [&str; 2] {
        let Some((build, _, Some(worn))) = self.shown() else {
            return ["", ""];
        };
        let off = looks.left_beside(self.pack(), build.mode, &worn[0], &worn[1]);
        [&worn[0], off]
    }

    /// A person is waiting for an answer: the buttons that would ask another are off.
    /// The list being asked for again behind the screen is nothing a person waits for: a
    /// button that went grey for the length of it would swallow the click that met it.
    fn waiting(&self) -> bool {
        let behind = match &self.wait {
            Some((Step::Characters, _)) => {
                matches!(self.retry, Some((_, Step::Characters, _, _)))
            }
            // The bodies are fetched behind the characters' screen as well.
            Some((Step::Content, _)) => true,
            _ => false,
        };
        (self.wait.is_some() && !behind)
            || matches!(self.retry, Some((_, Step::Enter, _, _)))
            || self.zones_asked.is_some()
    }

    /// Why a button that asks the hub is off just now, if it is.
    fn busy_reason(&self) -> Option<&'static str> {
        self.waiting().then_some(if self.busy.is_empty() {
            w(W::UiLoginAsking)
        } else {
            self.busy
        })
    }

    /// The line under a screen's fields: what is being asked, else the last refusal, as
    /// a sentence in `r` (CLIENT.md 4.1: never a toast). Drawn after the screen's buttons
    /// were handled, so that it is never a frame late. Returns its height.
    fn notice_line<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect) -> f32 {
        if self.waiting() && !self.busy.is_empty() {
            stage::para(ui, Style::Text, Ink::Dim, r, self.busy)
        } else if !self.notice.is_empty() {
            stage::para(ui, Style::Text, Ink::Bad, r, &self.notice)
        } else {
            0.0
        }
    }

    /// The control style a new character would play in: the one picked, else the body's
    /// own suggestion; on a touch device Classic, which fingers can play (START.md 4).
    fn style_now(&self) -> Mode {
        let suggested = || {
            self.content
                .as_ref()
                .and_then(|p| p.bodies.get(self.body))
                .map_or(Mode::Action, |b| b.mode)
        };
        match self.style {
            Some(mode) => mode,
            None if self.touch => Mode::Rpg,
            None => suggested(),
        }
    }

    fn entering<C: Canvas>(&mut self, ui: &mut Ui<'_, C>) -> Action {
        let s = ui.scale;
        // Where to, once the hub has said: a new character is on its way before that.
        let words = if self.entering.is_empty() {
            w(W::UiLoginWayIn).to_string()
        } else {
            let (_, the) = crate::words::place(&self.entering);
            say(W::UiLoginEntering, &[("the", the.into())])
        };
        let cancel = w(W::UiLoginCancel);
        let wide = (ui.measure(Style::Head, &words) + 32.0 * s).max(200.0 * s);
        let high = ui.line_of(Style::Head) + ui.button_height() + 30.0 * s;
        let inner = ui.plate(Rect::centred(ui.size(), wide, high));
        stage::centred(ui, Style::Head, Ink::Bone, inner, &words);
        let bw = ui.measure(Style::Text, cancel) + 24.0 * s;
        let at = Rect::new(
            (inner.x + (inner.w - bw) * 0.5).round(),
            inner.y + inner.h - ui.button_height(),
            bw,
            ui.button_height(),
        );
        if ui.button(id!("front.cancel"), at, cancel) || ui.key(Key::Escape) {
            // Whoever cancels is a person: from here they choose.
            self.auto = None;
            self.back_to_characters("");
            return Action::CancelEntering;
        }
        Action::None
    }
}

/// One line on a plate in the middle of the frame: what is being waited for.
fn said<C: Canvas>(ui: &mut Ui<'_, C>, words: &str) {
    let s = ui.scale;
    let wide = (ui.measure(Style::Text, words) + 32.0 * s).max(200.0 * s);
    let inner = ui.plate(Rect::centred(
        ui.size(),
        wide,
        ui.line_of(Style::Text) + 18.0 * s,
    ));
    stage::centred(ui, Style::Text, Ink::Dim, inner, words);
}

#[cfg(test)]
mod tests;
