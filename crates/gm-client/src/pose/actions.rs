//! Everything a weapon does, by name (LOOK.md 6.9, "By name"): `staff_stand`, `staff_jog`,
//! `greataxe_kick`. What there is comes from the tables: the states their rows may name, a stride
//! for each speed there is one, and the skills of the content that the weapon can use. Whose each
//! is today is asked of the game's own choice of rows. A name is the file's that a weapon's own
//! one would have.

use gm_content::plays::{STATES, state_name};
use gm_core::sim::anim;
use gm_core::tick::TickRate;
use gm_core::vocab::{Guard, Verb};
use gm_model::anim::{Motion, row_of};
use gm_model::clips::{ClipSet, NONE, Play, hold};
use gm_model::rest;

use super::bodies::{Arms, Body, Does};
use super::desk::{Desk, What};
use super::moves::{Ability, Hidden};
use super::panel::words_of;
use super::plays::{Kind, Player, Who};
use super::posed::{Posed, key_of};
use super::whose::{capital, listed};

/// What is put on the bench by a line of the list.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// How the fist holds the weapon, whatever it does.
    Grip,
    Stand,
    Guard,
    Does(Does),
    Plays(Player),
}

/// Under which heading it stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Weapon,
    Feet,
    Strikes,
    Skills,
    Other,
    Loose,
}

impl Group {
    pub fn words(self) -> &'static str {
        match self {
            Group::Weapon => "The weapon itself",
            Group::Feet => "On its feet",
            Group::Strikes => "Its strikes",
            Group::Skills => "Skills it can use",
            Group::Other => "Everything else the game plays",
            Group::Loose => "Your movements that nobody plays",
        }
    }
}

/// One thing a weapon does.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    /// As its file is called; and what the game calls it, where that is something else.
    pub name: String,
    pub called: String,
    pub pick: Pick,
    pub group: Group,
    /// Whose the game's is today, in a word or two.
    pub whose: String,
    /// What is to be known of it at once: that it is never seen.
    pub note: String,
    /// The game has one of it for more weapons than this: it could not play one weapon's own.
    pub shared: bool,
}

/// A weapon with everything it does.
#[derive(Clone, Debug)]
pub struct Weapon {
    pub key: String,
    pub actions: Vec<Action>,
}

/// What of the states stands under the first heading, in this order; the rest under the last.
const FEET: [u8; 5] = [anim::IDLE, anim::RUN, anim::GUARD, anim::PARRY, anim::AIR];
/// A stride of a table that has no row for one, units a second.
const STRIDE: u16 = 290;
/// How long a state is looked at of which nothing says how long it is, seconds.
const A_WHILE: f32 = 1.0;

/// What a hand of each kind holds: what the left arm wears is carried beside a weapon.
pub(super) fn arms_of(hold: &str, weapon: &str) -> Arms {
    let beside = match hold {
        "shield" => Some("sword"),
        "focus" => Some("wand"),
        _ => None,
    };
    Arms {
        right: beside.unwrap_or(weapon).to_string(),
        off: beside.map(|_| weapon.to_string()),
    }
}

/// The skill of a primary that names no weapon: what empty hands strike with.
fn is_bare(all: &[Ability], a: &Ability) -> bool {
    let bare = |a: &Ability| a.primary && a.with.is_empty();
    let from = |b: &&Ability| bare(b) && b.then.as_ref() == Some(&a.key);
    bare(a) || a.with.is_empty() && all.iter().any(|b| from(&b))
}

/// Whether a skill can be used with this in the hand.
pub(super) fn can_use(all: &[Ability], a: &Ability, weapon: &str) -> bool {
    let anybodys = a.with.is_empty() && !a.creature && !is_bare(all, a);
    !a.retired && !a.guards && (a.is_of(weapon) || anybodys)
}

/// The strides the tables have for a hold, the slowest first.
fn strides(set: &ClipSet, held: u8) -> Vec<Does> {
    let rows = set.plays(anim::RUN, held, None, None);
    let mut speeds: Vec<u16> = rows.map(|r| r.speed.max(1)).collect();
    speeds.sort_unstable();
    speeds.dedup();
    if speeds.is_empty() {
        speeds.push(STRIDE);
    }
    let stride = |speed| Does {
        state: anim::RUN,
        speed,
    };
    speeds.into_iter().map(stride).collect()
}

