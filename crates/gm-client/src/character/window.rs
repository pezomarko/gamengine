//! My character (CLIENT.md 4.5, START.md 7.3): one window of four tabs, opened on its tab
//! by the character's, the gear's and the skills' keys. The build's own tab is where an
//! unbound character changes its points, its elements and its control style, live
//! (`link.rs`); the others read what it wears, what its bar holds and how far its journey
//! has come. Nothing here decides anything: the numbers are `gm-core`'s through
//! `describe`, the state is the zone's.

use gm_core::build::{Build, ContentPack, Worn};
use gm_core::tick::TickRate;
use gm_hub_proto::protocol::ItemSummary;
use gm_net::control::Journey;
use gm_words::{W, say, w};
use web_time::Instant;

use super::link::{BuildLink, Choice};
use super::skills::SkillCell;
use crate::bag::{Hands, ItemLooks};
use crate::id;
use crate::ui::{Canvas, Ink, Rect, Style, Ui};

/// The window, in dots (mockups 10 to 13): it fills a 640 by 360 frame.
pub const WIDE: f32 = 620.0;
pub const HIGH: f32 = 352.0;
/// The room kept between the window and the inventory docked beside it.
const BESIDE: f32 = 10.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    /// The build: points, elements, control style.
    #[default]
    Me,
    Gear,
    Skills,
    Journey,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Me, Tab::Gear, Tab::Skills, Tab::Journey];

    /// The tab's key in its id (`sheet.tab.<key>`).
    const fn key(self) -> &'static str {
        match self {
            Tab::Me => "me",
            Tab::Gear => "gear",
            Tab::Skills => "skills",
            Tab::Journey => "journey",
        }
    }

    fn words(self) -> &'static str {
        w(match self {
            Tab::Me => W::UiMeTabBuild,
            Tab::Gear => W::UiMeTabGear,
            Tab::Skills => W::UiMeTabSkills,
            Tab::Journey => W::UiMeTabJourney,
        })
    }
}

/// What the Gear tab knows of what is carried and worn: the inventory's own list (the
/// hub's word), and whether a change may be asked now.
#[derive(Clone, Copy, Default)]
pub struct GearFacts<'a> {
    /// `None`: the hub has not said, or there is none to ask.
    pub items: Option<&'a [ItemSummary]>,
    /// Something is asked of the hub and not answered yet.
    pub asking: bool,
    /// Why nothing may be put on or taken off now; `None`: it may.
    pub held: Option<&'a str>,
    /// The things a wear or a take-off of which is on its way to the zone: their ids,
    /// and what is said of each meanwhile (`Wearing...`).
    pub busy: &'a [(i64, &'static str)],
    /// What is on its way into a place, shown there before the zone has answered: the
    /// place's code and the thing's id.
    pub coming: &'a [(u8, i64)],
    /// What the inventory last said (an answer, a refusal), and whether it is a refusal.
    pub said: Option<(&'a str, bool)>,
    pub looks: ItemLooks<'a>,
    /// There is an inventory to open (a hub's character).
    pub inventory: bool,
}

