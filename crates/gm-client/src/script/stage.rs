//! What a desktop client's script has beyond the screens' own commands, for whoever
//! stages the game and takes its picture (CLIENT.md 9, `scripts/dev/stage.sh`): frames
//! counted, the pointer put somewhere, the view turned, a key of the game held, the
//! parts of a script named, and `shot`. Not in the browser builds: their budget is for
//! what a player uses (WEB.md 9), and a page's pictures are its driver's to take.

use std::fmt;

use web_time::{Duration, Instant};
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use super::{Event, PATIENCE, UiScript, UiState, argument};

/// What a script holds down in the game itself (`hold W 1.5`): a key or a button of
/// the mouse, as the game reads them (CLIENT.md 6, rule 3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Held {
    Key(KeyCode),
    Mouse(MouseButton),
}

impl Held {
    fn parse(name: &str) -> Option<Held> {
        use KeyCode as K;
        const DIGITS: [KeyCode; 10] = [
            K::Digit0,
            K::Digit1,
            K::Digit2,
            K::Digit3,
            K::Digit4,
            K::Digit5,
            K::Digit6,
            K::Digit7,
            K::Digit8,
            K::Digit9,
        ];
        Some(Held::Key(match name {
            "W" => K::KeyW,
            "A" => K::KeyA,
            "S" => K::KeyS,
            "D" => K::KeyD,
            "X" => K::KeyX,
            "R" => K::KeyR,
            "Z" => K::KeyZ,
            "Space" => K::Space,
            "Shift" => K::ShiftLeft,
            "Ctrl" => K::ControlLeft,
            "Mouse1" => return Some(Held::Mouse(MouseButton::Left)),
            "Mouse2" => return Some(Held::Mouse(MouseButton::Right)),
            _ => match name.as_bytes() {
                [d @ b'0'..=b'9'] => DIGITS[(d - b'0') as usize],
                _ => return None,
            },
        }))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Cmd {
    /// So many drawn frames let pass.
    WaitFrames(u32),
    /// Until nothing on the screen says this.
    WaitGone(String),
    /// The pointer to a place, in pixels.
    Pointer(f32, f32),
    /// The view turned to a yaw and a pitch, in degrees.
    Look(f32, f32),
    /// A key or a button of the game held for so many seconds.
    Hold(Held, f32),
    /// A name for the lines that follow: a failure says where the script was.
    Step(String),
    /// A picture of the next frame presented, by this name.
    Shot(String),
    /// So many frames presented in a row, the first the one in which the line before took
    /// effect: pictures `NAME-01` and on, and a table beside them (`shot::Burst`).
    Burst(u32, String),
    /// Until a body is drawn in a stance, or has a status; until an own bolt is drawn in
    /// the air: each given up on after so many seconds.
    WaitStance(Who, u8, f32),
    WaitStatus(Who, gm_core::vocab::Status, f32),
    WaitBolt(f32),
    /// A key of the game put down now, and let go after so many seconds or by a later
    /// `release` (`None`), while the script goes on.
    Press(Held, Option<f32>),
    Release(Held),
}

/// The keys a `press` holds (and the hold under way): when each was put down, by the
/// game's steps, and when it is to go up. None goes up before a step of the game has read
/// it (a tick of the zone's prediction, a step of the offline walk), or before `PATIENCE`
/// past its time when nothing reads the keys (a screen is up).
#[derive(Clone, Debug, Default)]
pub struct Keys {
    pressed: Vec<(Held, Option<Instant>, u64)>,
    /// The steps that had read the keys when the `hold` under way put its key down.
    hold_read: u64,
}

/// The body a line waits on: the own body, the one in front (the target chosen, else the
/// nearest within 30 degrees of the view and 2,000 units), or the nearest of that name.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Who {
    Me,
    Front,
    Named(String),
}

/// The stances by their names (VOCABULARY.md 14; `recovery` is `recover`).
const STANCES: [(&str, u8); 18] = {
    use gm_core::sim::anim::*;
    [
        ("idle", IDLE),
        ("run", RUN),
        ("air", AIR),
        ("windup", WINDUP),
        ("swing", SWING),
        ("recover", RECOVER),
        ("recovery", RECOVER),
        ("dash", DASH),
        ("dead", DEAD),
        ("guard", GUARD),
        ("parry", PARRY),
        ("cast", CAST),
        ("stagger", STAGGER),
        ("command", COMMAND),
        ("down", DOWN),
        ("reload", RELOAD),
        ("use", USE),
        ("sit", SIT),
    ]
};

fn stance_name(stance: u8) -> &'static str {
    STANCES.iter().find(|s| s.1 == stance).map_or("?", |s| s.0)
}