/// How the body does a thing in the game's own words, for what has a name of its own here.
fn plain_words(word: &str) -> &str {
    match word {
        "stand" => "standing pose",
        "air" => "pose in the air",
        "stagger" => "stagger",
        "command" => "command pose",
        "down" => "knockdown",
        "dead" => "death",
        "use" => "use of a kit",
        "sit" => "sitting down",
        other => other,
    }
}

/// The names.
impl Desk {
    /// `jog`, `air`, `dead`: a state by its table's word, a stride by its clip's.
    pub fn word_of(&self, does: Does) -> String {
        if does.state != anim::RUN {
            return state_name(does.state).to_string();
        }
        let mut rows = self.set.plays.iter();
        let row = rows.find(|r| {
            r.state == anim::RUN && r.speed == does.speed && (r.ability, r.model) == (NONE, NONE)
        });
        let clip = row.and_then(|r| self.set.clip_of(r));
        clip.map_or("run".into(), |c| c.key.clone())
    }

    /// The other way: none of a stand, a guard, a blow and a skill, which have pages of their own.
    pub(super) fn does_of(&self, word: &str) -> Option<Does> {
        let held = self.set.hold_of(&self.arms.right);
        let mut strides = strides(&self.set, held).into_iter();
        if let Some(stride) = strides.find(|d| self.word_of(*d) == word) {
            return Some(stride);
        }
        let own_pages = [
            anim::IDLE,
            anim::GUARD,
            anim::WINDUP,
            anim::SWING,
            anim::RECOVER,
            anim::CAST,
            anim::RUN,
        ];
        let known = STATES.iter().find(|(name, _)| *name == word);
        let state = known.map(|(_, state)| *state)?;
        (!own_pages.contains(&state)).then_some(Does { state, speed: 0 })
    }

    /// What of the body's own doings is on the screen.
    pub fn done(&self) -> Option<Does> {
        match self.what {
            What::Does(does) => Some(does),
            _ => None,
        }
    }

    /// The quickest stride there is with what is held.
    pub(super) fn quickest(&self) -> Does {
        let held = self.set.hold_of(&self.arms.right);
        let quickest = strides(&self.set, held).into_iter().next_back();
        quickest.unwrap_or(Does {
            state: anim::RUN,
            speed: STRIDE,
        })
    }

    /// It is a stride: a walk, a jog, a sprint.
    pub fn strides(&self) -> bool {
        self.done().is_some_and(|d| d.state == anim::RUN)
    }

    /// The name of what is on the screen, as the list has it.
    pub fn name_here(&self) -> String {
        match (self.does(), self.what) {
            (Some(action), _) => key_of(&self.weapon, &action),
            (None, What::Fist) => key_of(&self.weapon, "grip"),
            (None, What::Blow(_)) => match self.strikes().map(|m| &m.player.who) {
                Some(Who::Nobody(path)) => path.clone(),
                _ => key_of(&self.weapon, "guard"),
            },
            _ => self.weapon.clone(),
        }
    }

    /// What such an own one is called in a sentence: `jog`, `pose in the air`.
    pub(super) fn plain_name(&self, word: &str) -> Option<String> {
        let known = word == "stand" || word == "guard" || self.does_of(word).is_some();
        known.then(|| plain_words(word).to_string())
    }
}

/// How long.
impl Desk {
    /// How long what does not go round takes in the game, seconds.
    pub(super) fn once(&self, does: Does, body: &Body) -> f32 {
        let dt = TickRate::COMBAT.dt();
        let steps = || {
            let scripts = self.abilities.iter().filter_map(|a| a.script.as_ref());
            scripts.flat_map(|s| &s.steps)
        };
        let told = match does.state {
            // (The window, and what a parry that met nothing costs: both are drawn as it.)
            anim::PARRY => steps().find_map(|s| match &s.verb {
                Verb::Guard(Guard::Parry(p)) => Some((p.window + p.whiff_recovery) as f32 * dt),
                _ => None,
            }),
            anim::RELOAD => self.reload_of(&self.weapon),
            anim::SIT => Some(rest::DOWN_SECS),
            _ => None,
        };
        let scene = self.scene(false);
        let clip = scene.row(does, body).and_then(|r| scene.set.clip_of(r));
        let secs = told.or(clip.map(|c| c.seconds())).unwrap_or(A_WHILE);
        secs.max(super::desk::FRAME * 4.0)
    }

