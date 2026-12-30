//! A weapon's own movement that came out of a film (LOOK.md 6.9, "From the film"): his take, cut at
//! his two marks, is what goes on under the keys, and the keys correct it. The film and the body as
//! he was filmed stand beside the corrected one; another take can take the film's place under the
//! same keys; and where to look is proposed.

use gm_model::Pose;
use gm_model::clips::{Clip, ClipSet};
use gm_model::reach::Places;

use super::actions::Pick;
use super::bodies::{Body, CM, Doing, Drawn, Scene, share_of};
use super::desk::Desk;
use super::extremes::{apart, cut_of, extremes};
use super::film::{Film, Seen};
use super::hands::Stretches;
use super::joints::Joint;
use super::keying::{FILMED, Part, as_file};
use super::moves::Move;
use super::panel::words_of;
use super::plays::Kind;
use super::posed::{Base, Cut, MOST, Posed, STEP, Stop, on_frame, same};
use super::shelf::{day_of, film_of};
use super::take::{Either, either, folder_in};
use super::whole::Whole;
use super::whose::capital;

/// So many poses are proposed, none nearer to another than so many frames, and none where the film
/// is within so many centimetres of what lies between the others.
const PICKS: (usize, usize, f32) = (8, 6, 4.0);
/// In a movement as short as this the frames between them are half as many, seconds.
const SHORT: f32 = 1.2;
/// A pose that is played for less than this is hardly seen, frames of the game.
const SEEN: f32 = 2.0;
/// Two poses so near are one, centimetres.
const ONE: f32 = 0.5;

/// What is seen with the corrected body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum With {
    /// As he was filmed, dim, in the same place.
    #[default]
    Ghost,
    /// The same, beside it.
    Beside,
    /// What the game plays today, beside it.
    Game,
    Nothing,
}

/// The film under the movement on the screen, or why it cannot be shown.
pub struct Under {
    folder: String,
    film: Result<(Whole, Film, (u32, u32)), String>,
}

/// What the game plays of an action, by the action's name.
pub type Today = (String, Result<(ClipSet, Move), String>);

/// What an opened take gives between its marks.
struct CutOut {
    clip: Clip,
    from: f32,
    when: Vec<(f32, f32)>,
    places: Places,
}

/// What the button on an opened take does.
#[derive(Clone, Debug, PartialEq)]
pub enum Makes {
    /// The weapon has none of its own of this yet; the button's words.
    New(String),
    /// It has one that came of a film: this one goes under the same keys, so many of them his.
    Instead(usize),
    /// It has one that did not: so many keys of his would be thrown away.
    Anew(usize),
    /// This very cut is under the keys already.
    There,
}

/// The film beside the corrected body.
impl Desk {
    /// The film of the movement that is on the screen is read, once.
    pub(super) fn look_for_film(&mut self) {
        let cut = self.posed().and_then(|p| p.cut.clone());
        let Some(cut) = cut else {
            return;
        };
        if self.under.as_ref().is_some_and(|u| u.folder == cut.folder) {
            return;
        }
        let dir = folder_in(self.table.path(), &cut.folder);
        let read = || -> Result<_, String> {
            let Either::Whole(take) = either(&dir, &self.table.rows.blows)? else {
                return Err(format!("{} has no body in it any more", cut.folder));
            };
            let mut film = Film::default();
            let size = film.at(&take.dir, 0)?.size;
            Ok((*take, film, size))
        };
        let film = read();
        self.under = Some(Under {
            folder: cut.folder,
            film,
        });
    }

    fn under(&self) -> Option<(&Cut, &Under)> {
        let cut = self.posed()?.cut.as_ref()?;
        let under = self.under.as_ref().filter(|u| u.folder == cut.folder)?;
        Some((cut, under))
    }

    /// The film's take and the size of its pictures, where it is beside the body.
    pub(super) fn film_under(&self) -> Option<(&Whole, (u32, u32))> {
        let (_, under) = self.under().filter(|_| self.posing.film)?;
        let (take, _, size) = under.film.as_ref().ok()?;
        Some((take, *size))
    }

    /// Why the movement's film is not there.
    pub fn film_is_gone(&self) -> Option<&str> {
        self.under()?.1.film.as_ref().err().map(String::as_str)
    }

    /// It has a film that can be seen.
    pub fn has_film(&self) -> bool {
        self.under().is_some_and(|(_, u)| u.film.is_ok())
    }