/// A line's words, a quoted one ("Sparring Partner") as one.
fn words(rest: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut rest = rest.trim();
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('"') {
            let (word, after) = r.split_once('"')?;
            out.push(word.to_string());
            rest = after.trim_start();
        } else {
            let (word, after) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
            out.push(word.to_string());
            rest = after.trim_start();
        }
    }
    Some(out)
}

/// `wait stance WHO STANCE [SECS]`, `wait status WHO STATUS [SECS]`, `wait bolt [SECS]`.
fn wait_on_game(what: &str, more: &str) -> Result<Cmd, &'static str> {
    let w = words(more).ok_or("an unclosed quote")?;
    let patience = |at: usize| match w.get(at) {
        None => Ok(PATIENCE.as_secs_f32()),
        Some(s) => s
            .parse::<f32>()
            .ok()
            .filter(|s| s.is_finite() && *s > 0.0)
            .ok_or("the time to give up after is a number of seconds"),
    };
    let who = |name: &str| match name {
        "me" => Who::Me,
        "front" => Who::Front,
        name => Who::Named(name.to_string()),
    };
    match (what, w.len()) {
        ("bolt", 0 | 1) => Ok(Cmd::WaitBolt(patience(0)?)),
        ("stance", 2 | 3) => {
            let stance = STANCES
                .iter()
                .find(|s| s.0 == w[1])
                .ok_or("no such stance (idle run air windup swing recover dash dead guard parry cast stagger command down reload use sit)")?;
            Ok(Cmd::WaitStance(who(&w[0]), stance.1, patience(2)?))
        }
        ("status", 2 | 3) => {
            let status = gm_core::vocab::Status::parse(&w[1])
                .ok_or("no such status (MATRIX.md 8: burn, silence, haste, ...)")?;
            Ok(Cmd::WaitStatus(who(&w[0]), status, patience(2)?))
        }
        ("bolt", _) => Err("wait bolt takes no more than a time to give up after"),
        _ => Err(
            "wait stance|status needs a body (me, front or a name), what to wait for, and may have a time",
        ),
    }
}

/// A line's number as a failure says it: with the step the script was in.
pub(super) struct Line(pub usize, pub Option<String>);

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.1 {
            Some(step) => write!(f, "{} (step {step:?})", self.0),
            None => write!(f, "{}", self.0),
        }
    }
}

/// The numbers of a line's argument, when it is nothing but numbers.
fn numbers(rest: &str) -> Option<Vec<f32>> {
    rest.split_whitespace()
        .map(|n| n.parse::<f32>().ok().filter(|n| n.is_finite()))
        .collect()
}

/// The most frames a burst keeps (`shots N NAME`); the bytes they may hold on the GPU
/// until they are written are capped too (`shot::BURST_MOST_BYTES`).
pub const MOST_FRAMES: u32 = 120;

/// A picture's name: a file of the shots' directory and nowhere else.
fn plain_name(name: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    !name.is_empty() && !name.starts_with('.') && name.len() <= 80 && name.chars().all(plain)
}

/// What the game showed in the frame before, for the lines that read it and for the table
/// beside a burst (CLIENT.md 9.1): the app fills it in each frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    /// The tick the other bodies were drawn at (PROTOCOL.md 7.3), and the own body's
    /// predicted tick: `None` without a zone.
    pub render_tick: Option<f32>,
    pub predicted_tick: Option<u32>,
    /// The own body as drawn, and every other body drawn, the nearest first.
    pub own: Option<Body>,
    pub others: Vec<Body>,
    /// The id of the one in front (`Who::Front`).
    pub front: Option<u32>,
    /// The own bolts drawn in the air.
    pub bolts: u32,
    /// The steps of the game that read the keys so far (the zone's prediction's ticks, the
    /// offline walk's): a key a script holds is let go only once one has read it.
    pub reads: u64,
}

