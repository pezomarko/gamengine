//! A movement of the owner's own, who plays it, and what the legs do: the presses that change
//! more than one number. A movement is begun as a copy of what is on the screen, given to an
//! ability or to a hold's plain blow, cast or guard, and taken away again; a player keeps the
//! recorded movement that it had, for its times and its legs.

use gm_content::grips::{BlowRow, KeyRow};
use gm_content::plays::PlayRow;
use gm_core::sim::anim as stance;
use gm_model::anim::{self, Motion};
use gm_model::blow;
use gm_model::clips::{ClipSet, Play, limits, play};
use gm_model::grip::{Grip, OffMesh, Shape, off_mesh};

use super::bodies::CM;
use super::desk::{Desk, What};
use super::moves::{Asked, Hidden, Move};
use super::panel::words_of;
use super::plays::{Kind, Player, Who};
use super::table::{Rows, tidy};

/// The recorded movement that stands: under it the legs are planted.
pub const PLANTED: &str = "idle";
/// The longest key a movement gets of its name.
const LONGEST: usize = 40;

/// A row of the tables, as it is shown and named.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Hold(String, What),
    Weapon(String),
    /// A weapon's own carry or guard.
    Own(String, What),
    Movement(String),
    Plays(Player),
    /// A skill's numbers.
    Skill(String),
    /// A weapon's own pose, by its file's name.
    Posed(String),
}

/// A line of a list to pick from: what is picked, its words, what stands beside them.
#[derive(Clone, Debug)]
pub struct Line<T, const N: usize = 3> {
    pub pick: T,
    pub cells: [String; N],
}

/// What a movement is called from here on, its key, and the word on a name that is taken.
struct Named {
    called: String,
    key: String,
    taken: String,
}

/// A name written by hand as a key of the table: small letters, digits, `_`.
pub fn key_of(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().to_lowercase().chars() {
        match c {
            'a'..='z' | '0'..='9' => out.push(c),
            'č' | 'ć' => out.push('c'),
            'š' => out.push('s'),
            'ž' => out.push('z'),
            'đ' => out.push('d'),
            _ if !out.is_empty() && !out.ends_with('_') => out.push('_'),
            _ => {}
        }
    }
    out.truncate(LONGEST);
    out.trim_end_matches('_').to_string()
}

/// A row of the set as a row of the table for a state.
fn row_of(set: &ClipSet, paths: &[String], p: &Play, state: &str) -> PlayRow {
    let clip = |i: u16| set.clips.get(usize::from(i)).map(|c| c.key.clone());
    PlayRow {
        state: state.to_string(),
        hold: gm_content::plays::ANY.to_string(),
        clip: clip(p.clip).unwrap_or_default(),
        speed: p.speed,
        legs: clip(p.legs),
        ability: None,
        model: None,
        over: p.flags & play::OVER != 0,
        carry: p.flags & play::CARRY != 0,
        two: (p.flags & play::TWO != 0).then(|| {
            let way = match p.flags & (play::TWO_OVER | play::TWO_UNDER) {
                play::TWO_OVER => "over",
                play::TWO_UNDER => "under",
                _ => "hold",
            };
            way.to_string()
        }),
        path: paths.get(usize::from(p.path)).cloned(),
        spin: p.flags & play::SPIN != 0,
    }
}

/// What the screen calls things.
impl Desk {
    pub fn words_of_player(&self, player: &Player) -> String {
        match &player.who {
            Who::Ability(key) => {
                let known = self.abilities.iter().find(|a| a.key == *key);
                known.map_or(words_of(key), |a| a.name.clone())
            }
            Who::Hold(hold) => format!("{}: plain {}", words_of(hold), player.kind.words()),
            Who::Nobody(path) => format!("{} (nobody plays it)", self.name_of(path)),
        }
    }

    /// What a movement is called: the name it was given, else its key's words.
    pub fn name_of(&self, path: &str) -> String {
        let row = self.table.rows.blows.get(path);
        let row = row.or_else(|| self.table.saved.blows.get(path));
        let given = row.and_then(|b| b.name.clone());
        given.unwrap_or_else(|| words_of(path))
    }

    /// What a player plays, in words.
    pub fn words_of_play(&self, m: &Move) -> String {
        match m.clip {
            _ if !m.name.is_empty() => self.name_of(&m.name),
            Some(i) => format!("recorded: {}", words_of(&self.set.clips[i].key)),
            None => "the body's own pose".into(),
        }
    }

    pub fn words_of_legs(&self, m: &Move) -> String {
        match (m.legs, m.clip) {
            (Some(i), _) if self.set.clips[i].key == PLANTED => "planted".into(),
            (Some(i), _) => words_of(&self.set.clips[i].key),
            (None, Some(i)) => format!("its own ({})", words_of(&self.set.clips[i].key)),
            (None, None) => "the body's own".into(),
        }
    }

    fn name_of_skill(&self, key: &str) -> String {
        let known = self.abilities.iter().find(|a| a.key == key);
        known.map_or(words_of(key), |a| a.name.clone())
    }

    pub(super) fn words_of_row(&self, row: &Row) -> String {
        match row {
            Row::Hold(hold, What::Carry) => format!("the carry of {hold}"),
            Row::Hold(hold, What::Guard) => format!("the guard of {hold}"),
            Row::Hold(hold, _) => format!("the grip in the fist of {hold}"),
            Row::Weapon(key) => format!("the hand on the {}", words_of(key).to_lowercase()),
            Row::Own(key, What::Guard) => {
                format!("the {}'s own guard", words_of(key).to_lowercase())
            }
            Row::Own(key, _) => format!("the {}'s own carry", words_of(key).to_lowercase()),
            Row::Movement(key) => format!("the movement {}", self.name_of(key)),
            Row::Plays(p) => format!("who plays, {}", self.words_of_player(p)),
            Row::Posed(key) => self.name_of_posed(key),
            Row::Skill(key) => format!("the speed and damage of {}", self.name_of_skill(key)),
        }
    }