    /// The picture for the second of the movement that the body is in.
    pub(super) fn picture_under(&mut self) -> Option<(usize, Seen)> {
        self.look_for_film();
        let t = self.posed()?.cut.as_ref()?.from + self.t;
        self.film_under()?;
        let (take, film, _) = self.under.as_mut()?.film.as_mut().ok()?;
        let frame = take.frame_of(t);
        Some((frame, film.at(&take.dir, frame)))
    }

    /// Where the film had his hands on the weapon.
    fn film_s_hands(&self) -> Option<Places> {
        let (take, ..) = self.under()?.1.film.as_ref().ok()?;
        Some(self.places_in(take))
    }

    /// Where the film had that hand, centimetres from the weapon's foot, and whether it is there.
    pub fn place_as_filmed(&self, left: bool) -> Option<(f32, bool)> {
        let was = self.film_s_hands()?.of(left)?;
        let now = self.posed()?.places.of(left);
        let there = now.is_some_and(|now| (now - was).abs() < 0.02);
        Some(((was - self.grip_in_hand().outline.lo) * CM, there))
    }

    /// From when to when the left hand is on the weapon, where the film says it.
    pub fn words_of_both(&self) -> Option<String> {
        let posed = self.posed().filter(|p| p.both && !p.when.is_empty())?;
        let end = self.long().0;
        let each = posed
            .when
            .iter()
            .map(|(from, to)| format!("{:.2} to {:.2} s", from.max(0.0), to.min(end)));
        let each: Vec<String> = each.collect();
        Some(format!(
            "The left hand is on it from {}, as in the film.",
            each.join(" and ")
        ))
    }

    /// The hand back there.
    pub fn hand_as_filmed(&mut self, left: bool) {
        let place = self.film_s_hands().and_then(|p| p.of(left));
        let Some(place) = place else { return };
        self.keep();
        self.change_pose(Joint::Slide(left), |tied, was| tied.slid(was, left, place));
    }

    /// The movement on the screen without any key of his: as he was filmed.
    fn bare_of(&self, posed: &Posed) -> Posed {
        let hands = self.film_s_hands();
        Posed {
            keys: vec![Stop::default()],
            aside: Vec::new(),
            places: hands.unwrap_or(posed.places),
            ..posed.clone()
        }
    }

    /// The body that is seen with the corrected one.
    pub fn companion(&self) -> Option<Drawn> {
        self.companion_at(self.t)
    }

    pub(super) fn companion_at(&self, t: f32) -> Option<Drawn> {
        let posed = self.posed().filter(|p| p.cut.is_some())?;
        if !self.single() || self.alone() {
            return None;
        }
        let body = self.shown()[1];
        match self.posing.with {
            With::Nothing => None,
            With::Game => self.game_s_own(t),
            with => {
                let bare = self.bare_of(posed);
                let acts = self.acts_of(&bare)?;
                let scene = Scene {
                    doing: Doing::Acts(&acts),
                    running: false,
                    ..self.scene(false)
                };
                let drawn = scene.pose(body, t, 0.0);
                if with == With::Beside {
                    return Some(drawn);
                }
                let now = self.scene(false).pose(body, t, 0.0);
                let far = apart(body, (&drawn.held, &drawn.pose), (&now.held, &now.pose));
                (far.0 > ONE).then_some(drawn)
            }
        }
    }

    /// It stands beside the body, and not in its place.
    pub fn stands_beside(&self) -> bool {
        let film = self.posed().is_some_and(|p| p.cut.is_some());
        let beside = matches!(self.posing.with, With::Beside | With::Game);
        film && beside && self.single() && !self.alone()
    }