/// A body as the frame drew it: its stance, its statuses (a bit each, `Status` order) and
/// how far it is from the own body, in units.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub id: u32,
    pub name: String,
    pub stance: u8,
    pub statuses: u32,
    pub distance: f32,
}

impl Body {
    fn statuses(&self) -> String {
        let names: Vec<&str> = gm_core::vocab::Status::ALL
            .iter()
            .filter(|s| self.statuses & (1 << s.index()) != 0)
            .map(|s| s.name())
            .collect();
        if names.is_empty() {
            "none".into()
        } else {
            names.join(",")
        }
    }

    fn said(&self) -> String {
        format!(
            "\"{}\" {} statuses={} {:.0}u",
            self.name,
            stance_name(self.stance),
            self.statuses(),
            self.distance
        )
    }
}

impl Game {
    /// A frame begins: what the last one showed is no more.
    pub fn new_frame(&mut self) {
        *self = Game {
            reads: self.reads,
            ..Game::default()
        };
    }

    fn find(&self, who: &Who) -> Option<&Body> {
        match who {
            Who::Me => self.own.as_ref(),
            Who::Front => self.others.iter().find(|b| Some(b.id) == self.front),
            Who::Named(name) => self.others.iter().find(|b| &b.name == name),
        }
    }

    /// Where a wait stood when it gave up: the body's stance, statuses and distance, and
    /// the bodies drawn.
    fn stood(&self, who: &Who, wanted: &str, patience: f32) -> String {
        let named = match who {
            Who::Me => "the own body".to_string(),
            Who::Front => "the body in front".to_string(),
            Who::Named(n) => format!("{n:?}"),
        };
        let at = match self.find(who) {
            Some(b) => format!(
                "it stood in {}, {:.0} u away, statuses {}",
                stance_name(b.stance),
                b.distance,
                b.statuses()
            ),
            None if self.own.is_none() => "no zone was being played".to_string(),
            None => "no such body was drawn".to_string(),
        };
        let drawn: Vec<String> = self.others.iter().take(8).map(Body::said).collect();
        format!(
            "{named} was not {wanted} within {patience} s: {at}; the bodies drawn: [{}]",
            drawn.join(", ")
        )
    }

    /// What `dump` says of the game beside the widgets: the own body, then every body
    /// drawn (`dump body ID "Name" STANCE statuses=... 208u [front]`).
    pub(super) fn said(&self, mut said: Vec<Event>) -> Vec<Event> {
        if let Some(b) = &self.own {
            said.push(Event::Say(format!(
                "dump own {} statuses={} bolts={} tick={}",
                stance_name(b.stance),
                b.statuses(),
                self.bolts,
                self.predicted_tick.unwrap_or(0)
            )));
        }
        for b in &self.others {
            let front = if Some(b.id) == self.front {
                " front"
            } else {
                ""
            };
            said.push(Event::Say(format!(
                "dump body {} {}{front}",
                b.id,
                b.said()
            )));
        }
        said
    }
}