    /// What is changed and not saved, in words.
    pub fn changes(&self) -> String {
        let named = |row: String| {
            if let Some(key) = row.strip_prefix("movement ") {
                return format!("movement {}", self.name_of(key));
            }
            if let Some(key) = row.strip_prefix("skill ") {
                return format!("speed and damage of {}", self.name_of_skill(key));
            }
            if let Some(key) = row.strip_prefix("own ") {
                return self.name_of_posed(key);
            }
            let Some(key) = row.strip_prefix("who plays: ") else {
                return row.replace('_', " ");
            };
            let known = self.abilities.iter().find(|a| a.key == key);
            format!("what {} plays", known.map_or(key, |a| a.name.as_str()))
        };
        let all: Vec<String> = self.table.changes().into_iter().map(named).collect();
        all.join(", ")
    }

    /// Why what is looked at is not seen in the game, or not always.
    pub fn not_seen(&self) -> Option<String> {
        let m = self.strikes()?;
        let worn = || {
            let worn = self.led_by_the_arm(m).join(" or a ");
            let words = "on the left arm the game plays that one's own";
            (!worn.is_empty()).then(|| format!("with a {worn} {words}"))
        };
        m.hidden.map(Hidden::words).or_else(worn)
    }

    /// What a player plays, with the same in a word or two before it.
    fn seldom(&self, m: &Move) -> String {
        let worn = self.led_by_the_arm(m);
        let plays = self.words_of_play(m);
        match m.hidden {
            Some(Hidden::Dash(_)) => format!("not seen, a dash: {plays}"),
            Some(Hidden::Short(secs)) => format!("not seen, {secs:.2} s: {plays}"),
            None if worn.is_empty() => plays,
            None => format!("not with a {}: {plays}", worn.join(" or a ")),
        }
    }

    /// What of the left arm's has a guard or a cast of its own, which the game plays instead of
    /// this one: asked of the game's own choice.
    fn led_by_the_arm(&self, m: &Move) -> Vec<String> {
        let Who::Hold(hold) = &m.player.who else {
            return Vec::new();
        };
        let weapon = self.weapons_of(hold);
        let weapon = weapon.iter().find(|w| self.hands.one.contains(w));
        let (Some(weapon), Some(_)) = (weapon, m.path) else {
            return Vec::new();
        };
        let mut out: Vec<String> = Vec::new();
        for (key, id) in &self.set.holds {
            let asked = Motion {
                clips: Some(&self.set),
                hold: self.set.hold_of(weapon),
                off: *id,
                ..Motion::NONE
            };
            let worn = self.hands.left.contains(key);
            let row = || anim::row_of(&self.set, m.player.kind.state(), &asked);
            if !worn || row().is_some_and(|r| Some(usize::from(r.path)) == m.path) {
                continue;
            }
            let of = self.table.of().iter().find(|(_, all)| all.contains(key));
            let name = of.map_or(key, |(hold, _)| hold);
            let name = words_of(name).to_lowercase();
            if !out.contains(&name) {
                out.push(name);
            }
        }
        out
    }

    /// Who plays a movement, in words; nothing for one that nobody does.
    pub fn played_by(&self, path: &str) -> Vec<String> {
        let mut out = Vec::new();
        for player in self.players_of(path) {
            out.push(self.words_of_player(&player));
        }
        out
    }

    pub(super) fn players_of(&self, path: &str) -> Vec<Player> {
        let mut out: Vec<Player> = Vec::new();
        let rows = self.table.rows.plays.iter();
        for row in rows.filter(|r| r.path.as_deref() == Some(path)) {
            if let Some(p) = player_of(row).filter(|p| !out.contains(p)) {
                out.push(p);
            }
        }
        out
    }
}

/// The player a row is of: none of a look's own, or of a state that is no blow, cast or guard.
fn player_of(row: &PlayRow) -> Option<Player> {
    let kinds = [Kind::Blow, Kind::Cast, Kind::Guard];
    let kind = kinds
        .into_iter()
        .find(|k| k.states().contains(&row.state.as_str()))?;
    let who = match (&row.ability, &row.model) {
        (Some(key), _) => Who::Ability(key.clone()),
        (None, None) => Who::Hold(row.hold.clone()),
        (None, Some(_)) => return None,
    };
    Some(Player { who, kind })
}

/// Which row is on the screen, and another put there.
impl Desk {
    /// The player that is looked at: a carry, a grip and a movement nobody plays have none.
    pub fn player(&self) -> Option<Player> {
        match self.what {
            What::Blow(_) => self.strikes().map(|m| m.player.clone()),
            What::Guard => Some(self.plain(Kind::Guard)),
            _ => None,
        }
    }