    /// Who that is.
    pub fn words_of_companion(&self) -> &'static str {
        match self.posing.with {
            With::Game => "The game's, today",
            _ => "As you were filmed",
        }
    }

    /// The game's own at the moment of the skill that the body is in.
    fn game_s_own(&self, t: f32) -> Option<Drawn> {
        let body = self.shown()[1];
        if let Some(does) = self.done() {
            let scene = Scene {
                doing: Doing::Does(does),
                running: false,
                ..self.scene(false)
            };
            let share = t / self.long().0.max(STEP);
            return Some(scene.pose(body, self.once(does, body) * share, 0.0));
        }
        let (_, game) = self.today.as_ref()?;
        let (set, played) = game.as_ref().ok()?;
        let scene = Scene {
            set,
            arms: &self.arms,
            doing: Doing::Strikes(played),
            running: false,
        };
        Some(scene.pose(body, self.game_second(t).min(played.stop), 0.0))
    }

    /// Who is seen with it; what the game plays is laid once it is asked for.
    pub fn see_with(&mut self, with: With) {
        self.posing.with = with;
        self.look_for_today();
    }

    pub(super) fn look_for_today(&mut self) {
        let name = self.name_here();
        let known = self.today.as_ref().is_some_and(|(of, _)| *of == name);
        if self.posing.with != With::Game || known || self.done().is_some() || !self.poses() {
            return;
        }
        let skill = self.strikes().and_then(|m| m.player.ability());
        let game: Result<(ClipSet, Move), String> = self.game_plays(skill);
        if let Err(why) = &game {
            self.say(why.clone(), true);
        }
        self.today = Some((name, game));
    }

    /// G on such a movement: the game's own beside it, or gone again.
    pub fn sees_the_game(&mut self) {
        if self.posed().is_none_or(|p| p.cut.is_none()) {
            let words = "What the game plays stands beside a movement that came out of a film. Here hold X: \
                         it shows yours as it was saved";
            return self.say(words, false);
        }
        let with = match self.posing.with {
            With::Game => With::Ghost,
            _ => With::Game,
        };
        self.see_with(with);
    }

    /// Whose the pose at the cursor is, the film's or his, and how far the two are apart.
    pub fn words_of_here(&self) -> Option<String> {
        let posed = self.posed()?;
        let Base::File(..) = posed.base else {
            return None;
        };
        let whose = match posed.cut {
            Some(_) => "the film",
            None => "the game's movement",
        };
        // (Of his own keys: what the bench laid over them is said beside it.)
        let his = Posed {
            aside: Vec::new(),
            ..posed.clone()
        };
        let (cm, what) = self.far_from_under(&his, self.t)?;
        let far = format!("{cm:.0} cm from {whose} at the {what}");
        let bench = self.far_by_the_bench(posed, &his);
        let words = match self.stop_here() {
            Some(i) if posed.keys[i].is_bare() => format!(
                "Key {} changes nothing yet: here it is {whose}. Drag a point and it is your \
                 correction.",
                i + 1
            ),
            Some(i) => format!("Key {} is your correction: {far}.", i + 1),
            None if cm < ONE => {
                format!("Here it is {whose}, as it was: none of your keys reaches here.")
            }
            None => format!("Here {whose} is on its way to or from a key of yours: {far}."),
        };
        Some(words + &bench)
    }

    /// How far what the bench laid over his keys moves the body from them at the cursor.
    fn far_by_the_bench(&self, posed: &Posed, his: &Posed) -> String {
        let body = self.posed_body();
        let own = self.grip_in_hand();
        let both = self
            .seen_at(body, &own, posed, self.t)
            .zip(self.seen_at(body, &own, his, self.t));
        let both = both.filter(|_| !posed.aside.is_empty());
        let far =
            both.map(|(now, was)| apart(body, (now.1.held(), &now.0), (was.1.held(), &was.0)));
        match far {
            Some((cm, what)) if cm >= ONE => format!(
                " The bench's green keys move it {cm:.0} cm more at the {what}, out of the body."
            ),
            _ => String::new(),
        }
    }

    /// How far the movement is at a second from what lies under its keys.
    fn far_from_under(&self, posed: &Posed, t: f32) -> Option<(f32, &'static str)> {
        let body = self.posed_body();
        let own = self.grip_in_hand();
        let (now, held) = self.seen_at(body, &own, posed, t)?;
        let (under, was) = self.seen_at(body, &own, &self.bare_of(posed), t)?;
        Some(apart(body, (held.held(), &now), (was.held(), &under)))
    }

    /// The key at the cursor changes nothing any more.
    pub fn clear_key(&mut self) {
        let (Some(at), Some(mut posed)) = (self.stop_here(), self.posed().cloned()) else {
            return;
        };
        self.posing.lets_go();
        self.keep();
        posed.keys[at] = Stop {
            t: posed.keys[at].t,
            ease: posed.keys[at].ease,
            ..Stop::default()
        };
        self.put_posed(posed);
        self.say(
            format!(
                "Key {} changes nothing again: what lies under it is seen",
                at + 1
            ),
            false,
        );
    }
}

/// A take made the weapon's own.
impl Desk {
    /// The action the open take is for, and whether it can be its movement.
    fn made_of_take(&self) -> Result<super::actions::Action, String> {
        let take = &self.acted().ok_or("No take is open")?.take;
        let action = take.skill.as_deref().ok_or(
            "This take does not say what it is of. A movement is made for an action, so that it has \
             its times: give it to one",
        )?;
        self.takes_a_film(&self.weapon, action)
    }