/// A line of these commands read: `None` when its word is not one of them, an error
/// in words when it is and makes no sense.
pub(super) fn parse(word: &str, rest: &str) -> Option<Result<Cmd, &'static str>> {
    let text = argument(rest);
    let (first, more) = rest
        .trim()
        .split_once(char::is_whitespace)
        .unwrap_or((rest.trim(), ""));
    Some(match (word, first) {
        ("wait", "frames") => more
            .trim()
            .parse()
            .map(Cmd::WaitFrames)
            .map_err(|_| "not a number of frames"),
        ("wait", "gone") if argument(more).is_empty() => Err("says nothing"),
        ("wait", "gone") => Ok(Cmd::WaitGone(argument(more).to_string())),
        ("wait", what @ ("stance" | "status" | "bolt")) => wait_on_game(what, more),
        ("pointer", _) => match numbers(rest).as_deref() {
            Some(&[x, y]) => Ok(Cmd::Pointer(x, y)),
            _ => Err("pointer needs X and Y, in pixels"),
        },
        ("look", _) => match numbers(rest).as_deref() {
            Some(&[yaw]) => Ok(Cmd::Look(yaw, 0.0)),
            Some(&[yaw, pitch]) => Ok(Cmd::Look(yaw, pitch)),
            _ => Err("look needs a yaw, and may have a pitch, in degrees"),
        },
        ("press", _) => match (Held::parse(first), numbers(more).as_deref()) {
            (None, _) => Err("no such key of the game"),
            (Some(held), Some(&[])) => Ok(Cmd::Press(held, None)),
            (Some(held), Some(&[secs])) if secs >= 0.0 => Ok(Cmd::Press(held, Some(secs))),
            _ => Err("press needs a key, and may have a number of seconds"),
        },
        ("release", _) => match Held::parse(first) {
            Some(held) if more.trim().is_empty() => Ok(Cmd::Release(held)),
            _ => Err("release needs a key of the game"),
        },
        ("hold", _) => match (Held::parse(first), numbers(more).as_deref()) {
            (None, _) => Err("no such key of the game"),
            (Some(held), Some(&[secs])) if secs >= 0.0 => Ok(Cmd::Hold(held, secs)),
            _ => Err("hold needs a key and a number of seconds"),
        },
        ("step" | "shot", _) if text.is_empty() => Err("says nothing"),
        ("shots", _) => match first.parse::<u32>() {
            Ok(n) if !(1..=MOST_FRAMES).contains(&n) => Err("a burst is of 1 to 120 frames"),
            Ok(n) if plain_name(argument(more)) => Ok(Cmd::Burst(n, argument(more).to_string())),
            Ok(_) => Err("a burst's name is of letters, digits, - _ and ."),
            Err(_) => Err("shots needs a number of frames and a name"),
        },
        ("step", _) => Ok(Cmd::Step(text.to_string())),
        // A file of the shots' directory and nowhere else.
        ("shot", _) if plain_name(text) => Ok(Cmd::Shot(text.to_string())),
        ("shot", _) => Err("a shot's name is of letters, digits, - _ and ."),
        _ => return None,
    })
}

impl UiScript {
    /// What one of these lines does this frame; an error is what it waited for in
    /// vain (`step` says the line and what the screen showed).
    pub(super) fn stage(
        &mut self,
        cmd: Cmd,
        waited: Duration,
        now: Instant,
        ui: &UiState,
    ) -> Result<Vec<Event>, String> {
        let events = match cmd {
            Cmd::WaitFrames(n) => {
                // This call is a drawn frame of its own.
                let left = self.frames.unwrap_or(n).saturating_sub(1);
                self.frames = Some(left);
                if left == 0 {
                    self.frames = None;
                    self.next();
                }
                Vec::new()
            }
            Cmd::WaitGone(text) => {
                if !ui.shows(&text) {
                    self.next();
                } else if waited > PATIENCE {
                    return Err(format!("something still said {text:?}"));
                }
                Vec::new()
            }
            Cmd::Pointer(x, y) => {
                self.next();
                vec![Event::Move((x, y))]
            }
            Cmd::Look(yaw, pitch) => {
                self.next();
                vec![Event::Look(yaw, pitch)]
            }
            // Down on the first frame, up when the time is over (counted from the press) and
            // a step of the game has read it.
            Cmd::Hold(held, _) if self.phase == 0 => {
                self.phase = 1;
                self.keys.hold_read = self.game.reads;
                vec![Event::Hold(held, true)]
            }
            Cmd::Hold(_, secs)
                if waited.as_secs_f32() < secs
                    || (self.game.reads <= self.keys.hold_read
                        && waited.as_secs_f32() < secs + PATIENCE.as_secs_f32()) =>
            {
                Vec::new()
            }
            Cmd::Hold(held, _) => {
                self.next();
                vec![Event::Hold(held, false)]
            }
            // No frames are let pass for a name.
            Cmd::Step(name) => {
                self.at += 1;
                self.since = None;
                let said = format!("step {name}");
                self.step = Some(name);
                vec![Event::Say(said)]
            }
            Cmd::Shot(name) => {
                self.next();
                vec![Event::Shot(name)]
            }
            Cmd::Burst(n, name) => {
                self.next();
                vec![Event::Burst(n, name)]
            }
            Cmd::WaitStance(who, stance, patience) => {
                if self.game.find(&who).is_some_and(|b| b.stance == stance) {
                    self.next();
                } else if waited.as_secs_f32() > patience {
                    let wanted = format!("in {}", stance_name(stance));
                    return Err(self.game.stood(&who, &wanted, patience));
                }
                Vec::new()
            }
            Cmd::WaitStatus(who, status, patience) => {
                let bit = 1 << status.index();
                if self.game.find(&who).is_some_and(|b| b.statuses & bit != 0) {
                    self.next();
                } else if waited.as_secs_f32() > patience {
                    let wanted = format!("under {}", status.name());
                    return Err(self.game.stood(&who, &wanted, patience));
                }
                Vec::new()
            }
            Cmd::Press(held, secs) => {
                if self.keys.pressed.iter().any(|p| p.0 == held) {
                    return Err("that key is pressed already: release it first".into());
                }
                let until = secs.map(|s| now + Duration::from_secs_f32(s));
                self.keys.pressed.push((held, until, self.game.reads));
                self.next();
                vec![Event::Hold(held, true)]
            }
            Cmd::Release(held) => {
                let Some(p) = self.keys.pressed.iter_mut().find(|p| p.0 == held) else {
                    return Err("that key was not pressed (`press` it first)".into());
                };
                p.1 = Some(now);
                self.next();
                self.let_go(now)
            }
            Cmd::WaitBolt(patience) => {
                if self.game.bolts > 0 {
                    self.next();
                } else if waited.as_secs_f32() > patience {
                    return Err(self
                        .game
                        .stood(&Who::Me, "with a bolt in the air", patience));
                }
                Vec::new()
            }
        };
        Ok(events)
    }