    /// The first row in which the rows now differ from `was`.
    pub(super) fn differs(&self, was: &Rows) -> Option<Row> {
        let now = &self.table.rows;
        let mut all = now.poses.keys().chain(was.poses.keys());
        if let Some(key) = all.find(|k| now.poses.get(*k) != was.poses.get(*k)) {
            return Some(Row::Posed(key.clone()));
        }
        for (key, row) in &now.holds {
            let Some(old) = was.holds.get(key).filter(|old| *old != row) else {
                continue;
            };
            let what = match (old.stance == row.stance, old.guard == row.guard) {
                (false, _) => What::Carry,
                (_, false) => What::Guard,
                _ => What::Fist,
            };
            return Some(Row::Hold(key.clone(), what));
        }
        let mut props = now.props.iter();
        if let Some((key, row)) = props.find(|(key, row)| was.props.get(*key) != Some(row)) {
            let old = was.props.get(key);
            return Some(
                match old.map(|o| (o.stance == row.stance, o.guard == row.guard)) {
                    Some((false, _)) => Row::Own(key.clone(), What::Carry),
                    Some((_, false)) => Row::Own(key.clone(), What::Guard),
                    _ => Row::Weapon(key.clone()),
                },
            );
        }
        let all = now.blows.keys().chain(was.blows.keys());
        let mut other = all.filter(|k| now.blows.get(*k) != was.blows.get(*k));
        // (One that is there now, before one that is gone.)
        let there = other.clone().find(|k| now.blows.contains_key(*k));
        if let Some(key) = there.or_else(|| other.next()) {
            return Some(Row::Movement(key.clone()));
        }
        let mut all = now.skills.keys().chain(was.skills.keys());
        if let Some(key) = all.find(|k| now.skills.get(*k) != was.skills.get(*k)) {
            return Some(Row::Skill(key.clone()));
        }
        let all = now.plays.iter().chain(&was.plays);
        let mut other = all.filter(|r| !(now.plays.contains(r) && was.plays.contains(r)));
        other.find_map(player_of).map(Row::Plays)
    }

    /// The bench turned to a row, unless it shows it already.
    pub(super) fn show(&mut self, row: &Row) {
        let hold_of = |desk: &Desk, weapon: &str| {
            let mut all = desk.table.of().iter();
            all.find(|(_, props)| props.iter().any(|p| p == weapon))
                .map(|(hold, _)| hold.clone())
        };
        match row {
            Row::Hold(hold, what) => {
                if self.hold != *hold {
                    self.take_hold(hold);
                }
                if self.what != *what {
                    self.set_what(*what);
                }
            }
            Row::Weapon(key) | Row::Own(key, _) => {
                if self.weapon != *key
                    && let Some(hold) = hold_of(self, key)
                {
                    self.take_hold(&hold);
                    self.take_weapon(key);
                }
                self.set_what(match row {
                    Row::Own(_, what) => *what,
                    _ => What::Fist,
                });
            }
            Row::Posed(key) => {
                let Some((weapon, action)) = self.parts_of(key) else {
                    return;
                };
                if self.weapon != weapon
                    && let Some(hold) = hold_of(self, &weapon)
                {
                    self.take_hold(&hold);
                    self.take_weapon(&weapon);
                }
                self.running = false;
                if let Some(player) = self.player_of_own(&action) {
                    if self.player().as_ref() != Some(&player) {
                        self.look_at(player);
                    }
                    return;
                }
                let what = match action.as_str() {
                    "guard" => What::Guard,
                    word => self.does_of(word).map_or(What::Carry, What::Does),
                };
                if self.what != what {
                    self.put_what(what);
                }
            }
            Row::Movement(key) => {
                if self.strikes().is_some_and(|m| m.name == *key) {
                    return;
                }
                if let Some(i) = self.moves.iter().position(|m| m.name == *key) {
                    return self.set_what(What::Blow(i));
                }
                if let Some(player) = self.players_of(key).first() {
                    self.show(&Row::Plays(player.clone()));
                }
            }
            Row::Skill(key) => {
                if self.player().and_then(|p| p.ability().map(str::to_string)) != Some(key.clone())
                {
                    self.show(&Row::Plays(Player {
                        who: Who::Ability(key.clone()),
                        kind: Kind::Blow,
                    }));
                }
                self.show_speed(true);
            }
            Row::Plays(player) => {
                let weapon = match &player.who {
                    Who::Hold(hold) => self.weapons_of(hold).first().cloned(),
                    _ => {
                        let known = self.abilities.iter();
                        let known = known
                            .clone()
                            .find(|a| Some(a.key.as_str()) == player.ability());
                        let here = known.is_none_or(|a| a.with.is_empty() || a.is_of(&self.weapon));
                        known
                            .filter(|_| !here)
                            .and_then(|a| a.with.first().cloned())
                    }
                };
                let there = matches!(&player.who, Who::Hold(hold) if *hold == self.hold);
                if let Some(weapon) = weapon.filter(|_| !there)
                    && let Some(hold) = hold_of(self, &weapon)
                {
                    self.take_hold(&hold);
                    self.take_weapon(&weapon);
                }
                self.look_at(player.clone());
            }
        }
    }

    /// What a player plays put on the screen, whether the weapon has it or not.
    pub fn look_at(&mut self, player: Player) {
        if player == self.plain(Kind::Guard) && (self.guards() || self.has_guard()) {
            return self.set_what(What::Guard);
        }
        if self.place_of(&player).is_none() {
            self.guest = Some(player.clone());
            self.list();
        }
        if let Some(i) = self.place_of(&player) {
            self.set_what(What::Blow(i));
        }
    }
}

/// Who plays what, changed.
impl Desk {
    /// A movement leads what the right hand holds (a bow's left): not what is worn on the arm.
    pub fn leads(&self) -> bool {
        self.arms.off.is_none()
    }

    /// The rows a player would go by with none of its own, as its own.
    fn inherited(&self, player: &Player) -> Vec<PlayRow> {
        let mut rows = self.table.rows.clone();
        player.put(&mut rows.plays, Vec::new());
        let mut set = self.set.clone();
        super::desk::lay(&mut set, &self.table, &rows, &self.abilities);
        let names: Vec<String> = rows.blows.keys().cloned().collect();
        let here = self.asked(&names);
        let asked = Asked { set: &set, ..here };
        let mut out = Vec::new();
        for state in player.kind.states() {
            let id = match *state {
                "parry" => stance::PARRY,
                _ => player.kind.state(),
            };
            let found: Vec<&Play> = match &player.who {
                Who::Hold(_) if !self.leads() && player.kind == Kind::Guard => Vec::new(),
                Who::Hold(_) => set.plays(id, asked.hands.0, None, None).collect(),
                _ => asked.row(player).into_iter().collect(),
            };
            let rows = found.into_iter().map(|p| row_of(&set, &names, p, state));
            out.extend(rows.map(|r| player.row_like(state, &r)));
        }
        out
    }