    /// The line of the list that the take is made the movement of, with the weapon in the hands.
    pub fn line_here(&self) -> Option<String> {
        self.made_of_take().ok().map(|a| a.name)
    }

    /// That line put on the bench.
    pub fn open_line(&mut self, name: &str) {
        let weapon = self.weapon.clone();
        if let Some(a) = self.action_named(&weapon, name) {
            self.open_action(&weapon, &a.pick);
        }
    }

    /// What the button on an opened take makes, or why it makes nothing.
    pub fn makes_of_take(&self) -> Result<Makes, String> {
        let a = self.made_of_take()?;
        let Some(own) = self.table.rows.poses.get(&a.name) else {
            let action = a.name.clone();
            let action = match &a.pick {
                Pick::Plays(p) => p.ability().map_or(action, str::to_string),
                Pick::Does(does) => self.word_of(*does),
                _ => action,
            };
            let does = self.words_of_action(&self.weapon, &action);
            return Ok(Makes::New(format!(
                "Make it the {}'s own {does}",
                words_of(&self.weapon)
            )));
        };
        let his = own.keys.iter().filter(|k| !k.is_bare()).count();
        if own.cut.is_none() {
            // (Whole poses are his work, all of them.)
            let whole = own.base == Base::Nothing;
            return Ok(Makes::Anew(if whole { own.keys.len() } else { his }));
        }
        // (By where it was cut, and not by its frames: the hands are steadied in them.)
        let there = self.cut_out().is_some_and(|c| {
            let long = matches!(&own.base, Base::File(_, clip) if clip.frames() == c.clip.frames());
            let from = own.cut.as_ref().is_some_and(|o| {
                let folder = self.acted().map(|a| a.folder());
                folder.as_ref() == Some(&o.folder) && (o.from - c.from).abs() < 1e-3
            });
            long && from
        });
        Ok(match there {
            true => Makes::There,
            false => Makes::Instead(his),
        })
    }

    /// Two places in units, out of a take's centimetres from the weapon's foot.
    fn places_in(&self, take: &Whole) -> Places {
        let o = self.grip_in_hand().outline;
        let place = |cm: f32| (o.lo + cm / CM).clamp(o.lo, o.hi.max(o.lo));
        let tidy = |v: f32| (v * 100.0).round() / 100.0;
        let hands = take.hands.filter(|_| !take.both.is_empty());
        hands.map_or(Places::default(), |(right, left)| Places {
            right: Some(tidy(place(right))),
            left: Some(tidy(place(left))),
            ..Places::default()
        })
    }

    /// The open take from its start mark to its end mark, frame by frame as it was read: nothing is
    /// drawn anew between two frames of it.
    fn cut_out(&self) -> Option<CutOut> {
        let take = &self.acted()?.take;
        let fps = f32::from(take.clip.fps);
        let end = take.clip.frames() - 1;
        let at = |t: f32| ((t * fps).round().max(0.0) as usize).min(end);
        let first = at(take.marks.0).min(end.saturating_sub(4));
        let last = at(take.marks.1).max(first + 4).min(end);
        let from = first as f32 / fps;
        let clip = take.clip.cut(first, last);
        // (What of it is within the cut, or on its way there.)
        let tidy = |t: f32| ((t - from) * 1e3).round() / 1e3;
        let when = take.both.iter().map(|(a, b)| (tidy(*a), tidy(*b)));
        let long = clip.seconds();
        Some(CutOut {
            when: when.filter(|(a, b)| *b > -0.2 && *a < long + 0.2).collect(),
            from: ((from * 1e4).round()) / 1e4,
            places: self.places_in(take),
            clip,
        })
    }

    /// Where the weapon cuts in what an opened take gives, seconds of the cut: a guess, by its
    /// fastest moment.
    fn guessed_marks(&self, cut: &CutOut, cast: bool) -> [f32; 2] {
        let fps = f32::from(cut.clip.fps);
        let frames = 0..cut.clip.frames();
        let tips = frames.filter_map(|i| {
            let drawn = self.acting(false, cut.from + i as f32 / fps)?;
            Some(self.end_of(&drawn))
        });
        let tips: Vec<_> = tips.collect();
        let (from, to, fastest) = cut_of(&tips);
        let from = if cast { fastest } else { from };
        let long = cut.clip.seconds();
        let strike = (from as f32 / fps).clamp(STEP, long - 3.0 * STEP);
        let rest = (to as f32 / fps).clamp(strike + 2.0 * STEP, long - STEP);
        [on_frame(strike), on_frame(rest)]
    }

