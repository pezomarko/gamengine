//! The practice ground's rack in the app (START.md 3.3, CLIENT.md 4.5.3): where the racks of a
//! map are, `E` at one, what the zone answers, and what is said when a thing is lent and when
//! the practice is over.
//!
//! The asks, one at a time and each answered: `Look` (what hangs there: the window opens on the
//! answer), `Take` (the window closes on it, and the hands and the bar are the thing's), then
//! `Form(true)` where the weapon wakes a signature, so that the bar has every move of it;
//! `End` to put it back. The practice of the zone goes on without a thing in hand (every cell
//! open, and a fight that proves nothing): nobody would see that, so the client ends it the
//! moment nothing is lent.

use super::*;
use crate::notice::Tone;
use crate::rack::{Rack, RackAction, View, lent, lent_name, take};
use gm_net::control::{Look, PracticeAsk, PracticeState, RackThing};
use gm_words::{W, say};

/// The practice of the own body, as the zone last told it.
#[derive(Debug, Default)]
pub(crate) struct Practice {
    /// `None`: it does not practise.
    pub state: Option<PracticeState>,
    /// It was asked what hangs on the rack: the answer opens the window.
    looks: bool,
    /// What was asked for off the rack, until the answer.
    asked: Option<RackThing>,
    /// It was asked to end.
    ends: bool,
}

/// Where the own body is as the zone's word comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// Alive, inside a practice ground.
    Inside,
    /// Alive, outside every one.
    Outside,
    /// Dead, or not in the world.
    Nowhere,
}

/// What the client does about a state the zone told.
#[derive(Clone, Debug, Default, PartialEq)]
struct After {
    /// The rack's window goes, and this is said: a row of the table about a thing.
    say: Option<(W, String)>,
    /// And this is asked of the zone.
    ask: Option<PracticeAsk>,
}

impl Practice {
    /// Something of a rack is in a hand.
    pub(crate) fn lent(&self) -> bool {
        self.state.as_ref().is_some_and(lent)
    }

    /// The hands change by the rack's doing, and `told` says so: something is asked of it, or
    /// lent. (The kit comes before the word of the practice, at its end too.)
    pub(super) fn speaks(&self) -> bool {
        self.asked.is_some() || self.state.is_some()
    }

    /// The zone told the state: it is kept, and what is to be said and asked about it.
    fn told(&mut self, state: Option<PracticeState>, stands: Stands) -> After {
        let (asked, ends) = (self.asked.take(), std::mem::take(&mut self.ends));
        let was = self.state.as_ref().and_then(lent_name);
        let is = state.as_ref().and_then(lent_name);
        let practises = state.is_some();
        let formless = state.as_ref().is_some_and(|s| s.form.is_none());
        self.state = state;
        match (asked, was, is) {
            // Lent: the signature it would wake at the rite goes on the bar with the rest.
            (Some(thing), _, Some(_)) => After {
                say: Some((W::PracticeTook, crate::words::item_name(&thing.template))),
                ask: (formless && thing.brings.signature.is_some())
                    .then_some(PracticeAsk::Form(true)),
            },
            (_, Some(_), Some(_)) => After::default(),
            (_, was, is) => After {
                say: was.filter(|_| is.is_none()).map(|item| {
                    let row = match (ends, practises, stands) {
                        (true, ..) => W::PracticeBack,
                        (_, true, _) => W::PracticeRestyled,
                        (_, _, Stands::Outside) => W::PracticeLeft,
                        _ => W::PracticeOver,
                    };
                    (row, item)
                }),
                // Nothing in hand, and every cell open: nobody asked for that.
                ask: (practises && !self.lent()).then_some(PracticeAsk::End),
            },
        }
    }
}

/// The weapon racks of a map: everything that is one to whoever sees it
/// (`control::is_rack`), as the zone finds them; and its practice grounds.
pub(super) fn racks_of(bsp: &Bsp) -> Racks {
    let is = |e: &&gm_bsp::Entity| gm_net::control::is_rack(e.classname(), e.get("model"));
    Racks {
        racks: bsp
            .entities
            .iter()
            .filter(is)
            .filter_map(|e| e.origin())
            .collect(),
        grounds: bsp.areas().into_iter().filter(|a| a.practice).collect(),
    }
}

/// The racks of a map and its practice grounds.
#[derive(Debug, Default)]
pub(super) struct Racks {
    racks: Vec<Vec3>,
    grounds: Vec<gm_bsp::Area>,
}

impl Racks {
    fn ground(&self, at: Vec3) -> bool {
        self.grounds.iter().any(|a| a.contains(at))
    }
}

/// How much nearer than the zone's own reach the prompt stands, in units: a runner's step while
/// the ask is on its way (a tenth of a second), so that whoever is offered the rack is still in
/// its reach when the zone reads the ask.
const TO_SPARE: f32 = 32.0;

