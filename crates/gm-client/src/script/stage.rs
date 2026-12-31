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

/// What a script does with a pad of its own (CLIENT.md 9.1, MODES.md 18): `pad plug` puts
/// one in the machine's place, every control at rest, and the lines after it move it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PadLine {
    /// Plugged in (`plug`) or pulled out (`unplug`).
    Plug(bool),
    /// A button down or up (`down cross`, `up cross`).
    Button(crate::pad::Control, bool),
    /// A stick at x and y, −1 to 1, y down (`stick left 0 -1` pushes it all the way up).
    Stick(crate::pad::Control, (f32, f32)),
    /// A trigger's travel, 0 to 1 (`trigger r2 1`).
    Trigger(crate::pad::Control, f32),
}

impl PadLine {
    fn parse(rest: &str) -> Result<PadLine, &'static str> {
        use crate::pad::Control;
        let words: Vec<&str> = rest.split_whitespace().collect();
        let control = |name: &str| Control::parse(name).ok_or("no such button of a pad");
        let number = |n: &str, low: f32| {
            n.parse::<f32>()
                .ok()
                .filter(|v| v.is_finite() && (low..=1.0).contains(v))
                .ok_or("a pad's stick goes from -1 to 1, a trigger from 0 to 1")
        };
        match words.as_slice() {
            ["plug"] => Ok(PadLine::Plug(true)),
            ["unplug"] => Ok(PadLine::Plug(false)),
            ["down", name] => Ok(PadLine::Button(control(name)?, true)),
            ["up", name] => Ok(PadLine::Button(control(name)?, false)),
            ["stick", "left", x, y] => Ok(PadLine::Stick(
                Control::LeftStick,
                (number(x, -1.0)?, number(y, -1.0)?),
            )),
            ["stick", "right", x, y] => Ok(PadLine::Stick(
                Control::RightStick,
                (number(x, -1.0)?, number(y, -1.0)?),
            )),
            ["trigger", "l2", v] => Ok(PadLine::Trigger(Control::L2, number(v, 0.0)?)),
            ["trigger", "r2", v] => Ok(PadLine::Trigger(Control::R2, number(v, 0.0)?)),
            _ => Err("pad plug | unplug | down B | up B | stick left|right X Y | trigger l2|r2 V"),
        }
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
    /// The view turned to a body or a thing of the map, with a pitch: wherever it stands.
    LookAt(Goal, f32),
    /// A door or a chest put into a state by its key, as a game master does.
    Fixture(String, String),
    /// A key or a button of the game held for so many seconds.
    Hold(Held, f32),
    /// A walk straight at a thing of the map or a body, until it is this near (in units).
    Go(Goal, f32),
    /// The view kept turned at a place of the world (x and y, units) until the own body
    /// is near it; given up on after so many seconds.
    Towards(f32, f32, f32),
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
    /// The script's pad does this (`PadLine`).
    Pad(PadLine),
    /// Until the own body stands so many units from where it stood when the line began;
    /// given up on after so many seconds.
    WaitMoved(f32, f32),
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

/// Where a `go to` line walks: the nearest entity of a class of the map (`gm_rack`), or the
/// one of a key (`gm_fixture:door_hall`), or a body.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Goal {
    Map(String),
    Body(Who),
}

/// The stances by their names (VOCABULARY.md 14; `recovery` is `recover`).
const STANCES: [(&str, u8); 20] = {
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
        ("rise", RISE),
        ("kneel", KNEEL),
    ]
};

fn stance_name(stance: u8) -> &'static str {
    STANCES.iter().find(|s| s.1 == stance).map_or("?", |s| s.0)
}

/// A line's words, a quoted one ("Sparring Master") as one.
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

/// A thing of the map or a body, as a line names it.
fn goal(name: &str) -> Goal {
    match name.starts_with("gm_") {
        true => Goal::Map(name.to_string()),
        false => Goal::Body(who(name)),
    }
}