    /// The open take is the movement under the keys of the weapon's own from here on. `keeping`:
    /// under those that are there, each at its share of the movement; else under none.
    pub fn make_of_take(&mut self, keeping: bool) {
        self.posing.asks = None;
        let a = match self.made_of_take() {
            Ok(a) => a,
            Err(why) => return self.say(why, true),
        };
        let folder = self.acted().map_or(String::new(), |a| a.folder());
        let Some(cut) = self.cut_out() else { return };
        let was = self.table.rows.poses.get(&a.name).cloned();
        let was = was.filter(|w| keeping && w.cut.is_some());
        let player = match &a.pick {
            Pick::Plays(p) => Some(p.clone()),
            _ => None,
        };
        let cast = player.as_ref().is_some_and(|p| p.kind == Kind::Cast);
        let marks = player.map(|_| self.guessed_marks(&cut, cast));
        let old_places = was.as_ref().and_then(|w| self.film_s_places(w));
        self.three[1] = self.actor.unwrap_or(self.three[1]);
        let (weapon, body) = (self.weapon.clone(), self.three[1]);
        self.close_take();
        self.run(false);
        self.open_action(&weapon, &a.pick);
        let (clip, steadied) = self.cut_steadied(&cut, &self.bodies[body], marks);
        let mut posed = Posed {
            base: as_file(&filmed_name(&a.name), &clip),
            steadied,
            both: !cut.when.is_empty() && self.holds_two(),
            places: cut.places,
            when: cut.when,
            cut: Some(Cut {
                folder: folder.clone(),
                from: cut.from,
            }),
            marks,
            keys: Vec::new(),
            long: 0.0,
            ..self.bare(&self.bodies[body])
        };
        let Some(was) = was else {
            posed.keys = vec![Stop::default()];
            let posed = self.with_proposed(posed);
            self.begins_as_this(posed);
            return self.told_of_made();
        };
        // (Where he slid a hand along the weapon himself, that stays his.)
        if old_places.is_none_or(|p| p != was.places) {
            // (The new film has the right hand where it was filmed.)
            let filmed = posed.places.right;
            posed.places = was.places;
            posed.stays_on.clone_from(&was.stays_on);
            posed.places.taken =
                filmed.filter(|p| was.places.stays && Some(*p) != was.places.right);
        }
        posed.both &= was.both;
        let lost = self.keys_onto(&was, &mut posed);
        // (The hollow ones are of the new film's own poses.)
        let posed = self.with_proposed(posed);
        let mut words = self.words_of_kept(&posed, lost);
        if !was.aside.is_empty() {
            words += " The bench's green keys were found for the other film and are gone: press Move \
                      the weapon out again.";
        }
        let his = posed.keys.iter().find(|k| !k.is_bare()).map(|k| k.t);
        self.begins_as_this(posed);
        self.stand_at(his.unwrap_or(0.0));
        self.say(words, false);
    }

    /// What was cut out of a film with neither hand turning over in it.
    fn cut_steadied(
        &self,
        cut: &CutOut,
        body: &Body,
        marks: Option<[f32; 2]>,
    ) -> (Clip, Stretches) {
        let both = !cut.when.is_empty() && self.holds_two();
        let fps = f32::from(cut.clip.fps);
        let on = |i: usize| share_of(&cut.when, i as f32 / fps);
        let on: Vec<f32> = (0..cut.clip.frames()).filter(|_| both).map(on).collect();
        self.steadied(&cut.clip, body, cut.places, &on, marks, false)
    }

    /// Where the film of a movement had his hands, if it can be read still.
    fn film_s_places(&self, posed: &Posed) -> Option<Places> {
        let dir = folder_in(self.table.path(), &posed.cut.as_ref()?.folder);
        match either(&dir, &self.table.rows.blows).ok()? {
            Either::Whole(take) => Some(self.places_in(&take)),
            Either::Path(_) => None,
        }
    }

    fn told_of_made(&mut self) {
        let name = capital(&self.name_of_posed(&self.pose_key().unwrap_or_default()));
        let marks = self.posed().and_then(|p| p.marks);
        let words = match marks {
            Some([strike, _]) => {
                self.stand_at(strike);
                let guess = match self.is_a_cast() {
                    true => {
                        "The gold mark is a guess, the weapon's fastest moment: put it where the \
                             spell leaves"
                    }
                    false => {
                        "The gold marks are a guess, by the weapon's fastest moment: put them \
                              where it cuts"
                    }
                };
                format!(
                    "{name} is your film now. {guess}. The hollow diamonds are its most extreme poses \
                     and change nothing until you drag there"
                )
            }
            None => format!(
                "{name} is your film now. The hollow diamonds are its most extreme poses and change \
                 nothing until you drag there"
            ),
        };
        self.say(words, false);
    }