    /// How long this one is loaded; none of what is no gun.
    fn reload_of(&self, weapon: &str) -> Option<f32> {
        let mut own = self.abilities.iter().filter(|a| a.is_of(weapon));
        own.find_map(|a| {
            let gun = a.script.as_ref()?.firearm.as_ref()?;
            Some(gun.reload as f32 * TickRate::COMBAT.dt())
        })
    }
}

/// The list.
impl Desk {
    /// Every weapon with everything it does, read once and again after a change of the tables.
    pub fn every_action(&self) -> std::cell::Ref<'_, Vec<Weapon>> {
        if self.actions.borrow().is_empty() {
            let mut all = Vec::new();
            for hold in self.holds() {
                for key in self.weapons_of(&hold) {
                    let actions = self.actions_of(&hold, &key);
                    all.push(Weapon { key, actions });
                }
            }
            all.sort_by_key(|w| words_of(&w.key));
            *self.actions.borrow_mut() = all;
        }
        self.actions.borrow()
    }

    pub(super) fn hold_with(&self, weapon: &str) -> Option<String> {
        let holds = self.holds().into_iter();
        let mut of = holds.filter(|h| self.weapons_of(h).iter().any(|w| w == weapon));
        of.next()
    }

    fn actions_of(&self, hold: &str, weapon: &str) -> Vec<Action> {
        let arms = arms_of(hold, weapon);
        let mut out = vec![Action {
            name: key_of(weapon, "grip"),
            called: "Grip in the fist".into(),
            pick: Pick::Grip,
            group: Group::Weapon,
            whose: format!("the {}'s own", words_of(weapon)),
            note: String::new(),
            shared: false,
        }];
        out.extend(self.states_of(hold, weapon, &arms));
        out.extend(self.skills_of(hold, weapon, &arms, &out));
        // (By their headings; under each as they came.)
        out.sort_by_key(|a| a.group);
        out
    }

    /// What the body does with it beside blows and casts.
    fn states_of(&self, hold: &str, weapon: &str, arms: &Arms) -> Vec<Action> {
        let held = self.set.hold_of(&arms.right);
        let mut all: Vec<Does> = Vec::new();
        for (_, state) in STATES {
            match state {
                // (The parts of a blow and a cast: the skills'.)
                anim::WINDUP | anim::SWING | anim::RECOVER | anim::CAST => {}
                anim::RUN => all.extend(strides(&self.set, held)),
                anim::RELOAD if self.reload_of(weapon).is_none() => {}
                state => all.push(Does { state, speed: 0 }),
            }
        }
        let feet = |d: &Does| FEET.iter().position(|s| *s == d.state);
        all.sort_by_key(|d| feet(d).unwrap_or(FEET.len()));
        let named = |does: Does| {
            let word = match does.state {
                anim::IDLE => "stand".to_string(),
                _ => self.word_of(does),
            };
            Action {
                name: key_of(weapon, &word),
                called: capital(plain_words(&word)),
                pick: match does.state {
                    anim::IDLE => Pick::Stand,
                    anim::GUARD => Pick::Guard,
                    _ => Pick::Does(does),
                },
                group: match feet(&does) {
                    Some(_) => Group::Feet,
                    None => Group::Other,
                },
                whose: self.whose_state(does, hold, weapon, arms),
                note: String::new(),
                shared: false,
            }
        };
        all.into_iter().map(named).collect()
    }

    /// Its strikes, the skills it can use, and what its hold plays for those without a row.
    fn skills_of(&self, hold: &str, weapon: &str, arms: &Arms, taken: &[Action]) -> Vec<Action> {
        let names: Vec<String> = self.table.rows.blows.keys().cloned().collect();
        let asked = self.asked_with(&names, hold, weapon, arms);
        let mut players: Vec<(Group, Player)> = Vec::new();
        for a in &self.abilities {
            if can_use(&self.abilities, a, weapon) {
                let own = a.own.as_deref() == Some(weapon);
                let who = Who::Ability(a.key.clone());
                let kind = a.kind();
                let group = if own { Group::Strikes } else { Group::Skills };
                players.push((group, Player { who, kind }));
            }
        }
        // (The one of its own name first: that is its plain blow.)
        players.sort_by_key(|(group, p)| (*group, p.ability() != Some(weapon)));
        let plain = asked.all().into_iter();
        let plain = plain.filter(|p| p.kind != Kind::Guard && matches!(p.who, Who::Hold(_)));
        players.extend(plain.map(|p| (Group::Strikes, p)));
        let mut out: Vec<Action> = Vec::new();
        for (group, player) in players {
            let (word, called) = match (&player.who, player.kind) {
                (Who::Ability(key), _) => (key.clone(), self.words_of_player(&player)),
                (_, Kind::Cast) => ("cast".into(), "Any spell without its own".into()),
                _ => ("blow".into(), "Any blow without its own".into()),
            };
            let name = key_of(weapon, &word);
            // (A dash is the body's dash, which is there already.)
            if taken.iter().chain(&out).any(|a| a.name == name) {
                continue;
            }
            let (whose, shared) = self.whose_skill(&player, hold, weapon, asked.row(&player));
            out.push(Action {
                name,
                called,
                group,
                whose,
                note: match asked.played(&player).hidden {
                    Some(Hidden::Dash(_)) => "not seen: the game draws the dash".into(),
                    Some(Hidden::Short(_)) => "too short to be seen in the game".into(),
                    None => String::new(),
                },
                pick: Pick::Plays(player),
                shared,
            });
        }
        out
    }

    /// Movements of his own that nobody plays yet: no weapon's.
    pub fn loose_ones(&self) -> Vec<Action> {
        let loose = self.moves.iter().filter_map(|m| match &m.player.who {
            Who::Nobody(path) => Some((path, m.player.clone())),
            _ => None,
        });
        let named = |(path, player): (&String, Player)| Action {
            name: path.clone(),
            called: self.name_of(path),
            pick: Pick::Plays(player),
            group: Group::Loose,
            whose: "yours".into(),
            note: String::new(),
            shared: false,
        };
        loose.map(named).collect()
    }
}