    /// One frame of a desktop client's script: its lines, as `step` runs them, with what
    /// the game showed in the frame before (`game`). `busy`: a picture is being taken (a
    /// `shot`, a burst): the lines wait for it. A burst runs in the frame in which the line
    /// before it ended, so that a key and the burst after it show the press's first frame:
    /// it is not rested before (`chained`).
    pub fn run(
        &mut self,
        ui: &UiState,
        game: &Game,
        now: Instant,
        busy: bool,
    ) -> Result<Vec<Event>, String> {
        self.game = game.clone();
        let mut events = self.let_go(now);
        if busy {
            return Ok(events);
        }
        loop {
            let ended = self.at;
            events.extend(self.step(ui, now)?);
            if self.at == ended || !self.chained(ended) {
                return Ok(events);
            }
            self.rest = 0;
        }
    }

    /// The keys a `press` holds whose time is over, let go once a step of the game has
    /// read them: every frame, whatever the lines wait for (a burst runs during a hold).
    fn let_go(&mut self, now: Instant) -> Vec<Event> {
        let reads = self.game.reads;
        let mut up = Vec::new();
        self.keys.pressed.retain(|&(held, until, read)| {
            let due = until.is_some_and(|u| now >= u);
            let stale = until.is_some_and(|u| now >= u + PATIENCE);
            let go = due && (reads > read || stale);
            if go {
                up.push(Event::Hold(held, false));
            }
            !go
        });
        up
    }