    /// The keys of one laid over another film: of the same film by its own seconds, of another each
    /// at its share of the part it is in. How many of his do not lie in it any more.
    fn keys_onto(&self, was: &Posed, now: &mut Posed) -> usize {
        let secs = |p: &Posed| match &p.base {
            Base::File(_, clip) => clip.seconds(),
            _ => p.long,
        };
        let (old, new) = (secs(was), secs(now));
        let shift = match (&was.cut, &now.cut) {
            (Some(a), Some(b)) if film_of(&a.folder) == film_of(&b.folder) => Some(a.from - b.from),
            _ => None,
        };
        let stops = |p: &Posed, long: f32| match p.marks {
            Some([strike, rest]) => vec![0.0, strike, rest, long],
            None => vec![0.0, long],
        };
        if let (Some(by), Some(marks)) = (shift, was.marks) {
            // (It is the same blow, cut elsewhere: the marks he set are on it still.)
            let marks = marks.map(|t| on_frame(t + by));
            if marks[0] >= STEP && marks[0] < marks[1] && marks[1] <= new - STEP {
                now.marks = Some(marks);
            }
        }
        let (from, to) = (stops(was, old), stops(now, new));
        let place = |t: f32| match shift {
            Some(by) => t + by,
            None => {
                let i = from.partition_point(|s| *s <= t).clamp(1, from.len() - 1);
                let share = (t - from[i - 1]) / (from[i] - from[i - 1]).max(STEP);
                to[i - 1] + (to[i] - to[i - 1]) * share.clamp(0.0, 1.0)
            }
        };
        let (mut keys, mut lost) = (Vec::<Stop>::new(), 0);
        for key in &was.keys {
            let t = on_frame(place(key.t));
            let his = !key.is_bare();
            if t < -STEP * 0.5 || t > new + STEP * 0.5 {
                lost += usize::from(his);
                continue;
            }
            let mut key = key.clone();
            key.t = on_frame(t.clamp(0.0, new));
            if let Some(before) = keys.last().filter(|k| k.t > key.t - STEP * 0.5) {
                // (Two on one frame: his before one that changes nothing.)
                match (before.is_bare(), his) {
                    (true, _) => {
                        key.t = before.t;
                        keys.pop();
                    }
                    (_, false) => continue,
                    _ if before.t + STEP <= new => key.t = on_frame(before.t + STEP),
                    _ => {
                        lost += 1;
                        continue;
                    }
                }
            }
            keys.push(key);
        }
        if keys.is_empty() {
            keys.push(Stop::default());
        }
        now.keys = keys;
        lost
    }

    /// Which of his keys are there still, and how far each is from the film that is under it now.
    fn words_of_kept(&self, posed: &Posed, lost: usize) -> String {
        const NAMED: usize = 4;
        let his = posed.keys.iter().enumerate().filter(|(_, k)| !k.is_bare());
        let far = his.filter_map(|(i, k)| {
            let (cm, what) = self.far_from_under(posed, k.t)?;
            Some(format!("key {}: {cm:.0} cm ({what})", i + 1))
        });
        let far: Vec<String> = far.collect();
        let lost = match lost {
            0 => String::new(),
            1 => {
                " One key of yours lies outside of it now and is gone: Undo brings all back.".into()
            }
            n => format!(
                " {n} keys of yours lie outside of it now and are gone: Undo brings all back."
            ),
        };
        if far.is_empty() {
            return format!("This take is under it now. None of your keys changes anything.{lost}");
        }
        let more = match far.len() > NAMED {
            true => format!(" and {} more", far.len() - NAMED),
            false => String::new(),
        };
        format!(
            "This take is under your keys now. How far each is from the new film: {}{more}.{lost}",
            far[..far.len().min(NAMED)].join(", ")
        )
    }

    /// The film of the movement on the screen opened as the take it is: to cut it elsewhere, or to
    /// pick another.
    pub fn open_take_under(&mut self) {
        let folder = self
            .posed()
            .and_then(|p| Some(p.cut.as_ref()?.folder.clone()));
        if let Some(folder) = folder {
            self.open_shelved(&folder);
        }
    }

    /// `your film of 28 Dec 21:04, from 0.53 to 5.10 s of it`.
    pub fn words_of_cut(&self) -> Option<String> {
        let posed = self.posed()?;
        let cut = posed.cut.as_ref()?;
        let when = day_of(&cut.folder).map_or(cut.folder.clone(), |d| d.1);
        let to = cut.from + self.long().0;
        Some(format!(
            "your film of {when}, from {:.2} to {to:.2} s of it",
            cut.from
        ))
    }
}