/// A body as a line names it.
fn who(name: &str) -> Who {
    match name {
        "me" => Who::Me,
        "front" => Who::Front,
        name => Who::Named(name.to_string()),
    }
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
    match (what, w.len()) {
        ("bolt", 0 | 1) => Ok(Cmd::WaitBolt(patience(0)?)),
        ("stance", 2 | 3) => {
            let stance = STANCES
                .iter()
                .find(|s| s.0 == w[1])
                .ok_or("no such stance (idle run air windup swing recover dash dead guard parry cast stagger command down reload use sit rise kneel)")?;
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

/// How near its place the own body is when a `towards` line is done, units.
const TOWARDS_NEAR: f32 = 48.0;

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
    pub render_tick: Option<f64>,
    pub predicted_tick: Option<u32>,
    /// The own body as drawn, and every other body drawn, the nearest first.
    pub own: Option<Body>,
    pub others: Vec<Body>,
    /// The id of the one in front (`Who::Front`).
    pub front: Option<u32>,
    /// The thing of the map a `go to` line walks to (`UiScript::seeks`): the yaw that looks
    /// at it from the own body, and how far it is along the ground.
    pub sought: Option<(f32, f32)>,
    /// The own bolts drawn in the air.
    pub bolts: u32,
    /// The steps of the game that read the keys so far (the zone's prediction's ticks, the
    /// offline walk's): a key a script holds is let go only once one has read it.
    pub reads: u64,
    /// The window's size in pixels, when the frame knows it: a burst that would keep more
    /// than a burst may is refused at its own line (`shot::BURST_MOST_BYTES`).
    pub window: (u32, u32),
    /// Where the own body stands (its origin: the prediction's, the offline walk's) and
    /// the view's pitch, for `towards`.
    pub at: Option<glam::Vec3>,
    pub pitch: f32,
}

/// A body as the frame drew it: its stance, its statuses (a bit each, `Status` order), how
/// far it is from the own body, in units, and the yaw that looks at it from there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub id: u32,
    pub name: String,
    pub stance: u8,
    pub statuses: u32,
    pub distance: f32,
    pub yaw: f32,
    /// Where the frame drew it: its origin, units.
    pub at: glam::Vec3,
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
    /// drawn (`dump body ID "Name" STANCE statuses=... 208u [front]`), then where each
    /// stands (`dump place own X Y Z`, the predicted origin; `dump place ID X Y Z`, where
    /// the frame drew that body), to a hundredth of a unit.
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
        let place = |who: String, at: glam::Vec3| {
            Event::Say(format!(
                "dump place {who} {:.2} {:.2} {:.2}",
                at.x, at.y, at.z
            ))
        };
        said.extend(self.at.map(|at| place("own".into(), at)));
        said.extend(self.others.iter().map(|b| place(b.id.to_string(), b.at)));
        said
    }
}

/// The most lines a script's loops may come to (`repeat`).
const MOST_LINES: usize = 100_000;