/// What the window is shown each frame.
pub struct SheetView<'a> {
    /// The zone's pack: the build's arithmetic is done on it, as the zone does it.
    pub pack: &'a ContentPack,
    /// The pack abilities are described from, and its rate (`describe::RATE` with the
    /// hub's; the zone's own where there is no hub's).
    pub described: (&'a ContentPack, TickRate),
    pub name: &'a str,
    /// The build the zone's body wears, and what its worn things bring.
    pub build: &'a Build,
    pub worn: &'a Worn,
    /// Where the character stands on its journey; `None`: the zone has not said.
    pub journey: Option<&'a Journey>,
    /// The own hand has landed a blow here (the journey's first stage is that).
    pub struck: bool,
    pub alive: bool,
    /// A zone where a change is a costume for the visit (a team zone: the Arena).
    pub costume: bool,
    /// The control style played now and what the hands are on.
    pub hands: Hands,
    pub cells: &'a [SkillCell],
    pub gear: GearFacts<'a>,
    /// The zone this is, by its key, and the stage the waypoint leads to with how far it
    /// is, in units, when the HUD knows.
    pub zone: &'a str,
    pub goal: Option<(&'a str, f32)>,
    /// The HUD can lead to a stage ("Show the way").
    pub ways: bool,
    /// The left edge of the inventory's window when it is up: this window stands beside
    /// it where the frame is wide enough, and under it where not.
    pub dock: Option<f32>,
    pub now: Instant,
}

impl SheetView<'_> {
    pub(super) fn bound(&self) -> bool {
        self.journey.is_some_and(|j| j.bound)
    }

    /// The body's name, as the table has it.
    pub(super) fn body_name(&self) -> &str {
        self.build.body_def(self.pack).map_or("", |body| {
            gm_words::find("body", &body.key, "name").unwrap_or(body.name.as_str())
        })
    }
}

/// What the Gear tab asks of the inventory (the hub's requests are the inventory's).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GearEvents {
    /// A drag let go on a place: the place's code, and where the thing came from.
    pub dropped_on: Vec<(u8, Option<(String, i64)>)>,
    /// Take this worn thing off.
    pub take_off: Option<i64>,
    /// Show or hide the inventory's window.
    pub want_inventory: bool,
    /// The Gear tab is what is shown.
    pub shown: bool,
}

/// What the window asked for in a frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum SheetAction {
    #[default]
    None,
    Close,
    /// Lead the waypoint to this stage (its key).
    ShowWay(String),
    /// Press this action's key for the player (the journey map's).
    Open(crate::keys::Action),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SheetOut {
    pub action: SheetAction,
    pub gear: GearEvents,
}

/// The window's own memory: the tab, and what is picked on each.
#[derive(Default)]
pub struct MyCharacter {
    pub tab: Tab,
    /// The element whose words the Build tab shows (the last one pointed at).
    pub(super) element: Option<gm_core::matrix::Element>,
    /// The picked row of the Skills tab, of the Gear tab's places and of the stages.
    pub(super) skill: usize,
    pub(super) place: usize,
    pub(super) stage: Option<usize>,
}

impl MyCharacter {
    pub fn on(tab: Tab) -> MyCharacter {
        MyCharacter {
            tab,
            ..MyCharacter::default()
        }
    }