fn filmed_name(key: &str) -> String {
    format!("{key}{FILMED}")
}

/// Where to look.
impl Desk {
    /// Keys can be proposed here: there is a movement under them, and it has an end.
    pub fn can_propose(&self) -> bool {
        self.moves_by_hand()
            && self
                .posed()
                .is_some_and(|p| matches!(p.base, Base::File(..)))
    }

    /// Hollow keys at the most extreme poses of what lies under them; every key of his stays, and
    /// so do those beside it, up to which it reaches.
    fn with_proposed(&self, mut posed: Posed) -> Posed {
        let Base::File(_, base) = posed.base.clone() else {
            return posed;
        };
        let body = self.posed_body();
        let last = (base.seconds() / STEP).round() as usize;
        let poses: Vec<Pose> = (0..=last)
            .map(|i| base.sample(i as f32 * STEP, body.hips()))
            .collect();
        let n = posed.keys.len();
        let bare = |i: usize| posed.keys.get(i).is_none_or(Stop::is_bare);
        let stays = |i: usize| !(bare(i) && bare(i + 1) && (i == 0 || bare(i - 1)));
        let mut kept: Vec<Stop> = (0..n)
            .filter(|i| stays(*i))
            .map(|i| posed.keys[i].clone())
            .collect();
        // (Its start and its end always have one: a correction beside them ends there.)
        for t in [0.0, on_frame(last as f32 * STEP)] {
            let reached = match t == 0.0 {
                true => kept.first().is_some_and(|k| !k.is_bare()),
                false => kept.last().is_some_and(|k| !k.is_bare()),
            };
            if !reached && kept.iter().all(|k| !same(k.t, t)) {
                let at = if t == 0.0 { 0 } else { kept.len() };
                kept.insert(
                    at,
                    Stop {
                        t,
                        ..Stop::default()
                    },
                );
            }
        }
        let frame = |t: f32| (t / STEP).round() as usize;
        let fixed: Vec<usize> = kept.iter().map(|k| frame(k.t)).collect();
        let free = |f: usize| {
            let at = fixed.partition_point(|k| *k < f);
            let still = |i: Option<usize>| i.and_then(|i| kept.get(i)).is_none_or(Stop::is_bare);
            still(at.checked_sub(1)) && still(Some(at))
        };
        let (most, gap, near) = PICKS;
        let gap = if base.seconds() < SHORT { gap / 2 } else { gap };
        let most = most.min(MOST.saturating_sub(kept.len()));
        let grip = self.grip_in_hand();
        let picks = extremes((body, &grip), &poses, &fixed, free, (most, gap, near));
        kept.extend(picks.into_iter().map(|f| Stop {
            t: on_frame(f as f32 * STEP),
            ..Stop::default()
        }));
        kept.sort_by(|a, b| a.t.total_cmp(&b.t));
        posed.keys = kept;
        posed
    }

    /// *Propose keys*.
    pub fn propose_keys(&mut self) {
        let Some(was) = self.posed().cloned().filter(|_| self.can_propose()) else {
            return;
        };
        let now = self.with_proposed(was.clone());
        let hollow = now.keys.iter().filter(|k| k.is_bare()).count();
        self.posing.lets_go();
        if now != was {
            self.keep();
            self.put_posed(now);
        }
        self.say(
            format!(
                "{hollow} hollow diamonds stand where its poses are the most extreme. They change \
                 nothing: press one, drag a point, and that pose is yours"
            ),
            false,
        );
    }
}

/// The skill's time.
impl Desk {
    /// Each part of it as it was filmed (or set) and as it is played, seconds.
    pub(super) fn parts_of_time(&self) -> Option<Vec<(&'static str, f32, f32)>> {
        let act = self.strikes()?.act;
        let [strike, rest] = self.posed()?.marks?;
        if self.is_a_cast() {
            return Some(vec![("until the spell leaves", strike, act.windup)]);
        }
        Some(vec![
            ("wind-up", strike, act.windup),
            ("cut", rest - strike, act.active),
            ("after it", self.long().0 - rest, act.recover),
        ])
    }