/// A script's lines with its loops unrolled (CLIENT.md 9.1): `repeat N [NAME]` (N from 1 to
/// 10,000) to `end`, the lines between N times, `{NAME}` in them (`{i}` without a name) the
/// round from 1, written with as many digits as N has. Each line keeps its number in the
/// file (counted from 0); a loop inside another needs a name of its own.
pub(super) fn unroll(text: &str) -> Result<Vec<(usize, String)>, String> {
    enum Node {
        Line(usize, String),
        Repeat(u32, String, Vec<Node>),
    }
    let mut stack: Vec<(usize, u32, String, Vec<Node>)> = Vec::new();
    let mut top: Vec<Node> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        let bad = |why: &str| format!("ui-script line {}: {why}: {line:?}", n + 1);
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        match word {
            "repeat" => {
                let mut w = rest.split_whitespace();
                let rounds = w.next().and_then(|r| r.parse::<u32>().ok());
                let name = w.next().unwrap_or("i").to_string();
                let named = !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase());
                let Some(rounds) = rounds.filter(|r| (1..=10_000).contains(r)) else {
                    return Err(bad("repeat needs a number of rounds, 1 to 10000"));
                };
                if !named || w.next().is_some() {
                    return Err(bad(
                        "a repeat's counter is named in small letters, one word",
                    ));
                }
                if stack.iter().any(|s| s.2 == name) {
                    return Err(bad(
                        "a repeat inside another needs a counter of its own name",
                    ));
                }
                stack.push((n, rounds, name, Vec::new()));
            }
            "end" if rest.trim().is_empty() => {
                let (_, rounds, name, body) =
                    stack.pop().ok_or_else(|| bad("an end with no repeat"))?;
                let node = Node::Repeat(rounds, name, body);
                match stack.last_mut() {
                    Some(outer) => outer.3.push(node),
                    None => top.push(node),
                }
            }
            _ => {
                let node = Node::Line(n, raw.to_string());
                match stack.last_mut() {
                    Some(outer) => outer.3.push(node),
                    None => top.push(node),
                }
            }
        }
    }
    if let Some((n, ..)) = stack.last() {
        return Err(format!(
            "ui-script line {}: a repeat that has no end",
            n + 1
        ));
    }
    fn expand(nodes: &[Node], out: &mut Vec<(usize, String)>) -> Result<(), String> {
        for node in nodes {
            match node {
                Node::Line(n, text) => out.push((*n, text.clone())),
                Node::Repeat(rounds, name, body) => {
                    let digits = rounds.to_string().len();
                    let mut once = Vec::new();
                    expand(body, &mut once)?;
                    if out.len() + once.len() * *rounds as usize > MOST_LINES {
                        return Err(format!(
                            "ui-script: the repeats come to more than {MOST_LINES} lines"
                        ));
                    }
                    let mark = format!("{{{name}}}");
                    for round in 1..=*rounds {
                        let count = format!("{round:0digits$}");
                        out.extend(once.iter().map(|(n, l)| (*n, l.replace(&mark, &count))));
                    }
                }
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    expand(&top, &mut out)?;
    Ok(out)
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
        ("wait", "moved") => match numbers(more).as_deref() {
            Some(&[units]) if units > 0.0 => Ok(Cmd::WaitMoved(units, PATIENCE.as_secs_f32())),
            Some(&[units, secs]) if units > 0.0 && secs > 0.0 => Ok(Cmd::WaitMoved(units, secs)),
            _ => Err("wait moved needs a number of units, and may have a number of seconds"),
        },
        ("pad", _) => PadLine::parse(rest).map(Cmd::Pad),
        ("pointer", _) => match numbers(rest).as_deref() {
            Some(&[x, y]) => Ok(Cmd::Pointer(x, y)),
            _ => Err("pointer needs X and Y, in pixels"),
        },
        ("go", "to") => match words(more).as_deref() {
            Some([goal, near]) => match near.parse() {
                Ok(near) => Ok(Cmd::Go(self::goal(goal), near)),
                Err(_) => Err("how near is a number of units"),
            },
            _ => Err("go to needs a class of the map (gm_rack) or a body, and how near"),
        },
        ("look", "at") => match words(more).as_deref() {
            Some([name]) => Ok(Cmd::LookAt(goal(name), 0.0)),
            Some([name, pitch]) => match pitch.parse() {
                Ok(pitch) => Ok(Cmd::LookAt(goal(name), pitch)),
                Err(_) => Err("look at BODY may have a pitch, in degrees"),
            },
            _ => Err("look at needs a body: front, or a name"),
        },
        ("look", _) => match numbers(rest).as_deref() {
            Some(&[yaw]) => Ok(Cmd::Look(yaw, 0.0)),
            Some(&[yaw, pitch]) => Ok(Cmd::Look(yaw, pitch)),
            _ => Err("look needs a yaw, and may have a pitch, in degrees"),
        },
        ("fixture", _) => match words(rest).as_deref() {
            Some([key, state]) => Ok(Cmd::Fixture(key.clone(), state.clone())),
            _ => Err("fixture needs the key of a door or a chest, and a state"),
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
        ("towards", _) => match numbers(rest).as_deref() {
            Some(&[x, y]) => Ok(Cmd::Towards(x, y, super::PATIENCE.as_secs_f32())),
            Some(&[x, y, secs]) if secs > 0.0 => Ok(Cmd::Towards(x, y, secs)),
            _ => Err("towards needs X and Y, in units, and may have a number of seconds"),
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
            Cmd::LookAt(at, pitch) => match self.way_to(&at) {
                Some((yaw, _)) => {
                    self.next();
                    vec![Event::Look(yaw, pitch)]
                }
                None if waited > PATIENCE => {
                    return Err(match &at {
                        Goal::Body(who) => {
                            (self.game).stood(who, "in sight", PATIENCE.as_secs_f32())
                        }
                        Goal::Map(thing) => format!("{thing} was not there"),
                    });
                }
                None => Vec::new(),
            },
            Cmd::Fixture(key, state) => {
                self.next();
                vec![Event::Fixture(key, state)]
            }
            Cmd::Go(goal, near) => return self.go(&goal, near, waited),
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
            // The view at the place, frame after frame, as a walker keeps a landmark ahead:
            // with `W` pressed the body walks there, whatever a frame takes.
            Cmd::Towards(x, y, patience) => {
                let off = self.game.at.map(|at| (x - at.x, y - at.y));
                match off {
                    Some((dx, dy)) if dx.hypot(dy) <= TOWARDS_NEAR => {
                        self.next();
                        Vec::new()
                    }
                    _ if waited.as_secs_f32() > patience => {
                        return Err(match (self.game.at, off) {
                            (Some(at), Some((dx, dy))) => format!(
                                "the own body stood at {:.0},{:.0}, {:.0} units from {x},{y}, after {patience} s",
                                at.x,
                                at.y,
                                dx.hypot(dy)
                            ),
                            _ => format!("no body of one's own to turn towards {x},{y}"),
                        });
                    }
                    Some((dx, dy)) => {
                        vec![Event::Look(dy.atan2(dx).to_degrees(), self.game.pitch)]
                    }
                    None => Vec::new(),
                }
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
                // Refused here, so that the failure names its line and step (the app's own
                // refusal, a frame later, could not: report T3, 1.4).
                let (w, h) = self.game.window;
                let bytes = crate::shot::burst_bytes(n, w, h);
                if bytes > crate::shot::BURST_MOST_BYTES {
                    return Err(format!(
                        "{n} frames of {w}x{h} would keep {} MiB; a burst keeps {} MiB at most",
                        bytes >> 20,
                        crate::shot::BURST_MOST_BYTES >> 20
                    ));
                }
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
            Cmd::Pad(line) => {
                self.next();
                vec![Event::Pad(line)]
            }
            Cmd::WaitMoved(units, patience) => {
                let from = *self.from.get_or_insert(self.game.at.unwrap_or_default());
                let gone = self.game.at.map(|at| (at - from).truncate().length());
                match gone {
                    Some(gone) if gone >= units => {
                        self.next();
                    }
                    _ if waited.as_secs_f32() > patience => {
                        return Err(format!(
                            "the own body went {:.0} of {units} units in {patience} s",
                            gone.unwrap_or(0.0)
                        ));
                    }
                    _ => {}
                }
                Vec::new()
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

    /// A frame of the walk of a `go to` line: the view turned to the goal and the key of
    /// walking held, until the goal is near. It walks round nothing.
    fn go(&mut self, goal: &Goal, near: f32, waited: Duration) -> Result<Vec<Event>, String> {
        let forward = Held::Key(KeyCode::KeyW);
        let to = self.way_to(goal);
        let walks = self.phase == 1;
        match to {
            Some((_, far)) if far <= near => {
                self.next();
                Ok(match walks {
                    true => vec![Event::Hold(forward, false)],
                    false => Vec::new(),
                })
            }
            _ if waited > PATIENCE => Err(match to {
                Some((_, far)) => format!("{goal:?} was still {far:.0} u away"),
                None => format!("{goal:?} was not there"),
            }),
            Some((yaw, _)) => {
                self.phase = 1;
                let mut events = vec![Event::Look(yaw, 0.0)];
                if !walks {
                    events.push(Event::Hold(forward, true));
                }
                Ok(events)
            }
            None => Ok(Vec::new()),
        }
    }

    /// The yaw to a goal and how far it is, as the last frame had it.
    fn way_to(&self, goal: &Goal) -> Option<(f32, f32)> {
        match goal {
            Goal::Map(_) => self.game.sought,
            Goal::Body(who) => self.game.find(who).map(|b| (b.yaw, b.distance)),
        }
    }

    /// The thing of the map the line under way walks to or looks at: its class, and its key
    /// if the line names one.
    pub fn seeks(&self) -> Option<(&str, Option<&str>)> {
        match self.cmds.get(self.at) {
            Some((_, super::Cmd::Stage(Cmd::Go(at, _) | Cmd::LookAt(at, _)))) => match at {
                Goal::Map(thing) => Some(match thing.split_once(':') {
                    Some((class, key)) => (class, Some(key)),
                    None => (thing, None),
                }),
                Goal::Body(_) => None,
            },
            _ => None,
        }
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
    /// frame. Never after a picture's line (`shot`, `shots`): the line after it waits for
    /// its files, as every line does (CLIENT.md 9.1; review RA1, R1: a `press` after a
    /// burst put its key down in the burst's first frame, and a second burst replaced it).
    fn chained(&self, ended: usize) -> bool {
        let stage = |i: usize| match self.cmds.get(i) {
            Some((_, super::Cmd::Stage(c))) => Some(c),
            _ => None,
        };
        let picture = matches!(stage(ended), Some(Cmd::Shot(..) | Cmd::Burst(..)));
        ended < self.at
            && !picture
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

    /// CLIENT.md 9.1, MODES.md 18: a script's pad is plugged in, its buttons go down and
    /// up, its sticks and triggers move, it is pulled out; nonsense is refused in words.
    /// `wait moved` waits until the own body went so far from where the line found it.
    #[test]
    fn a_script_plays_a_pad_of_its_own_and_waits_for_a_walk() {
        use crate::pad::Control;
        let s = UiScript::parse(
            "pad plug\npad down cross\npad up r2\npad stick left 0 -1\npad stick right 0.5 0\n\
             pad trigger l2 1\npad unplug\nwait moved 200\nwait moved 50 3",
        )
        .unwrap();
        assert_eq!(
            staged(&s),
            [
                Cmd::Pad(PadLine::Plug(true)),
                Cmd::Pad(PadLine::Button(Control::Cross, true)),
                Cmd::Pad(PadLine::Button(Control::R2, false)),
                Cmd::Pad(PadLine::Stick(Control::LeftStick, (0.0, -1.0))),
                Cmd::Pad(PadLine::Stick(Control::RightStick, (0.5, 0.0))),
                Cmd::Pad(PadLine::Trigger(Control::L2, 1.0)),
                Cmd::Pad(PadLine::Plug(false)),
                Cmd::WaitMoved(200.0, PATIENCE.as_secs_f32()),
                Cmd::WaitMoved(50.0, 3.0),
            ]
        );
        for bad in [
            "pad",
            "pad press cross",
            "pad down start",
            "pad stick left 2 0",
            "pad stick middle 0 0",
            "pad trigger r2 -1",
            "wait moved",
            "wait moved -5",
            "wait moved far",
        ] {
            let e = UiScript::parse(bad)
                .err()
                .unwrap_or_else(|| panic!("{bad:?} was accepted"));
            assert!(e.starts_with("ui-script line 1"), "{e}");
        }
        // A pad's line is an event of its own, and the next line rests as any does.
        let mut s = UiScript::parse("pad plug\npad down cross").unwrap();
        let f = frames(&mut s, 4);
        assert_eq!(f[0], [Event::Pad(PadLine::Plug(true))]);
        assert!(f[1].is_empty() && f[2].is_empty());
        assert_eq!(f[3], [Event::Pad(PadLine::Button(Control::Cross, true))]);
        // The walk: from where the body stood when the line began.
        let mut s = UiScript::parse("wait moved 100 5").unwrap();
        let at = |x: f32| Game {
            at: Some(glam::Vec3::new(x, 0.0, 0.0)),
            ..Game::default()
        };
        let t0 = Instant::now();
        let ui = UiState::default();
        assert!(s.run(&ui, &at(50.0), t0, false).unwrap().is_empty());
        assert!(s.run(&ui, &at(120.0), t0, false).unwrap().is_empty());
        assert_eq!(s.at, 0, "70 of 100 units");
        s.run(&ui, &at(151.0), t0, false).unwrap();
        assert_eq!(s.at, 1, "done");
        let mut s = UiScript::parse("wait moved 100 5").unwrap();
        s.run(&ui, &at(0.0), t0, false).unwrap();
        let late = t0 + Duration::from_secs(6);
        let e = s.run(&ui, &at(30.0), late, false).unwrap_err();
        assert!(e.contains("went 30 of 100 units"), "{e}");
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

    /// CLIENT.md 9.1: `towards X Y` keeps the view turned at a place of the world, by where
    /// the own body stands in each frame, until the body is within 48 units of it.
    #[test]
    fn towards_turns_the_view_at_a_place_until_the_body_is_near_it() {
        let s = UiScript::parse("towards -2208 80448\ntowards 0 0 12.5").unwrap();
        assert_eq!(
            staged(&s),
            [
                Cmd::Towards(-2208.0, 80448.0, 30.0),
                Cmd::Towards(0.0, 0.0, 12.5)
            ]
        );
        for bad in [
            "towards",
            "towards 5",
            "towards a b",
            "towards 1 2 0",
            "towards 1 2 3 4",
        ] {
            assert!(UiScript::parse(bad).is_err(), "{bad:?} was accepted");
        }
        let ui = UiState::default();
        let t0 = Instant::now();
        let mut s = UiScript::parse("towards 1000 1000 5\nlook 90 0\nquit").unwrap();
        // Before the body is in the game nothing is turned.
        assert_eq!(s.run(&ui, &Game::default(), t0, false), Ok(vec![]));
        // The view goes where the place lies from the body, at the pitch it has: north-east
        // of the origin, then due north of a body that has come level with it in x.
        let mut game = Game {
            at: Some(glam::Vec3::new(0.0, 0.0, 24.0)),
            pitch: 8.0,
            ..Game::default()
        };
        assert_eq!(
            s.run(&ui, &game, t0, false),
            Ok(vec![Event::Look(45.0, 8.0)])
        );
        game.at = Some(glam::Vec3::new(1000.0, 500.0, 90.0));
        assert_eq!(
            s.run(&ui, &game, t0, false),
            Ok(vec![Event::Look(90.0, 8.0)])
        );
        // Within 48 units of it (the height does not count) the line is done, and the next
        // line runs after its two frames.
        game.at = Some(glam::Vec3::new(1000.0, 960.0, 700.0));
        assert_eq!(s.run(&ui, &game, t0, false), Ok(vec![]));
        assert_eq!(s.run(&ui, &game, t0, false), Ok(vec![]));
        assert_eq!(s.run(&ui, &game, t0, false), Ok(vec![]));
        assert_eq!(
            s.run(&ui, &game, t0, false),
            Ok(vec![Event::Look(90.0, 0.0)])
        );
        // A body that does not get there is given up on, in words that say where it stood.
        let mut s = UiScript::parse("towards 1000 1000 5").unwrap();
        game.at = Some(glam::Vec3::new(0.0, 1000.0, 24.0));
        assert!(s.run(&ui, &game, t0, false).is_ok());
        let late = s
            .run(&ui, &game, t0 + Duration::from_secs(6), false)
            .unwrap_err();
        assert!(
            late.contains("stood at 0,1000, 1000 units from 1000,1000"),
            "{late}"
        );
    }

    fn body(id: u32, name: &str, stance: u8, distance: f32) -> Body {
        Body {
            id,
            name: name.into(),
            stance,
            statuses: 0,
            distance,
            yaw: 0.0,
            at: glam::Vec3::new(distance, 0.0, 24.0),
        }
    }

    /// CLIENT.md 9.1: `go to` walks at a thing of the map or a body until it is near, and
    /// lets the key go; one that is there already is not walked to.
    #[test]
    fn a_script_walks_to_a_thing_by_what_it_is() {
        let mut s = UiScript::parse("go to gm_rack 70\ngo to \"Training Dummy\" 90").unwrap();
        assert_eq!(
            staged(&s),
            [
                Cmd::Go(Goal::Map("gm_rack".into()), 70.0),
                Cmd::Go(Goal::Body(Who::Named("Training Dummy".into())), 90.0)
            ]
        );
        // One of several by its key, looked at too; and a game master's hand on it.
        let door = "gm_fixture:door_hall";
        let text = format!("go to {door} 60\nlook at {door} 5\nfixture door_hall open");
        let one = UiScript::parse(&text).unwrap();
        assert_eq!(one.seeks(), Some(("gm_fixture", Some("door_hall"))));
        assert_eq!(
            staged(&one)[1..],
            [
                Cmd::LookAt(Goal::Map(door.into()), 5.0),
                Cmd::Fixture("door_hall".into(), "open".into())
            ]
        );
        assert!(UiScript::parse("fixture door_hall").is_err());
        for bad in ["go to", "go to gm_rack", "go to gm_rack near", "go home 5"] {
            assert!(UiScript::parse(bad).is_err(), "{bad:?} was accepted");
        }
        let (now, ui) = (Instant::now(), UiState::default());
        let w = Held::Key(KeyCode::KeyW);
        let mut game = Game::default();
        assert_eq!(s.seeks(), Some(("gm_rack", None)));
        assert_eq!(s.run(&ui, &game, now, false), Ok(vec![]), "not known yet");
        game.sought = Some((40.0, 300.0));
        let sets_out = vec![Event::Look(40.0, 0.0), Event::Hold(w, true)];
        assert_eq!(s.run(&ui, &game, now, false), Ok(sets_out));
        game.sought = Some((42.0, 120.0));
        let goes_on = vec![Event::Look(42.0, 0.0)];
        assert_eq!(s.run(&ui, &game, now, false), Ok(goes_on));
        game.sought = Some((42.0, 69.0));
        let there = vec![Event::Hold(w, false)];
        assert_eq!(s.run(&ui, &game, now, false), Ok(there));
        game.others = vec![body(7, "Training Dummy", 0, 80.0)];
        for _ in 0..4 {
            let near = s.run(&ui, &game, now, false).unwrap();
            assert!(near.is_empty(), "it stands beside it: {near:?}");
        }
        assert_eq!(s.seeks(), None);
    }

    /// CLIENT.md 9.1: `look at NAME` turns the view to the nearest body of that name, where
    /// the last frame drew it, and waits for one that is not there yet.
    #[test]
    fn a_script_looks_at_a_body_by_its_name() {
        let mut s = UiScript::parse("look at \"Training Dummy\" 20\nlook at front").unwrap();
        assert_eq!(
            staged(&s),
            [
                Cmd::LookAt(Goal::Body(Who::Named("Training Dummy".into())), 20.0),
                Cmd::LookAt(Goal::Body(Who::Front), 0.0)
            ]
        );
        for bad in ["look at", "look at \"Training Dummy\" up", "look at a b c"] {
            assert!(UiScript::parse(bad).is_err(), "{bad:?} was accepted");
        }
        let (now, ui) = (Instant::now(), UiState::default());
        let mut game = Game::default();
        assert_eq!(
            s.run(&ui, &game, now, false),
            Ok(vec![]),
            "nobody there yet"
        );
        game.others = vec![Body {
            yaw: 170.0,
            ..body(7, "Training Dummy", 0, 300.0)
        }];
        let turned = s.run(&ui, &game, now, false);
        assert_eq!(turned, Ok(vec![Event::Look(170.0, 20.0)]));
    }

    /// CLIENT.md 9.1: a line waits on what the game draws (a body's stance, a status on
    /// it, an own bolt in the air), lets the next line run in the frame it is seen, and
    /// gives up after its time saying where the body stood; `dump` lists the bodies.
    #[test]
    fn a_line_waits_on_the_game_and_gives_up_saying_where_it_stood() {
        use gm_core::sim::anim;
        use gm_core::vocab::Status;
        let s = UiScript::parse(
            "wait stance \"Sparring Master\" windup\nwait stance front recovery 5\n\
             wait status me burn 2.5\nwait bolt\nwait bolt 1",
        )
        .unwrap();
        let patience = PATIENCE.as_secs_f32();
        assert_eq!(
            staged(&s),
            [
                Cmd::WaitStance(Who::Named("Sparring Master".into()), anim::WINDUP, patience),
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
            "wait stance \"Sparring Master\" windup\nlook 90 0\nwait status front burn 1\nquit",
        )
        .unwrap();
        let ui = UiState::default();
        let t0 = Instant::now();
        let mut game = Game {
            own: Some(body(1, "Sola", anim::IDLE, 0.0)),
            others: vec![
                body(7, "Training Dummy", anim::IDLE, 208.0),
                body(9, "Sparring Master", anim::RUN, 300.0),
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
                && e.contains("\"Sparring Master\" windup statuses=none 300u"),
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
            )) && said.contains(&Event::Say("dump place 7 208.00 0.00 24.00".into())),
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

    /// CLIENT.md 9.1: `repeat N [NAME]` to `end` is unrolled when the script is read, its
    /// round in what the lines say; nonsense is refused with its line.
    #[test]
    fn a_repeat_is_unrolled_with_its_round_in_its_lines() {
        let s = UiScript::parse(
            "repeat 3\nshot a-{i}\nend\nrepeat 2 r\n  repeat 10 j\n    say {r}.{j}\n  end\nend\nquit",
        )
        .unwrap();
        let names: Vec<String> = s
            .cmds
            .iter()
            .map(|(_, c)| match c {
                super::super::Cmd::Stage(Cmd::Shot(n)) => n.clone(),
                super::super::Cmd::Say(t) => t.clone(),
                other => format!("{other:?}"),
            })
            .collect();
        assert_eq!(names.len(), 3 + 20 + 1);
        assert_eq!(names[..4], ["a-1", "a-2", "a-3", "1.01"]);
        assert_eq!(names[22], "2.10");
        assert_eq!(s.cmds[0].0, 2, "a line keeps its number in the file");
        assert_eq!(s.cmds[3].0, 6);
        for bad in [
            "repeat",
            "repeat 0",
            "repeat many",
            "repeat 10001",
            "repeat 3 Name",
            "repeat 3 i j",
            "end",
            "repeat 2\nshot a",
            "repeat 2\nrepeat 2\nend\nend",
            "repeat 1000 a\nrepeat 1000 b\nsay x\nend\nend",
            "repeat 2\nshot a{j}\nend",
        ] {
            let e = UiScript::parse(bad)
                .err()
                .unwrap_or_else(|| panic!("{bad:?} was accepted"));
            assert!(e.starts_with("ui-script"), "{e}");
        }
    }

    /// Review RA1, finding R1 (its test): CLIENT.md 9.1 says of a burst "The script's next
    /// line runs once every file is whole". A `press`, a `release` or a second `shots` right
    /// after a burst's line waits for the burst as any line does; before, all three came in
    /// one frame, and the app's `ask_burst` replaced burst `a` by burst `b`.
    #[test]
    fn ra1_a_line_after_a_burst_waits_for_the_burst() {
        let (ui, game, t0) = (UiState::default(), Game::default(), Instant::now());
        let mut s = UiScript::parse("shots 3 a\npress 1 0\nshots 2 b\nquit").unwrap();
        let first = s.run(&ui, &game, t0, false).unwrap();
        assert_eq!(
            first,
            [Event::Burst(3, "a".into())],
            "the frame that asks for burst `a` asks for nothing else"
        );
        // While the burst is kept, nothing runs; once it is whole, the press (after the rest
        // every line but the game's own takes) and the burst after it run together, as a
        // key and its burst do.
        assert!(s.run(&ui, &game, t0, true).unwrap().is_empty());
        let next = (0..10)
            .map(|_| s.run(&ui, &game, t0, false).unwrap())
            .find(|e| !e.is_empty());
        assert_eq!(
            next,
            Some(vec![
                Event::Hold(Held::Key(KeyCode::Digit1), true),
                Event::Burst(2, "b".into())
            ])
        );
    }

    /// Review RA1, R2 (report T3, 1.1): `press 1 0` then `shots 30 fb` keeps the press's
    /// frame, as BUILDING.md and CLIENT.md 9.1 now teach; `hold 1 0` does not (a hold ends
    /// only once a tick has read its key, so its burst begins a frame after the frame that
    /// drew the ability's first tick: the reviewer's test of `hold`, which fails, is why).
    #[test]
    fn a_burst_after_a_press_of_no_time_keeps_the_press_s_frame() {
        let (ui, t0) = (UiState::default(), Instant::now());
        let mut s = UiScript::parse("press 1 0\nshots 30 fb\nquit").unwrap();
        let game = Game::default();
        let f1 = s.run(&ui, &game, t0, false).unwrap();
        assert_eq!(
            f1,
            [
                Event::Hold(Held::Key(KeyCode::Digit1), true),
                Event::Burst(30, "fb".into())
            ],
            "the key goes down in the burst's first frame"
        );
    }

    /// Report T3, 1.4: a burst refused at the 1 GiB it may keep names its line and its step,
    /// as every other failure does: at 2560x1440, 72 frames are kept and 73 refused.
    #[test]
    fn a_burst_too_large_is_refused_at_its_line() {
        let (ui, t0) = (UiState::default(), Instant::now());
        let game = Game {
            window: (2560, 1440),
            ..Game::default()
        };
        let mut s = UiScript::parse("step the big one\nshots 72 fits\nquit").unwrap();
        let events: Vec<Event> = (0..4)
            .flat_map(|_| s.run(&ui, &game, t0, false).unwrap())
            .collect();
        assert!(
            events.contains(&Event::Burst(72, "fits".into())),
            "{events:?}"
        );
        let mut s = UiScript::parse("step the big one\nshots 73 big\nquit").unwrap();
        let e = (0..4)
            .find_map(|_| s.run(&ui, &game, t0, false).err())
            .expect("refused");
        assert!(e.starts_with("ui-script line 2"), "{e}");
        assert!(e.contains("the big one"), "{e}");
        assert!(
            e.contains("73 frames of 2560x1440 would keep 1026 MiB"),
            "{e}"
        );
    }

    /// Review RA1, finding R1 (its test): a `press` after a `shot` does not put its key down
    /// in the frame the picture is taken of (CLIENT.md 9.1: "no line after a `shot` runs
    /// before its file is whole").
    #[test]
    fn ra1_a_press_after_a_shot_waits_for_the_shot() {
        let (ui, game, t0) = (UiState::default(), Game::default(), Instant::now());
        let mut s = UiScript::parse("shot before\npress 1 0\nquit").unwrap();
        let first = s.run(&ui, &game, t0, false).unwrap();
        assert_eq!(first, [Event::Shot("before".into())]);
    }
}