/// A body whose feet are at `feet` is offered the rack at `rack`.
fn offered(rack: Vec3, feet: Vec3) -> bool {
    use gm_net::control::{STALL_REACH, stall_in_reach};
    stall_in_reach(rack.into(), feet.into())
        && (rack - feet).truncate().length() <= STALL_REACH - TO_SPARE
}

impl App {
    fn own_at(&self) -> Option<Vec3> {
        let c = self.online.as_ref()?.client.as_ref()?;
        c.own_alive.then_some(c.mover.mv.origin)
    }

    /// The body stands at a rack that lends, by the zone's own rule with a step to spare: in
    /// its reach, inside a practice ground (a rack elsewhere is furniture).
    pub(super) fn rack_in_reach(&self) -> bool {
        self.own_at().is_some_and(|at| {
            let feet = at + Vec3::Z * Hull::Player.mins().z;
            self.racks.ground(at) && self.racks.racks.iter().any(|rack| offered(*rack, feet))
        })
    }

    /// How far the nearest rack that lends is, for its lesson; `None` outside a practice
    /// ground.
    pub(super) fn rack_near(&self) -> Option<f32> {
        let at = self.own_at().filter(|at| self.racks.ground(*at))?;
        let far = |rack: &Vec3| (*rack - at).truncate().length();
        self.racks.racks.iter().map(far).min_by(f32::total_cmp)
    }

    /// `E` at a rack: what hangs there. The window opens with the answer.
    pub(super) fn look_at_rack(&mut self) {
        if let Some(o) = &mut self.online {
            o.practice.looks = true;
        }
        self.ask_practice(PracticeAsk::Look);
    }

    fn ask_practice(&mut self, ask: PracticeAsk) {
        if let Some(o) = &mut self.online {
            o.net.send_control(FromClient::Practice(ask));
        }
    }

    pub(super) fn rack_act(&mut self, action: RackAction) {
        match action {
            RackAction::None => {}
            RackAction::Close => self.screens.rack = None,
            RackAction::Take(thing) => {
                let Some(o) = &mut self.online else { return };
                let ask = take(o.practice.state.as_ref(), &thing);
                o.practice.asked = Some(thing);
                self.ask_practice(ask);
            }
            RackAction::Back => {
                if let Some(o) = &mut self.online {
                    o.practice.ends = true;
                }
                self.ask_practice(PracticeAsk::End);
            }
            RackAction::Build => {
                self.screens.rack = None;
                self.open_sheet();
            }
        }
    }

    /// `FromZone::Rack`: what hangs there, or why nothing may be taken now.
    pub(super) fn on_rack(&mut self, answer: Result<Vec<RackThing>, String>) {
        let Some(o) = &mut self.online else { return };
        let asked = std::mem::take(&mut o.practice.looks);
        match answer {
            Err(why) => self.refused(&why),
            // (Somebody opened something else meanwhile.)
            Ok(_) if !asked || self.capturing() => {}
            Ok(things) => {
                let state = self.online.as_ref().and_then(|o| o.practice.state.as_ref());
                self.screens.rack = Some(Rack::open(things, state));
                self.screens.lessons.racked();
                self.release_keys();
            }
        }
    }

    /// `FromZone::Practice`: the state after an ask, or because the practice is over; or why
    /// an ask was not done.
    pub(super) fn on_practice(&mut self, answer: Result<Option<PracticeState>, String>) {
        let stands = match self.own_at() {
            Some(at) if self.racks.ground(at) => Stands::Inside,
            Some(_) => Stands::Outside,
            None => Stands::Nowhere,
        };
        let Some(o) = &mut self.online else { return };
        let after = match answer {
            Ok(state) => o.practice.told(state, stands),
            Err(why) => {
                (o.practice.asked, o.practice.ends) = (None, false);
                match &mut self.screens.rack {
                    Some(rack) => rack.refused(why),
                    None => self.refused(&why),
                }
                return;
            }
        };
        if let Some((row, item)) = after.say {
            self.screens.rack = None;
            let text = say(row, &[("item", item.as_str().into())]);
            self.toast(&text, Tone::Good, &text);
        }
        if let Some(ask) = after.ask {
            self.ask_practice(ask);
        }
    }