    /// Whether the line after the one at `ended` (which ended this frame) runs in the same
    /// frame.
    fn chained(&self, ended: usize) -> bool {
        let stage = |i: usize| match self.cmds.get(i) {
            Some((_, super::Cmd::Stage(c))) => Some(c),
            _ => None,
        };
        ended < self.at
            && (matches!(
                stage(self.at),
                Some(Cmd::Burst(..) | Cmd::Press(..) | Cmd::Release(..))
            ) || matches!(
                stage(ended),
                Some(
                    Cmd::WaitStance(..)
                        | Cmd::WaitStatus(..)
                        | Cmd::WaitBolt(..)
                        | Cmd::Press(..)
                        | Cmd::Release(..)
                )
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::UiState;

    /// The script's frames as the app runs them, with nothing on the screen or in the game.
    fn frames(s: &mut UiScript, n: usize) -> Vec<Vec<Event>> {
        (0..n)
            .map(|_| {
                s.run(&UiState::default(), &Game::default(), Instant::now(), false)
                    .unwrap()
            })
            .collect()
    }

    fn staged(s: &UiScript) -> Vec<Cmd> {
        s.cmds
            .iter()
            .map(|(_, c)| match c {
                super::super::Cmd::Stage(c) => c.clone(),
                other => panic!("{other:?} is not one of the stage's"),
            })
            .collect()
    }

    /// CLIENT.md 9.1: `shots N NAME` reads, refuses nonsense in words, and begins in the
    /// frame in which the line before it took effect; the line after it rests as any does.
    #[test]
    fn a_burst_begins_in_the_frame_of_the_line_before_it() {
        let s = UiScript::parse("shots 40 11-firebolt\nshots 1 a.b").unwrap();
        assert_eq!(
            staged(&s),
            [
                Cmd::Burst(40, "11-firebolt".into()),
                Cmd::Burst(1, "a.b".into())
            ]
        );
        for bad in [
            "shots",
            "shots 0 x",
            "shots 121 x",
            "shots many x",
            "shots 3",
            "shots 3 a/b",
            "shots 3 two words",
            "shots 3 .hidden",
        ] {
            let e = UiScript::parse(bad)
                .err()
                .unwrap_or_else(|| panic!("{bad:?} was accepted"));
            assert!(e.starts_with("ui-script line 1"), "{e}");
        }
        let mut s =
            UiScript::parse("look 90 10\nshots 3 a\nlook 0 0\nwait frames 2\nshots 2 b").unwrap();
        let f = frames(&mut s, 1);
        assert_eq!(f[0], [Event::Look(90.0, 10.0), Event::Burst(3, "a".into())]);
        // While the burst is taken the lines wait (`busy`); then the next rests two frames.
        let busy = s.run(&UiState::default(), &Game::default(), Instant::now(), true);
        assert_eq!(busy, Ok(vec![]));
        let f = frames(&mut s, 3);
        assert_eq!(f, [vec![], vec![], vec![Event::Look(0.0, 0.0)]]);
        // A wait of frames ends in a frame, and the burst after it begins in that frame.
        let f = frames(&mut s, 4);
        assert_eq!(
            f,
            [vec![], vec![], vec![], vec![Event::Burst(2, "b".into())]]
        );
    }

    fn body(id: u32, name: &str, stance: u8, distance: f32) -> Body {
        Body {
            id,
            name: name.into(),
            stance,
            statuses: 0,
            distance,
        }
    }

    /// CLIENT.md 9.1: a line waits on what the game draws (a body's stance, a status on
    /// it, an own bolt in the air), lets the next line run in the frame it is seen, and
    /// gives up after its time saying where the body stood; `dump` lists the bodies.
    #[test]
    fn a_line_waits_on_the_game_and_gives_up_saying_where_it_stood() {
        use gm_core::sim::anim;
        use gm_core::vocab::Status;
        let s = UiScript::parse(
            "wait stance \"Sparring Partner\" windup\nwait stance front recovery 5\n\
             wait status me burn 2.5\nwait bolt\nwait bolt 1",
        )
        .unwrap();
        let patience = PATIENCE.as_secs_f32();
        assert_eq!(
            staged(&s),
            [
                Cmd::WaitStance(
                    Who::Named("Sparring Partner".into()),
                    anim::WINDUP,
                    patience
                ),
                Cmd::WaitStance(Who::Front, anim::RECOVER, 5.0),
                Cmd::WaitStatus(Who::Me, Status::Burn, 2.5),
                Cmd::WaitBolt(patience),
                Cmd::WaitBolt(1.0),
            ]
        );
        for bad in [
            "wait stance",
            "wait stance front",
            "wait stance front lunging",
            "wait stance \"Sparring windup",
            "wait status me burning",
            "wait stance front windup soon",
            "wait stance front windup 0",
            "wait bolt now",
            "wait bolt 1 2",
        ] {
            let e = UiScript::parse(bad)
                .err()
                .unwrap_or_else(|| panic!("{bad:?} was accepted"));
            assert!(e.starts_with("ui-script line 1"), "{e}");
        }
        let mut s = UiScript::parse(
            "wait stance \"Sparring Partner\" windup\nlook 90 0\nwait status front burn 1\nquit",
        )
        .unwrap();
        let ui = UiState::default();
        let t0 = Instant::now();
        let mut game = Game {
            own: Some(body(1, "Sola", anim::IDLE, 0.0)),
            others: vec![
                body(7, "Training Dummy", anim::IDLE, 208.0),
                body(9, "Sparring Partner", anim::RUN, 300.0),
            ],
            front: Some(7),
            ..Game::default()
        };
        assert_eq!(s.run(&ui, &game, t0, false), Ok(vec![]), "not yet");
        game.others[1].stance = anim::WINDUP;
        assert_eq!(
            s.run(&ui, &game, t0, false),
            Ok(vec![Event::Look(90.0, 0.0)]),
            "the frame it is seen in runs the next line"
        );
        // The dummy in front never burns: given up on after a second, in words.
        for _ in 0..3 {
            assert_eq!(s.run(&ui, &game, t0, false), Ok(vec![]));
        }
        let late = t0 + Duration::from_secs(2);
        let e = s.run(&ui, &game, late, false).unwrap_err();
        assert!(
            e.contains("line 3")
                && e.contains("the body in front was not under burn within 1 s")
                && e.contains("it stood in idle, 208 u away, statuses none")
                && e.contains("\"Sparring Partner\" windup statuses=none 300u"),
            "{e}"
        );
        // Burning now (a bit of its own), and `dump` says it, the one in front marked.
        game.others[0].statuses = 1 << Status::Burn.index();
        let mut s = UiScript::parse("wait status front burn\ndump").unwrap();
        let said = s.run(&ui, &game, t0, false).unwrap();
        assert!(
            said.contains(&Event::Say(
                "dump body 7 \"Training Dummy\" idle statuses=burn 208u front".into()
            )) && said.contains(&Event::Say(
                "dump own idle statuses=none bolts=0 tick=0".into()
            )),
            "{said:?}"
        );
        // A bolt in the air; without a zone a wait says so.
        let mut s = UiScript::parse("wait bolt 1").unwrap();
        let e = s.run(&ui, &Game::default(), late, false);
        assert_eq!(e, Ok(vec![]));
        let e = s
            .run(&ui, &Game::default(), late + Duration::from_secs(2), false)
            .unwrap_err();
        assert!(e.contains("no zone was being played"), "{e}");
    }

    /// CLIENT.md 9.1: a press does not block (a burst runs during it), and neither it nor a
    /// hold goes up before a step of the game has read the key.
    #[test]
    fn a_press_does_not_block_and_no_key_goes_up_unread() {
        for bad in [
            "press",
            "press Q",
            "press W -1",
            "press W 1 2",
            "release",
            "release W 1",
        ] {
            assert!(UiScript::parse(bad).is_err(), "{bad:?} was accepted");
        }
        let ui = UiState::default();
        let t0 = Instant::now();
        let one = Held::Key(KeyCode::Digit1);
        let mut s = UiScript::parse("press 1 0\nshots 3 fb\nquit").unwrap();
        let mut game = Game::default();
        let f = s.run(&ui, &game, t0, false).unwrap();
        assert_eq!(f, [Event::Hold(one, true), Event::Burst(3, "fb".into())]);
        // Its time is over, but no tick has read it: down still, through the burst.
        assert_eq!(s.run(&ui, &game, t0, true), Ok(vec![]));
        game.reads += 1;
        assert_eq!(
            s.run(&ui, &game, t0, true),
            Ok(vec![Event::Hold(one, false)])
        );
        // A hold of no time lasts until a tick has read its key.
        let z = Held::Key(KeyCode::KeyZ);
        let mut s = UiScript::parse("hold Z 0\npress Shift\nrelease Shift").unwrap();
        let mut game = Game::default();
        assert_eq!(s.run(&ui, &game, t0, false), Ok(vec![Event::Hold(z, true)]));
        assert_eq!(s.run(&ui, &game, t0, false), Ok(vec![]), "unread");
        game.reads = 1;
        let shift = Held::Key(KeyCode::ShiftLeft);
        assert_eq!(
            s.run(&ui, &game, t0, false),
            Ok(vec![Event::Hold(z, false), Event::Hold(shift, true)]),
            "the press runs in the frame the hold ended, and its release too"
        );
        for _ in 0..3 {
            assert_eq!(
                s.run(&ui, &game, t0, false),
                Ok(vec![]),
                "a release waits for a read"
            );
        }
        game.reads = 2;
        assert_eq!(
            s.run(&ui, &game, t0, false),
            Ok(vec![Event::Hold(shift, false)])
        );
        let mut s = UiScript::parse("release W").unwrap();
        assert!(
            s.run(&ui, &game, t0, false)
                .unwrap_err()
                .contains("not pressed")
        );
    }
}