    /// The name a UI script waits for (CLIENT.md 9).
    pub fn name(&self) -> &'static str {
        "character"
    }

    /// Where the window stands: in the middle of the frame, or of what the inventory's
    /// window leaves of it when that is enough; and what of it is in sight (under the
    /// inventory's window it is cut: a frame of 640 dots has room for one of them).
    fn place<C: Canvas>(ui: &Ui<'_, C>, dock: Option<f32>) -> (Rect, Option<Rect>) {
        let s = ui.scale;
        let (fw, fh) = ui.size();
        let (w, h) = (WIDE * s, (HIGH * s).min(fh));
        let y = ((fh - h) * 0.5).round();
        let room = dock.map_or(fw, |x| x - BESIDE * s);
        if room >= w {
            return (Rect::new(((room - w) * 0.5).round(), y, w, h), None);
        }
        // (Cut at the inventory's very edge: its window lies on this one, with nothing
        // of the world between them.)
        let rect = Rect::new(((fw - w) * 0.5).round().max(0.0), y, w, h);
        (
            rect,
            Some(Rect::new(0.0, 0.0, dock.unwrap_or(fw).max(0.0), fh)),
        )
    }

    /// One frame. `ui` was fitted to the window (`Ui::fit_window(WIDE, HIGH)`) by whoever
    /// began it.
    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        v: &SheetView<'_>,
        link: &mut BuildLink,
    ) -> SheetOut {
        link.tick(v.now);
        let (rect, sight) = MyCharacter::place(ui, v.dock);
        let mut out = SheetOut::default();
        match sight {
            Some(sight) => ui.clipped(sight, |ui| out = self.window(ui, rect, v, link)),
            None => out = self.window(ui, rect, v, link),
        }
        out
    }

    fn window<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        rect: Rect,
        v: &SheetView<'_>,
        link: &mut BuildLink,
    ) -> SheetOut {
        let tabs = Tab::ALL.map(|t| (t.key(), t.words()));
        let mut at = Tab::ALL.iter().position(|t| *t == self.tab).unwrap_or(0);
        let id = id!("sheet");
        let title = say(W::UiMeTitle, &[("name", v.name.into())]);
        let win = ui.window(&id, rect, (Style::Head, &title), &tabs, &mut at);
        self.tab = Tab::ALL[at];
        self.subtitle(ui, rect, &title, &tabs, v, link);
        let mut out = SheetOut::default();
        match self.tab {
            Tab::Me => self.me(ui, win.inner, v, link),
            Tab::Gear => out.gear = self.gear(ui, win.inner, v),
            Tab::Skills => self.skills(ui, win.inner, v),
            Tab::Journey => out.action = self.journey(ui, win.inner, v),
        }
        if win.closed {
            out.action = SheetAction::Close;
        }
        out
    }

    /// Who this is, in the bar between the tabs and the close button: the body, the
    /// control style and whether the build is bound (`ui.me.subtitle`); the body and the
    /// binding alone, or nothing, where the bar has no room.
    fn subtitle<C: Canvas>(
        &self,
        ui: &mut Ui<'_, C>,
        rect: Rect,
        title: &str,
        tabs: &[(&str, &str)],
        v: &SheetView<'_>,
        link: &BuildLink,
    ) {
        let s = ui.scale;
        // The bar's own measures (`Ui::window`): three dots of frame, the title ten in,
        // the tabs twelve after it, the close button twenty-two wide three from the end.
        let (tabs_w, _) = ui.dry_run(|ui| {
            let far = Rect::new(0.0, 0.0, 4096.0 * s, 20.0 * s);
            ui.tabs(&id!("sheet.measure"), far, tabs, &mut 0);
        });
        let left = rect.x + 13.0 * s + ui.measure(Style::Head, title) + 12.0 * s + tabs_w;
        let right = rect.x + rect.w - 3.0 * s - 3.0 * s - 22.0 * s - 8.0 * s;
        let binding = w(match v.bound() {
            true => W::BindingBound,
            false => W::BindingUnbound,
        });
        let style = style_name(link.shown(v.build).mode);
        let whole = say(
            W::UiMeSubtitle,
            &[
                ("body", v.body_name().into()),
                ("style", style.into()),
                ("binding", binding.into()),
            ],
        );
        let said = [whole.as_str(), binding]
            .into_iter()
            .find(|text| ui.measure(Style::Small, text) <= right - left - 8.0 * s);
        if let Some(said) = said {
            let x = right - ui.measure(Style::Small, said);
            let y = rect.y + 3.0 * s + ((28.0 * s - ui.line_of(Style::Small)) * 0.5).round();
            ui.text(Style::Small, Ink::Dim, x, y, said);
        }
    }
}

/// A control style by the table's name for it (`First Person`).
pub(super) fn style_name(style: gm_core::vocab::Mode) -> &'static str {
    use gm_core::vocab::Mode;
    w(match style {
        Mode::Action => W::StyleActionName,
        Mode::Rpg => W::StyleRpgName,
        Mode::Fps => W::StyleFpsName,
    })
}

/// The choice the page shows, and the build it is (the zone's own code makes it).
pub(super) fn shown(v: &SheetView<'_>, link: &BuildLink) -> (Choice, Build) {
    let choice = link.shown(v.build);
    (choice, choice.build(v.pack, v.build))
}