    /// The game's own rows of a player, without a movement that is not in the table any more.
    fn game_of(&self, player: &Player) -> Vec<PlayRow> {
        let mut rows = player.rows(&self.table.game);
        for row in &mut rows {
            row.path.take_if(|p| !self.table.rows.blows.contains_key(p));
        }
        rows
    }

    /// A recorded movement of a kind that has its two marks: what gives a movement its times
    /// where the player's own has none.
    fn keeper(&self, kind: Kind) -> Option<String> {
        let marked = |key: &str| {
            let clip = self.set.clip(key)?;
            clip.mark(clip.strike)?;
            clip.mark(clip.rest)
        };
        let rows = self.table.rows.plays.iter();
        let mut rows = rows.filter(|r| kind.states().contains(&r.state.as_str()));
        rows.find(|r| marked(&r.clip).is_some())
            .map(|r| r.clip.clone())
    }

    /// The rows of a player that plays this movement (none: its recorded one) on these legs
    /// (none: the recorded movement's own).
    pub(super) fn rows_for(
        &self,
        player: &Player,
        path: Option<&str>,
        legs: Option<&str>,
    ) -> Vec<PlayRow> {
        let (own, game) = (player.rows(&self.table.rows.plays), self.game_of(player));
        let inherited = self.inherited(player);
        let (free, last) = (game.is_empty(), inherited.clone());
        // (What was recorded is the game's word, not what a movement was timed by here.)
        let order = match path {
            Some(_) => [own, game, last],
            None => [game, last, own],
        };
        let mut rows = order
            .into_iter()
            .find(|r| !r.is_empty())
            .unwrap_or_default();
        if rows.is_empty() {
            let blank = PlayRow {
                state: String::new(),
                hold: String::new(),
                clip: self.keeper(player.kind).unwrap_or(PLANTED.into()),
                speed: 0,
                legs: Some(PLANTED.into()),
                ability: None,
                model: None,
                over: false,
                carry: false,
                two: None,
                path: None,
                spin: false,
            };
            let states = player.kind.states().iter();
            rows = states.map(|s| player.row_like(s, &blank)).collect();
        }
        for row in &mut rows {
            row.path = path.map(str::to_string);
            row.legs = legs.map(str::to_string);
            let marked = |key: &str| {
                let clip = self.set.clip(key);
                clip.is_some_and(|c| c.mark(c.strike).is_some() && c.mark(c.rest).is_some())
            };
            if path.is_some()
                && !marked(&row.clip)
                && let Some(clip) = self.keeper(player.kind)
            {
                let was = std::mem::replace(&mut row.clip, clip);
                row.legs.get_or_insert(was);
            }
        }
        // (A row that says what is said without it is none.)
        if free && rows == inherited {
            rows.clear();
        }
        rows
    }

    /// The rows changed, the lists after them, and the player put on the screen.
    fn played_anew(&mut self, player: &Player, rows: Vec<PlayRow>) {
        player.put(&mut self.table.rows.plays, rows);
        self.changed();
        self.list();
        self.look_at(player.clone());
    }

    pub(super) fn legs_now(&self) -> Option<String> {
        let legs = self.strikes()?.legs?;
        Some(self.set.clips[legs].key.clone())
    }

    /// The player that is looked at plays this movement, or (none) its recorded one again.
    pub fn plays(&mut self, path: Option<&str>) {
        let Some(player) = self.player() else {
            return self.say("Pick who plays it first", true);
        };
        if let Who::Nobody(_) = player.who {
            return self.say("Nobody plays this movement: pick who does first", true);
        }
        self.give(player, path);
    }

    /// This player plays this movement from here on.
    pub fn give(&mut self, player: Player, path: Option<&str>) {
        if path.is_some() && !self.leads() {
            return self.say(
                "A movement leads what the right hand holds: pick that weapon, not what the \
                 left arm wears",
                true,
            );
        }
        let names: Vec<String> = self.table.rows.blows.keys().cloned().collect();
        let today = self.asked(&names).played(&player);
        let legs = today.legs.map(|i| self.set.clips[i].key.clone());
        let legs = legs.or_else(|| today.clip.is_none().then(|| PLANTED.to_string()));
        let rows = self.rows_for(&player, path, legs.as_deref());
        if rows == player.rows(&self.table.rows.plays) {
            self.look_at(player);
            return self.say("It plays that already", false);
        }
        self.keep();
        self.played_anew(&player, rows);
        let who = self.words_of_player(&player);
        let what = path.map_or("its recorded movement again".into(), |p| self.name_of(p));
        let held = match path {
            Some(_) => self.with_whom(&player),
            None => String::new(),
        };
        let words = format!("{who} plays {what} now{held}");
        let hidden = self.strikes().is_some_and(|m| m.hidden.is_some());
        match self.not_seen() {
            Some(why) => self.say(format!("{words}, but {why}"), hidden),
            None => self.say(words, false),
        }
    }

    /// The hips and the legs of another recorded movement under what is looked at; none: its
    /// own.
    pub fn set_legs(&mut self, legs: Option<&str>) {
        let player = self.player().filter(|p| !matches!(p.who, Who::Nobody(_)));
        let Some(player) = player else {
            return self.say("Pick who plays it first: the legs are the player's", true);
        };
        let path = self
            .strikes()
            .map(|m| m.name.clone())
            .filter(|n| !n.is_empty());
        let rows = self.rows_for(&player, path.as_deref(), legs);
        if rows == player.rows(&self.table.rows.plays) {
            return;
        }
        // (The bodies stay in the moment they are in: legs are compared.)
        let (moment, key) = (self.moment(), self.key);
        self.keep();
        self.played_anew(&player, rows);
        if self.counts() {
            self.key = key;
            self.seek(moment / blow::PHASES);
        }
    }