/// Whose it is.
impl Desk {
    /// The weapons of a hold in a word or two: `every staff's`, `6 weapons'`.
    fn whose_hold(&self, hold: &str) -> String {
        let all = self.weapons_of(hold);
        match &all[..] {
            [one] => format!("the {}'s own", words_of(one)),
            _ if all.iter().any(|w| w == hold) => {
                format!("every {}'s", words_of(hold).to_lowercase())
            }
            _ => format!("{} weapons'", all.len()),
        }
    }

    fn whose_state(&self, does: Does, hold: &str, weapon: &str, arms: &Arms) -> String {
        let motion = Motion {
            clips: Some(&self.set),
            hold: self.set.hold_of(&arms.right),
            off: (arms.off.as_deref()).map_or(hold::EMPTY, |k| self.set.hold_of(k)),
            ..Motion::NONE
        };
        let rows = &self.table.rows;
        // (What a hand holds it by in the state: the weapon's own numbers, or its hold's.)
        let of = |guard: bool| {
            let own = rows.props.get(weapon).is_some_and(|p| match guard {
                true => p.guard.is_some(),
                false => p.stance.is_some(),
            });
            let state = self
                .set
                .grip_of(weapon)
                .and_then(|g| g.stance_in(does.state));
            match (own, state) {
                (_, None) => None,
                (true, _) => Some(format!("the {}'s own", words_of(weapon))),
                (false, _) => Some(self.whose_hold(hold)),
            }
        };
        let held = match does.state {
            anim::IDLE => of(false),
            anim::GUARD | anim::PARRY => of(true),
            _ => None,
        };
        let row = row_of(&self.set, does.state, &motion);
        held.unwrap_or_else(|| match row {
            Some(r) if r.hold != hold::ANY => self.whose_hold(hold),
            _ => "everybody's".into(),
        })
    }