    /// How its parts come to the skill's own times, in a line.
    pub fn words_of_times(&self) -> String {
        let Some(parts) = self.parts_of_time() else {
            return String::new();
        };
        let yours = match self.posed().is_some_and(|p| p.cut.is_some()) {
            true => "filmed",
            false => "yours",
        };
        let all: (f32, f32) = parts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.1, a.1 + p.2));
        let each = parts
            .iter()
            .map(|(name, his, game)| match (his - game).abs() < 0.02 {
                true => format!("{name} {game:.2} s"),
                false => format!("{name} {yours} {his:.2} s, played {game:.2}"),
            });
        let each: Vec<String> = each.collect();
        let whole = match parts.len() {
            1 => String::new(),
            _ if (all.0 - all.1).abs() < 0.02 => String::new(),
            _ => format!(" In all {yours} {:.1} s, played {:.1}.", all.0, all.1),
        };
        let marks = match parts.len() {
            1 => "Drag its gold mark to where it leaves.",
            _ => "Drag the two gold marks to where it cuts.",
        };
        format!(
            "Play keeps the skill's own time, as the game would: {}.{whole} {marks}",
            each.join("; ")
        )
    }

    /// What of it goes by too fast to be seen, and what the game never shows; none where all is
    /// well.
    pub fn told_of_haste(&self) -> Option<String> {
        self.strikes()?;
        let posed = self.posed().filter(|p| p.marks.is_some())?;
        let end = self.long().0;
        let shown = self.second_in_game(self.game_long());
        let game = |t: f32| self.game_second(t.min(shown));
        let mut short = Vec::new();
        for (i, key) in posed.keys.iter().enumerate() {
            let (Some(before), Some(after)) = (i.checked_sub(1), posed.keys.get(i + 1)) else {
                continue;
            };
            if key.t > shown - STEP {
                continue;
            }
            let lasts = (game(after.t) - game(posed.keys[before].t)) * 0.5 * 60.0;
            // (What rounds to it is it.)
            if lasts < SEEN - 0.05 {
                short.push((i + 1, lasts));
            }
        }
        let fast = match short.len() {
            0 => None,
            1 => Some(format!(
                "Too fast to be seen: played, the pose of key {} lasts {:.1} frames.",
                short[0].0, short[0].1
            )),
            _ => {
                let least = short.iter().map(|s| s.1).fold(f32::MAX, f32::min);
                let keys: Vec<String> = short.iter().map(|s| s.0.to_string()).collect();
                Some(format!(
                    "Too fast to be seen: played, the poses of keys {} last under 2 frames, one of \
                     them {least:.1}.",
                    keys.join(", ")
                ))
            }
        };
        let gone = (end - shown > 0.1).then(|| {
            let why = match self.is_a_cast() {
                true => "once the spell has left the game goes on at your own pace",
                false => "the game plays what comes after the cut at most twice as fast",
            };
            format!(
                "The last {:.1} s are never seen: {why}, and is over by then.",
                end - shown
            )
        });
        let words: Vec<String> = [fast, gone].into_iter().flatten().collect();
        (!words.is_empty()).then(|| words.join(" "))
    }

    /// Some of it is over in the game before it is shown, and can be cut off.
    pub fn has_an_unseen_end(&self) -> bool {
        let film = self.posed().is_some_and(|p| p.cut.is_some());
        film && self.long().0 - self.second_in_game(self.game_long()) > 0.1
    }

    /// The take ends where the game leaves the movement: what is never seen is cut off.
    pub fn end_where_it_is_left(&mut self) {
        let shown = on_frame(self.second_in_game(self.game_long()));
        let Some(mut posed) = self.posed().cloned() else {
            return;
        };
        let Base::File(_, base) = &posed.base else {
            return;
        };
        let last = (shown * f32::from(base.fps)).ceil() as usize;
        if last + 1 >= base.frames() || last < 4 {
            return;
        }
        let clip = base.cut(0, last);
        let long = clip.seconds();
        posed.base = as_file(&filmed_name(&posed.key()), &clip);
        let his = |k: &&Stop| !k.is_bare() && k.t > long;
        let lost = posed.keys.iter().filter(his).count();
        posed.keys.retain(|k| k.t <= long + STEP * 0.5);
        self.posing.lets_go();
        self.keep();
        let posed = self.with_proposed(posed);
        self.put_posed(posed);
        self.stand_at(self.t);
        let lost = match lost {
            0 => String::new(),
            n => format!(" {n} of your keys stood there and are gone."),
        };
        self.say(
            format!("It ends at {long:.2} s now, where the game leaves it.{lost} Undo brings the rest back"),
            false,
        );
    }

    /// A gold mark put where the body stands.
    pub fn mark_here(&mut self, part: Part) {
        self.keep();
        self.set_part(part, self.t);
    }
}