    /// Whether what is looked at plays what the game has it play.
    pub fn is_the_game_s(&self) -> bool {
        let player = self.player();
        player.is_none_or(|p| p.rows(&self.table.rows.plays) == self.game_of(&p))
    }

    /// The player that is looked at plays what the game has it play, on the legs it has.
    pub fn give_back(&mut self) {
        let Some(player) = self.player().filter(|_| !self.is_the_game_s()) else {
            return self.say("It plays what the game has it play", false);
        };
        self.keep();
        let rows = self.game_of(&player);
        self.played_anew(&player, rows);
        let who = self.words_of_player(&player);
        self.say(
            format!("{who} plays what the game has it play again"),
            false,
        );
    }
}

/// A movement made, named, taken away.
impl Desk {
    /// What a new movement would begin as, in words; or why there is none here.
    pub fn begins_as(&self) -> Result<String, &'static str> {
        const WORN: &str = "What the left arm wears has no movements of its own";
        if !self.leads() {
            return Err(WORN);
        }
        Ok(match self.what {
            What::Fist | What::Carry | What::Does(_) => {
                format!("a copy of the carry of {}", self.hold)
            }
            What::Guard => format!("a copy of the guard of {}", self.hold),
            What::Blow(_) => match self.strikes() {
                Some(m) if !m.name.is_empty() => format!("a copy of {}", self.name_of(&m.name)),
                Some(m) => format!("a copy, measured, of the {}", self.words_of_play(m)),
                None => return Err("Nothing is on the screen to copy"),
            },
        })
    }

    fn copied(&self) -> Option<BlowRow> {
        self.hold_row()?;
        let stance = match self.what {
            What::Fist | What::Carry | What::Does(_) => self.stance_row(false),
            What::Guard => self.stance_row(true),
            What::Blow(_) => {
                let m = self.strikes()?;
                let row = self.table.rows.blows.get(&m.name);
                return row.cloned();
            }
        }?;
        let key = KeyRow {
            t: 1.0,
            at: stance.at,
            to: stance.to,
            edge: stance.edge,
            turn: stance.turn,
            lean: 0.0,
            slide: 0.0,
        };
        Some(BlowRow {
            name: None,
            two: stance.two,
            keys: vec![key],
        })
    }

    /// A name as it stands on the bench: with a large letter before it, as everything here is
    /// called, and one space between its words.
    pub(super) fn spelled(name: &str) -> String {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut letters = name.chars();
        let first = letters.next().into_iter().flat_map(char::to_uppercase);
        first.chain(letters).collect()
    }

    /// What a movement would be called and its key, `but` for the one it is of: any letters, and
    /// a number behind a name that another movement has. The key has the letters it can.
    /// Whether it is another than the one that was written is told in words.
    fn named(&self, name: &str, but: Option<&str>) -> Result<Named, String> {
        let name = Self::spelled(name);
        if name.is_empty() {
            return Err("Write a name first: any letters".into());
        }
        let others = self.table.rows.blows.keys();
        let others: Vec<&String> = others.filter(|k| Some(k.as_str()) != but).collect();
        let called: Vec<String> = (others.iter())
            .map(|k| self.name_of(k).to_lowercase())
            .collect();
        // (Behind Swing 2 comes Swing 3, not Swing 2 2.)
        let numbered = |of: &str, mark: &str| {
            let of = of.to_string();
            let split = of.rsplit_once(mark);
            let split = split.and_then(|(of, n)| Some((of.to_string(), n.parse::<u32>().ok()?)));
            let (more, n) = split.unwrap_or((of.clone(), 1));
            let mark = mark.to_string();
            let more = (n.saturating_add(1)..).map(move |n| format!("{more}{mark}{n}"));
            std::iter::once(of).chain(more)
        };
        let mut names = numbered(&name, " ");
        let free = names.find(|n| !called.contains(&n.to_lowercase()));
        let free = free.unwrap_or(name.clone());
        let taken = match free == name {
            true => String::new(),
            false => format!("{name} is another movement's name. "),
        };
        let name = free;
        let lettered = |k: &String| k.contains(|c: char| c.is_ascii_lowercase());
        let key = Some(key_of(&name)).filter(lettered);
        let key = key.unwrap_or("movement".into());
        let free = numbered(&key, "_").find(|k| !others.contains(&k));
        Ok(Named {
            called: name,
            key: free.unwrap_or(key),
            taken,
        })
    }

    /// The name a row keeps beside its key: none where the key says it.
    fn beside(name: &str, key: &str) -> Option<String> {
        (words_of(key) != name).then(|| name.to_string())
    }

    /// A movement of his own, begun as a copy of what is on the screen. It is played by whom
    /// is looked at (a guard's copy by nobody yet: it was not the guard he meant to change).
    /// Whether it still has to be given to somebody.
    pub fn make(&mut self, name: &str) -> Result<bool, String> {
        self.make_with(name, None)
    }

    /// The same for the weapon on the screen alone, where a hold's plain blow is looked at: its
    /// own strike plays it.
    pub fn make_alone(&mut self, name: &str) -> Result<bool, String> {
        let shown = self.player();
        let alone = self.strike_alone();
        if let Some(own) = &alone {
            self.look_at(own.clone());
        }
        let made = self.make(name);
        if let (Err(_), Some(_), Some(shown)) = (&made, alone, shown) {
            self.look_at(shown);
        }
        made
    }

    /// The same, with the moments of a take in the place of the copied ones (and its word on
    /// the second hand, where it has one).
    pub(super) fn make_with(
        &mut self,
        name: &str,
        film: Option<(&BlowRow, Option<bool>)>,
    ) -> Result<bool, String> {
        self.begins_as()?;
        if self.table.rows.blows.len() >= limits::MAX_PATHS {
            let most = limits::MAX_PATHS;
            return Err(format!(
                "The game holds {most} movements: take one away first"
            ));
        }
        let Named { called, key, taken } = self.named(name, None)?;
        // (A recorded one is measured: how near the copy comes is told.)
        let near = self.movement().is_none().then(|| self.measured()).flatten();
        let row = near
            .as_ref()
            .map(|c| c.row.clone())
            .or_else(|| self.copied());
        let row = row.ok_or("This hold is carried by the body's own pose: nothing to copy")?;
        let row = BlowRow {
            name: Self::beside(&called, &key),
            two: film.and_then(|(_, two)| two).unwrap_or(row.two),
            keys: film.map_or(row.keys, |(film, _)| film.keys.clone()),
        };
        let player = match self.what {
            What::Blow(_) => self.player().filter(|p| !matches!(p.who, Who::Nobody(_))),
            _ => None,
        };
        let one = row.keys.len() == 1;
        self.keep();
        self.table.rows.blows.insert(key.clone(), row);
        match &player {
            Some(player) => {
                self.lay_now();
                let rows = self.rows_for(player, Some(&key), self.legs_now().as_deref());
                self.played_anew(player, rows);
            }
            None => {
                self.changed();
                self.list();
                self.show_loose(&key);
            }
        }
        let shape = match one {
            // (How near it is comes behind: there is one line for all of it.)
            _ if near.is_some() => "",
            true => ": one pose, held; put moments in and it moves",
            false => ": its moments can be moved, put in and taken out",
        };
        let whose = player.as_ref().map_or("Nobody plays it yet".into(), |p| {
            format!(
                "{} plays it now{}",
                self.words_of_player(p),
                self.with_whom(p)
            )
        });
        let near = near.map_or(String::new(), |c| {
            let bodies = self.shown().map(|b| words_of(&b.key));
            let mut far: Vec<String> = Vec::new();
            for (body, off) in bodies.iter().zip(c.off) {
                far.push(format!("{body} {}", off.words()));
            }
            let (lasts, far) = (c.lasts, far.join("; "));
            format!(" Its tip off the recorded one's, of {lasts:.2} s: {far}")
        });
        let hidden = self.strikes().is_some_and(|m| m.hidden.is_some());
        let whose = match self.not_seen().filter(|_| player.is_some()) {
            Some(why) => format!("{whose}, but {why}"),
            None => whose,
        };
        // (Whose it is stands above the picture too: it is what a long line may lose.)
        let words = match hidden || near.is_empty() {
            true => format!("{taken}{called} is made{shape}. {whose}.{near}"),
            false => format!("{taken}{called} is made{shape}.{near}. {whose}"),
        };
        self.say(words, hidden && player.is_some());
        Ok(player.is_none())
    }

    fn show_loose(&mut self, key: &str) {
        if let Some(i) = self.moves.iter().position(|m| m.name == key) {
            self.set_what(What::Blow(i));
        }
    }

    /// The movement that is looked at, when it is one of the table.
    pub fn movement(&self) -> Option<String> {
        let m = self.strikes()?;
        Some(m.name.clone()).filter(|n| !n.is_empty())
    }

    /// Why this movement keeps its name and its place: the game came with it.
    pub fn kept(&self, key: &str) -> Option<&'static str> {
        let theirs = !self.game_s && self.table.theirs.iter().any(|k| k == key);
        theirs.then_some("This movement is the game's own: make one of your own from it")
    }

    /// Another name. The key goes with it only while the movement is in no file yet: one that is
    /// saved keeps its own, so that whoever plays it is not touched by it.
    pub fn rename(&mut self, name: &str) -> Result<(), String> {
        let was = self
            .movement()
            .ok_or("No movement of the table is on the screen")?;
        if let Some(why) = self.kept(&was) {
            return Err(why.into());
        }
        let Named { called, key, taken } = self.named(name, Some(&was))?;
        if called == self.name_of(&was) {
            self.say(format!("{taken}It is called {called} already"), false);
            return Ok(());
        }
        let saved = self.table.saved.blows.contains_key(&was);
        let key = if saved { was.clone() } else { key };
        let player = self.player();
        self.keep();
        if let Some(mut row) = self.table.rows.blows.remove(&was) {
            row.name = Self::beside(&called, &key);
            self.table.rows.blows.insert(key.clone(), row);
        }
        for row in &mut self.table.rows.plays {
            if row.path.as_deref() == Some(&was) {
                row.path = Some(key.clone());
            }
        }
        if let Some(s) = &mut self.showing
            && s.keys.contains(&was)
        {
            s.keys.push(key.clone());
        }
        self.changed();
        self.list();
        match player.filter(|p| !matches!(p.who, Who::Nobody(_))) {
            Some(player) => self.look_at(player),
            None => self.show_loose(&key),
        }
        self.say(format!("{taken}It is called {called} now"), false);
        Ok(())
    }

    /// The movement that is looked at taken away; whoever played it plays what the game has
    /// it play.
    pub fn take_away(&mut self) {
        let Some(key) = self.movement() else {
            return self.say("No movement of the table is on the screen", true);
        };
        if let Some(why) = self.kept(&key) {
            return self.say(why, true);
        }
        let here = self.player().filter(|p| !matches!(p.who, Who::Nobody(_)));
        let players = self.players_of(&key);
        let called = self.name_of(&key);
        self.keep();
        self.table.rows.blows.remove(&key);
        for player in &players {
            let game = self.game_of(player);
            player.put(&mut self.table.rows.plays, game);
        }
        // (A row that is no blow's, cast's or guard's is the table's own business.)
        for row in &mut self.table.rows.plays {
            row.path.take_if(|p| *p == key);
        }
        self.changed();
        self.list();
        match here {
            Some(player) => self.look_at(player),
            None => self.set_what(What::Carry),
        }
        let who: Vec<String> = players.iter().map(|p| self.words_of_player(p)).collect();
        let words = match who.is_empty() {
            true => format!("{called} is taken away"),
            false => format!(
                "{called} is taken away; {} plays what the game has it play",
                who.join(", ")
            ),
        };
        self.say(format!("{words}. Undo brings it back"), false);
    }
}