    /// Whose a skill's movement is, and whether the game has one of it for more weapons.
    fn whose_skill(
        &self,
        player: &Player,
        hold: &str,
        weapon: &str,
        row: Option<&Play>,
    ) -> (String, bool) {
        let known = self
            .abilities
            .iter()
            .find(|a| Some(a.key.as_str()) == player.ability());
        let with: &[String] = known.map_or(&[], |a| &a.with);
        let alone = with == [weapon.to_string()];
        let whose = match row {
            Some(r) if r.ability != NONE => {
                let all = self.weapons_of(hold);
                match with {
                    [] => "every weapon's".into(),
                    [one] => format!("the {}'s own", words_of(one)),
                    _ if all.len() == with.len() && all.iter().all(|w| with.contains(w)) => {
                        self.whose_hold(hold)
                    }
                    _ => format!("{} weapons'", with.len()),
                }
            }
            Some(r) if r.hold != hold::ANY => self.whose_hold(hold),
            _ => "everybody's".into(),
        };
        (whose, !alone)
    }

    /// The line of the list that is on the screen.
    pub fn action_here(&self) -> Option<Action> {
        let name = self.name_here();
        let all = self.every_action();
        let of = all.iter().find(|w| w.key == self.weapon)?;
        let here = of.actions.iter().find(|a| a.name == name).cloned();
        here.or_else(|| self.loose_ones().into_iter().find(|a| a.name == name))
    }

    /// The weapon's own of this name, and whether its file is what is on the bench.
    pub fn own_of(&self, name: &str) -> Option<(&Posed, bool)> {
        let own = self.table.rows.poses.get(name)?;
        Some((own, self.table.saved.poses.get(name) == Some(own)))
    }

    /// Whose the movement on the screen is today, in a sentence or two; nothing where the numbers
    /// under it say it.
    pub fn words_of_today(&self) -> String {
        let Some(does) = self.done() else {
            return String::new();
        };
        let body = self.shown()[1];
        let scene = self.scene(false);
        let row = scene.row(does, body);
        let word = self.word_of(does);
        match row {
            None => {
                "In the game: a rule draws it, for everybody alike. No movement is recorded.".into()
            }
            Some(r) if r.hold != hold::ANY => {
                format!("In the game: one movement for {}.", listed(&self.weapons()))
            }
            Some(_) => format!(
                "In the game: everybody's {}, whatever is held.",
                plain_words(&word)
            ),
        }
    }

    /// What the button makes of it, for whom, and what the game does with it.
    pub fn words_of_making(&self) -> String {
        let (name, weapon) = (self.name_here(), words_of(&self.weapon));
        let here = self.action_here();
        let game = match here.as_ref().filter(|a| a.shared) {
            Some(a) => format!(
                "The game has one {} for all who use it and cannot play this per weapon yet",
                a.called
            ),
            None => "Not in the game yet".into(),
        };
        let leaps = self.told_of_the_game_s_leaps();
        let leaps = leaps.map_or(String::new(), |w| format!(" {w}"));
        format!(
            "The whole body, by dragging its joints, for the {weapon} alone. {game}: Save keeps it \
             here, as {name}.{leaps}"
        )
    }
}

/// A line pressed.
impl Desk {
    /// Another weapon in the hand, and what is looked at stays.
    pub fn open_weapon(&mut self, weapon: &str) {
        if self.weapon == weapon {
            return;
        }
        if let Some(hold) = self.hold_with(weapon) {
            self.hold = hold;
            self.take_weapon(weapon);
        }
    }

    pub fn open_action(&mut self, weapon: &str, pick: &Pick) {
        if self.alone() {
            self.close_take();
        }
        self.open_weapon(weapon);
        self.said = Default::default();
        match pick {
            Pick::Grip => self.set_what(What::Fist),
            Pick::Stand => self.put_what(What::Carry),
            Pick::Guard => self.set_what(What::Guard),
            Pick::Does(does) => self.set_what(What::Does(*does)),
            Pick::Plays(player) => self.look_at(player.clone()),
        }
    }

    /// The other strides of the tables, by the names of their files.
    pub fn other_strides(&self) -> Vec<(Does, String)> {
        let Some(here) = self.done().filter(|_| self.strides()) else {
            return Vec::new();
        };
        let held = self.set.hold_of(&self.arms.right);
        let all = strides(&self.set, held).into_iter();
        let all = all.filter(|d| *d != here);
        all.map(|d| (d, key_of(&self.weapon, &self.word_of(d))))
            .collect()
    }
}