    /// The rack's window, when it is open and nothing is over it.
    pub(super) fn rack_screen<C: ui::Canvas>(&mut self, ui: &mut Ui<'_, C>, actions: &mut Actions) {
        if self.screens.menu.is_some() || self.screens.bag.is_some() {
            return;
        }
        let hands = self.hands();
        let (Some(rack), Some(o)) = (&mut self.screens.rack, &self.online) else {
            return;
        };
        let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
            return;
        };
        let look = o.looks.get(&c.my_id).copied().unwrap_or(Look::EMPTY);
        let model = |index: u16| o.props.get(index as usize).map(String::as_str);
        let view = View {
            pack,
            manifest: self.content.manifest.as_ref(),
            hands,
            lent: o.practice.state.as_ref(),
            held: [model(look.held), model(look.off)],
            now: Instant::now(),
        };
        actions.rack = rack.frame(ui, &view);
    }

    /// A press of the free pointer or a finger is on the prompt at the thing in reach: it
    /// does what the prompt says.
    pub(super) fn on_prompt(&self, at: (f32, f32)) -> bool {
        let prompt = self.screens.ui.find_id("notice.prompt");
        prompt.is_some_and(|seen| seen.rect.contains(at)) && self.use_prompt().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_net::control::Brings;

    fn state(weapon: &str, form: Option<u16>) -> Option<PracticeState> {
        Some(PracticeState {
            weapon: weapon.into(),
            form,
            ..PracticeState::default()
        })
    }

    fn thing(template: &str, signature: Option<u16>) -> RackThing {
        RackThing {
            template: template.into(),
            brings: Brings {
                signature,
                ..Brings::default()
            },
            ..RackThing::default()
        }
    }

    fn says(after: &After) -> Option<(W, &str)> {
        after.say.as_ref().map(|(row, item)| (*row, item.as_str()))
    }

    /// Wherever the prompt stands the ask is granted, though the body runs on for a step in any
    /// direction while it is on its way.
    #[test]
    fn who_is_offered_the_rack_is_in_reach_a_step_later() {
        let rack = Vec3::new(288.0, -1328.0, 0.0);
        let mut places = 0;
        for (x, y) in (-15..=15).flat_map(|x| (-15..=15).map(move |y| (x, y))) {
            let feet = rack + Vec3::new(x as f32, y as f32, 0.0) * 8.0;
            if !offered(rack, feet) {
                continue;
            }
            places += 1;
            for way in 0..16 {
                let (sin, cos) = (way as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                let later = feet + Vec3::new(cos, sin, 0.0) * (TO_SPARE - 0.01);
                assert!(
                    gm_net::control::stall_in_reach(rack.into(), later.into()),
                    "offered at {feet}, out of reach at {later}"
                );
            }
        }
        assert!(places > 300, "{places} places are offered it");
        assert!(!offered(rack, rack + Vec3::X * 100.0));
        assert!(!offered(rack, rack + Vec3::Z * 500.0), "a floor up");
    }

    /// A weapon is taken: it is said once, its signature is asked for once, and the answer to
    /// that says nothing more. Another taken after it is said again; a gun wakes none.
    #[test]
    fn what_is_taken_is_said_once_and_brings_its_signature() {
        let mut p = Practice {
            asked: Some(thing("bow", Some(7))),
            ..Practice::default()
        };
        let after = p.told(state("bow", None), Stands::Inside);
        assert_eq!(says(&after), Some((W::PracticeTook, "Bow")));
        assert_eq!(after.ask, Some(PracticeAsk::Form(true)));
        assert!(p.lent());
        assert_eq!(
            p.told(state("bow", Some(7)), Stands::Inside),
            After::default()
        );

        // The form follows from weapon to weapon: nothing is asked again.
        p.asked = Some(thing("sword", Some(8)));
        let after = p.told(state("sword", Some(8)), Stands::Inside);
        assert_eq!(says(&after), Some((W::PracticeTook, "Sword")));
        assert_eq!(after.ask, None);
        p.asked = Some(thing("musket", None));
        assert_eq!(p.told(state("musket", None), Stands::Inside).ask, None);
    }

    /// However the practice ends, one sentence says so, and says why.
    #[test]
    fn the_end_is_said_once_with_its_reason() {
        let lent = || Practice {
            state: state("bow", Some(7)),
            ..Practice::default()
        };
        let mut p = lent();
        p.ends = true;
        let after = p.told(None, Stands::Inside);
        assert_eq!(says(&after), Some((W::PracticeBack, "Bow")));
        assert_eq!((after.ask, p.lent()), (None, false));
        // (Told again that it does not practise: nothing.)
        assert_eq!(p.told(None, Stands::Inside), After::default());

        for (stands, row) in [
            (Stands::Outside, W::PracticeLeft),
            (Stands::Nowhere, W::PracticeOver),
            (Stands::Inside, W::PracticeOver),
        ] {
            assert_eq!(says(&lent().told(None, stands)), Some((row, "Bow")));
        }
    }

    /// A change of style puts back what the new one does not hold, and the zone's practice
    /// goes on with every cell open: the client ends it, and says the first of the two.
    #[test]
    fn a_practice_with_nothing_in_hand_is_ended() {
        let mut p = Practice {
            state: state("greataxe", Some(7)),
            ..Practice::default()
        };
        let after = p.told(state("", None), Stands::Inside);
        assert_eq!(says(&after), Some((W::PracticeRestyled, "Greataxe")));
        assert_eq!(after.ask, Some(PracticeAsk::End));
        assert_eq!(p.told(None, Stands::Inside), After::default());
        // One the new style holds stays in hand, and nothing is said.
        let mut p = Practice {
            state: state("bow", Some(7)),
            ..Practice::default()
        };
        assert_eq!(
            p.told(state("bow", Some(7)), Stands::Inside),
            After::default()
        );
    }
}