/// The lists to pick from.
impl Desk {
    /// Everybody who can play a movement: what the weapon has first, then the abilities of
    /// other hands. What is written narrows it.
    pub fn who(&self, narrowed: &str) -> Vec<Line<Player>> {
        let hands = words_of(&self.weapon).to_lowercase();
        let mut out = Vec::new();
        for m in &self.moves {
            let own = m.player.ability().and_then(|key| {
                let known = self.abilities.iter().find(|a| a.key == key)?;
                known.is_of(&self.weapon).then_some(())
            });
            let of = match (&m.player.who, own) {
                (Who::Hold(_), _) => format!("all without their own, {}", self.hold),
                (Who::Nobody(_), _) => "your movement".into(),
                (_, Some(())) => format!("{}, {hands}", m.player.kind.words()),
                _ => continue,
            };
            let plays = match &m.player.who {
                Who::Nobody(_) => "nobody plays it".into(),
                _ => self.seldom(m),
            };
            out.push(Line {
                cells: [self.words_of_player(&m.player), of, plays],
                pick: m.player.clone(),
            });
        }
        let names: Vec<String> = self.table.rows.blows.keys().cloned().collect();
        let asked = self.asked(&names);
        let others = self.abilities.iter();
        let others = others.filter(|a| !a.retired && !a.guards && !a.is_of(&self.weapon));
        let mut others: Vec<_> = others.collect();
        others.sort_by_key(|a| (a.creature, !a.with.is_empty()));
        for a in others {
            let pick = Player {
                who: Who::Ability(a.key.clone()),
                kind: a.kind(),
            };
            let kind = a.kind().words();
            let of = match (a.creature, a.with.is_empty()) {
                (true, _) => format!("{kind}, a creature's"),
                (_, true) => format!("{kind}, with any weapon"),
                _ => {
                    let with: Vec<String> = a.with.iter().map(|w| words_of(w)).collect();
                    let with = with.join(", ").to_lowercase();
                    format!("{kind}, not {hands}: {with}")
                }
            };
            let m = asked.played(&pick);
            let plays = self.seldom(&m);
            out.push(Line {
                cells: [a.name.clone(), of, plays],
                pick,
            });
        }
        out.retain(|l| fits(narrowed, &l.cells));
        out
    }

    /// The movements the player can be given: its recorded one first.
    pub fn movements(&self, narrowed: &str) -> Vec<Line<Option<String>>> {
        let recorded = self.player().and_then(|p| {
            let rows = self.rows_for(&p, None, None);
            rows.first().map(|r| words_of(&r.clip))
        });
        let mut out = vec![Line {
            pick: None,
            cells: [
                format!("Recorded: {}", recorded.unwrap_or("its own".into())),
                "nothing of it is set here".into(),
                String::new(),
            ],
        }];
        for (key, row) in &self.table.rows.blows {
            let hands = if row.two { "two hands" } else { "one hand" };
            let moments = match row.keys.len() {
                1 => "a held pose".into(),
                n => format!("{n} moments"),
            };
            let who = self.played_by(key);
            out.push(Line {
                pick: Some(key.clone()),
                cells: [
                    self.name_of(key),
                    format!("{hands}, {moments}"),
                    match who.is_empty() {
                        true => "nobody plays it".into(),
                        false => who.join(", "),
                    },
                ],
            });
        }
        out.retain(|l| fits(narrowed, &l.cells));
        out
    }

    /// The recorded movements that can give the hips and the legs.
    pub fn legs(&self, narrowed: &str) -> Vec<Line<Option<String>>> {
        let own = self.strikes().and_then(|m| m.clip);
        let own = own.map_or("the body's own".into(), |i| {
            words_of(&self.set.clips[i].key)
        });
        let line = |pick: Option<&str>, name: String, note: &str| Line {
            pick: pick.map(str::to_string),
            cells: [name, note.to_string(), String::new()],
        };
        let mut out = vec![
            line(None, format!("Its own: {own}"), "as recorded"),
            line(Some(PLANTED), "Planted".into(), "standing still"),
        ];
        for clip in self.set.clips.iter().filter(|c| c.key != PLANTED) {
            let note = match (clip.mark(clip.strike), clip.looped) {
                (Some(_), _) => "strikes with it",
                (None, true) => "goes round",
                _ => "played through",
            };
            out.push(line(Some(&clip.key), words_of(&clip.key), note));
        }
        out.retain(|l| fits(narrowed, &l.cells));
        out
    }

    /// The next of the legs, or the one before.
    pub fn next_legs(&mut self, by: i32) {
        let all = self.legs("");
        let now = self.legs_now();
        let at = all.iter().position(|l| l.pick == now).unwrap_or(0) as i32;
        let to = (at + by).rem_euclid(all.len() as i32) as usize;
        let to = all[to].pick.clone();
        self.set_legs(to.as_deref());
    }
}

/// Whether every word written is in one of the cells.
pub(super) fn fits(narrowed: &str, cells: &[String]) -> bool {
    let all = cells.join(" ").to_lowercase();
    let mut words = narrowed.to_lowercase();
    words.make_ascii_lowercase();
    words.split_whitespace().all(|w| all.contains(w))
}

/// What the content's build would refuse: a hand where its weapon is not, or is not as thick as
/// its row says (`gm_model::grip::off_mesh`).
impl Desk {
    fn grip_of(&self, weapon: &str) -> Option<(&Grip, Shape)> {
        let hold = (self.table.of().iter()).find(|(_, all)| all.iter().any(|p| p == weapon))?;
        let row = self.table.rows.holds.get(hold.0)?;
        let shape = match row.shape.as_deref() {
            Some("plate") => Shape::Plate,
            Some("stock") => Shape::Stock,
            _ => Shape::Haft,
        };
        Some((self.set.grip_of(weapon)?, shape))
    }

    fn wrong_with(&self, weapon: &str) -> Vec<(bool, OffMesh)> {
        let grip = self.grip_of(weapon).map(|(grip, _)| *grip);
        grip.map_or(Vec::new(), |grip| self.wrong_as(weapon, weapon, &grip))
    }

    /// The same of a weapon held by another grip than its row's; `of`: whose grip that is.
    fn wrong_as(&self, of: &str, weapon: &str, grip: &Grip) -> Vec<(bool, OffMesh)> {
        let Some(((_, shape), model)) = self.grip_of(weapon).zip(self.meshes.get(weapon)) else {
            return Vec::new();
        };
        // (It goes over the weapon's whole mesh and is asked in every frame: once a grip.)
        let mut known = self.off.borrow_mut();
        match known.get(of) {
            Some((of, wrong)) if of == grip => wrong.clone(),
            _ => {
                let wrong = off_mesh(model, grip, shape);
                known.insert(of.to_string(), (*grip, wrong.clone()));
                wrong
            }
        }
    }

    /// What a hand holds that a pose of the weapon's own has at a place of its own, held by `grip`:
    /// said where the weapon is no haft for it there.
    pub(super) fn told_of_haft(&self, key: &str, grip: &Grip) -> Vec<(bool, String)> {
        let name = words_of(&self.weapon);
        let all = self.wrong_as(key, &self.weapon, grip).into_iter();
        all.map(|(second, off)| {
            let left = second != grip.left;
            let radius = match grip.second {
                Some(s) if second => s.radius,
                _ => grip.radius,
            };
            let words = match off {
                OffMesh::Thick(there) if there > radius => format!(
                    "The {name} is {:.0} cm thick here, and the hand closes round {:.0} cm: it is \
                     inside it. Slide it to where the {name} is thinner.",
                    there * 2.0 * CM,
                    radius * 2.0 * CM
                ),
                _ => format!(
                    "The {name} is too thin here, or beside the hand: it closes round nothing. Slide \
                     it to where it has the {name}."
                ),
            };
            (left, words)
        })
        .collect()
    }

    /// The same in words.
    pub(super) fn refused_of(&self, weapon: &str) -> Vec<String> {
        let name = words_of(weapon).to_lowercase();
        let radius = |second: bool| {
            let grip = self.grip_of(weapon).map(|(grip, _)| grip);
            let of = grip.map(|g| {
                if second {
                    g.second.map(|s| s.radius)
                } else {
                    Some(g.radius)
                }
            });
            of.flatten().unwrap_or(0.0)
        };
        let all = self.wrong_with(weapon).into_iter();
        all.map(|(second, off)| {
            let hand = if second {
                "the second hand"
            } else {
                "the hand"
            };
            match off {
                OffMesh::Nothing | OffMesh::Thick(..0.05) => {
                    format!("nothing of the {name} is where {hand} is")
                }
                OffMesh::Aside(off) => format!(
                    "{hand} is {:.0} cm beside the middle of the {name} there",
                    off * CM
                ),
                OffMesh::Thick(there) => {
                    let (there, said) = (there * 2.0 * CM, radius(second) * 2.0 * CM);
                    format!(
                        "the {name} is {there:.1} cm thick under {hand} and its number says \
                         {said:.1}: twice or half is the most"
                    )
                }
            }
        })
        .collect()
    }

    /// What stands in the way of the weapon that is looked at.
    pub fn refused_here(&self) -> Vec<String> {
        self.refused_of(&self.weapon)
    }

    /// What stands in the way of any weapon.
    pub fn refused_now(&self) -> Vec<String> {
        let all = self.table.of().values().flatten();
        all.flat_map(|weapon| self.refused_of(weapon)).collect()
    }

    /// Said when a number of the grip in the fist is set.
    pub(super) fn tell_refused(&mut self) {
        let mut all: Vec<String> = Vec::new();
        for weapon in self.weapons() {
            all.extend(self.refused_of(&weapon));
        }
        if let Some(first) = all.first() {
            self.say(format!("The game cannot be built like this: {first}"), true);
        }
    }

    /// Whether a thickness is what is wrong.
    pub fn thinks_wrong(&self) -> bool {
        let all = self.wrong_with(&self.weapon);
        all.iter()
            .any(|(_, off)| matches!(off, OffMesh::Thick(t) if *t > 0.05))
    }

    /// The thickness under either hand taken from the weapon itself.
    pub fn take_thickness(&mut self) {
        if !self.thinks_wrong() {
            return;
        }
        self.keep();
        // (How far about a hand the haft is looked for goes by the thickness: once more.)
        for _ in 0..4 {
            let wrong = self.wrong_with(&self.weapon);
            let Some(row) = self.table.rows.props.get_mut(&self.weapon) else {
                return;
            };
            for (second, off) in wrong {
                match off {
                    OffMesh::Thick(there) if second => row.radius2 = Some(tidy(there.min(8.0))),
                    OffMesh::Thick(there) => row.radius = tidy(there.min(8.0)),
                    _ => {}
                }
            }
            self.changed();
        }
        match self.refused_here().first() {
            Some(first) => self.say(format!("The game cannot be built like this: {first}"), true),
            None => self.say(
                "Its thickness is what the weapon has under the hands",
                false,
            ),
        }
    }
}
