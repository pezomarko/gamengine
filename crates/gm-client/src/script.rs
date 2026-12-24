//! UI scripts (CLIENT.md 9): what a person would do, one line at a time, handed to the app
//! through the same entry points as real events. A gate drives the screens with one; a bug
//! report can carry one.
//!
//! ```text
//! wait screen characters        until that screen is up
//! field "Account name"          give the field with that label the keyboard
//! type someone@example.com      characters, as if typed
//! key Enter                     Enter | Escape | Tab | Backspace | Up | Down ...
//! click "New character"         the button, row or box with that text: pressed and let
//!                               go within one frame, so that nothing changes under it
//! dclick "Aldric"               the same, twice
//! expect "Aldric"               some text on the screen contains it
//! say at the characters         print `ui-script: at the characters`
//! where "Play"                  print `ui-script: where X Y Play`: its middle, in pixels
//! sleep 2
//! quit
//! ```
//!
//! `say` and `where` are for whoever runs the client from outside and sends it real input
//! (a gate with `xdotool`, a browser driven over its debugging port): they say when the
//! screen is ready for it, and where to click.
//!
//! The desktop client has more, for whoever stages the game and takes its picture
//! (`stage`, `scripts/dev/stage.sh`; the browser builds carry none of it):
//!
//! ```text
//! wait frames 3                 so many drawn frames
//! wait gone "entering"          until nothing on the screen says it
//! pointer 4 4                   the pointer there, in pixels (off whatever it lit up)
//! look 270 10                   the view turned there: yaw, and pitch (0 when left out)
//! hold W 1.5                    a key of the game held so long: W A S D Space Shift Ctrl X R Z
//!                               0-9, and the mouse's buttons Mouse1 Mouse2 (at the pointer)
//! step the creation screens     a name for what follows: a failure says it
//! shot 03-new-character         the next frame presented, as a picture (`--shots DIR`)
//! ```

use web_time::{Duration, Instant};

use crate::ui::{Key, UiState};

/// How long a line may wait for the screen to show what it needs: longer than the
/// screens themselves keep trying (an entry is asked for twenty times, a second apart).
const PATIENCE: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq)]
enum Cmd {
    WaitScreen(String),
    Type(String),
    Key(Key),
    /// A click on what says this; twice for a double click.
    Click(String, bool),
    /// The pointer over what says this, and left there (a tooltip, a hot slot).
    Hover(String),
    /// A drag (LOOK.md 2.4): a press on the first, the pointer moved to the second over
    /// a few frames, and let go there.
    Drag(String, String),
    Expect(String),
    /// A picture by its key is on the screen (LOOK.md 2.1).
    ExpectImage(String),
    Say(String),
    Where(String),
    Sleep(f32),
    /// Print every widget on the screen with its id (`UiState::dump`).
    Dump,
    Quit,
    /// What the desktop client does for whoever stages the game (`stage`).
    #[cfg(not(target_arch = "wasm32"))]
    Stage(stage::Cmd),
}

/// What the script does this frame, in the app's terms.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// The pointer goes here and the left button goes down (the second of a double click
    /// says so).
    Press {
        at: (f32, f32),
        double: bool,
    },
    Release,
    /// The pointer goes here, nothing pressed or let go.
    Move((f32, f32)),
    Text(String),
    Key(Key),
    /// A line for whoever runs the client.
    Say(String),
    Quit,
    /// The view turns to this yaw and pitch, in degrees.
    #[cfg(not(target_arch = "wasm32"))]
    Look(f32, f32),
    /// A key or a button of the game goes down (`true`) or is let go.
    #[cfg(not(target_arch = "wasm32"))]
    Hold(stage::Held, bool),
    /// The frame drawn now is kept as a picture of this name (`--shots DIR`); the script
    /// is not stepped again until it was (`App::run_script`).
    #[cfg(not(target_arch = "wasm32"))]
    Shot(String),
}

pub struct UiScript {
    cmds: Vec<(usize, Cmd)>,
    at: usize,
    /// When the line being run began to wait.
    since: Option<Instant>,
    /// A double click is two clicks, a frame apart: which one is next.
    phase: u8,
    /// Frames to let pass before the next line: what a line did is on the screen only a
    /// frame later, and the next line must act on that screen, not on the one before.
    rest: u8,
    /// Frames a `wait frames` has still to see.
    #[cfg(not(target_arch = "wasm32"))]
    frames: Option<u32>,
    /// The last `step` passed: where a failure says the script was.
    #[cfg(not(target_arch = "wasm32"))]
    step: Option<String>,
}

/// The text of a line's argument: in double quotes or bare.
fn argument(rest: &str) -> &str {
    let rest = rest.trim();
    rest.strip_prefix('"')
        .and_then(|r| r.strip_suffix('"'))
        .unwrap_or(rest)
}

impl UiScript {
    pub fn parse(text: &str) -> Result<UiScript, String> {
        let mut cmds = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let bad = |why: &str| format!("ui-script line {}: {why}: {line:?}", n + 1);
            let text = || {
                let t = argument(rest);
                if t.is_empty() {
                    Err(bad("says nothing"))
                } else {
                    Ok(t.to_string())
                }
            };
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(cmd) = stage::parse(word, rest) {
                cmds.push((n + 1, Cmd::Stage(cmd.map_err(bad)?)));
                continue;
            }
            let cmd = match word {
                "wait" => {
                    // `wait #id`: until the widget of that id is drawn and on.
                    if rest.trim().starts_with('#') {
                        Cmd::Expect(format!("{} on", rest.trim()))
                    } else {
                        let name = rest.trim().strip_prefix("screen").ok_or_else(|| {
                            bad("only a screen or a widget's #id can be waited for")
                        })?;
                        Cmd::WaitScreen(argument(name).to_string())
                    }
                }
                // A field is given the keyboard by a click on it.
                "field" | "click" => Cmd::Click(text()?, false),
                "dclick" => Cmd::Click(text()?, true),
                "hover" => Cmd::Hover(text()?),
                "drag" => {
                    // Two arguments, each quoted or bare: `drag sword weapon`,
                    // `drag "sword  slash +2.0%" weapon`.
                    let rest = rest.trim();
                    let (first, second) = if let Some(r) = rest.strip_prefix('"') {
                        let (a, b) = r.split_once('"').ok_or_else(|| bad("an unclosed quote"))?;
                        (a.to_string(), argument(b).to_string())
                    } else {
                        let (a, b) = rest
                            .split_once(char::is_whitespace)
                            .ok_or_else(|| bad("drag needs what and where"))?;
                        (a.to_string(), argument(b).to_string())
                    };
                    if first.is_empty() || second.is_empty() {
                        return Err(bad("drag needs what and where"));
                    }
                    Cmd::Drag(first, second)
                }
                // Quoted when it begins or ends with a space.
                "type" => Cmd::Type(text()?),
                "key" => Cmd::Key(Key::parse(rest.trim()).ok_or_else(|| bad("no such key"))?),
                "expect" => match rest.trim().strip_prefix("image ") {
                    Some(key) => Cmd::ExpectImage(argument(key).to_string()),
                    None => Cmd::Expect(text()?),
                },
                "say" => Cmd::Say(text()?),
                "where" => Cmd::Where(text()?),
                "sleep" => Cmd::Sleep(
                    rest.trim()
                        .parse()
                        .ok()
                        .filter(|s: &f32| s.is_finite() && *s >= 0.0)
                        .ok_or_else(|| bad("not a number of seconds"))?,
                ),
                "dump" => Cmd::Dump,
                "quit" => Cmd::Quit,
                _ => return Err(bad("no such command")),
            };
            cmds.push((n + 1, cmd));
        }
        Ok(UiScript {
            cmds,
            at: 0,
            since: None,
            phase: 0,
            rest: 0,
            #[cfg(not(target_arch = "wasm32"))]
            frames: None,
            #[cfg(not(target_arch = "wasm32"))]
            step: None,
        })
    }

    #[cfg(test)]
    fn done(&self) -> bool {
        self.at >= self.cmds.len()
    }

    fn next(&mut self) {
        self.at += 1;
        self.since = None;
        self.phase = 0;
        self.rest = 2;
    }

    /// One frame: what the script does now, given what the last frame showed. An error is
    /// the line that waited in vain, with what the screen showed instead.
    pub fn step(&mut self, ui: &UiState, now: Instant) -> Result<Vec<Event>, String> {
        if self.rest > 0 {
            self.rest -= 1;
            return Ok(Vec::new());
        }
        let Some((line, cmd)) = self.cmds.get(self.at).cloned() else {
            return Ok(Vec::new());
        };
        let since = *self.since.get_or_insert(now);
        let waited = now.duration_since(since);
        // A failure says the step it was in, after the line's number.
        #[cfg(not(target_arch = "wasm32"))]
        let line = stage::Line(line, self.step.clone());
        #[cfg(not(target_arch = "wasm32"))]
        if let Cmd::Stage(cmd) = &cmd {
            return match self.stage(cmd.clone(), waited, ui) {
                Ok(events) => Ok(events),
                Err(what) => {
                    // A line that asked by an id is told the ids there are.
                    if what.contains("\"#") || what.contains("\"no #") {
                        return Err(format!("ui-script line {line}: {what}; {}", ui.dump()));
                    }
                    let seen: Vec<&str> = ui.seen.iter().map(|s| s.text.as_str()).collect();
                    Err(format!(
                        "ui-script line {line}: {what}; the screen {:?} showed {seen:?}",
                        ui.screen
                    ))
                }
            };
        }
        let gave_up = |what: String| {
            let seen: Vec<&str> = ui.seen.iter().map(|s| s.text.as_str()).collect();
            Err(format!(
                "ui-script line {line}: {what}; the screen {:?} showed {seen:?}",
                ui.screen
            ))
        };
        match cmd {
            Cmd::WaitScreen(name) => {
                if ui.screen == name {
                    self.next();
                } else if waited > PATIENCE {
                    return gave_up(format!("the screen {name:?} did not come up"));
                }
                Ok(Vec::new())
            }
            Cmd::Expect(text) => {
                if ui.shows(&text) {
                    self.next();
                } else if waited > PATIENCE {
                    return gave_up(format!("nothing said {text:?}"));
                }
                Ok(Vec::new())
            }
            Cmd::ExpectImage(key) => {
                if ui.shows_image(&key) {
                    self.next();
                } else if waited > PATIENCE {
                    return gave_up(format!("no picture {key:?} was drawn"));
                }
                Ok(Vec::new())
            }
            // The pointer rests on anything that has an id, a button that is off too (its
            // reason is what the picture is taken for): only a click needs a thing that
            // takes one.
            Cmd::Hover(text) => match text
                .strip_prefix('#')
                .map_or_else(|| ui.find(&text), |id| ui.find_id(id))
            {
                Some(seen) => {
                    self.next();
                    Ok(vec![Event::Move(seen.rect.centre())])
                }
                None if waited > PATIENCE => gave_up(format!("nothing to hover says {text:?}")),
                None => Ok(Vec::new()),
            },
            Cmd::Drag(what, onto) => match (ui.find(&what), ui.find(&onto)) {
                // Press on the first; then, a frame at a time, move a quarter of the way,
                // halfway, three quarters and all the way (a drag must move four dots to be
                // one); then let go on the second.
                (Some(from), Some(to)) => {
                    let (a, b) = (from.rect.centre(), to.rect.centre());
                    let step = self.phase;
                    self.phase += 1;
                    let at = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    let events = match step {
                        0 => vec![Event::Press {
                            at: a,
                            double: false,
                        }],
                        1 => vec![Event::Move(at(0.25))],
                        2 => vec![Event::Move(at(0.5))],
                        3 => vec![Event::Move(at(0.75))],
                        4 => vec![Event::Move(b)],
                        _ => {
                            self.next();
                            vec![Event::Move(b), Event::Release]
                        }
                    };
                    Ok(events)
                }
                _ if waited > PATIENCE => {
                    gave_up(format!("nothing to drag from {what:?} onto {onto:?}"))
                }
                _ => Ok(Vec::new()),
            },
            Cmd::Click(text, twice) => match ui.find(&text) {
                // The press and the release in one frame: what is clicked cannot go
                // away between them. (Real input, a frame or more apart, is the gate's
                // to send: CLIENT.md 10.)
                Some(seen) => {
                    let double = self.phase == 1;
                    self.phase += 1;
                    if self.phase == if twice { 2 } else { 1 } {
                        self.next();
                    }
                    Ok(vec![
                        Event::Press {
                            at: seen.rect.centre(),
                            double,
                        },
                        Event::Release,
                    ])
                }
                None if waited > PATIENCE => gave_up(format!("nothing to click says {text:?}")),
                None => Ok(Vec::new()),
            },
            Cmd::Say(text) => {
                self.next();
                Ok(vec![Event::Say(text)])
            }
            Cmd::Where(text) => match ui.find(&text) {
                Some(seen) => {
                    let (x, y) = seen.rect.centre();
                    self.next();
                    Ok(vec![Event::Say(format!("where {x:.0} {y:.0} {text}"))])
                }
                None if waited > PATIENCE => gave_up(format!("nothing says {text:?}")),
                None => Ok(Vec::new()),
            },
            Cmd::Type(text) => {
                self.next();
                Ok(vec![Event::Text(text)])
            }
            Cmd::Key(key) => {
                self.next();
                Ok(vec![Event::Key(key)])
            }
            Cmd::Sleep(secs) => {
                if waited.as_secs_f32() >= secs {
                    self.next();
                }
                Ok(Vec::new())
            }
            Cmd::Dump => {
                self.next();
                Ok(ui
                    .dump()
                    .lines()
                    .map(|l| Event::Say(format!("dump {l}")))
                    .collect())
            }
            Cmd::Quit => {
                self.next();
                Ok(vec![Event::Quit])
            }
            // (Done above, before the lines that look at the screen.)
            #[cfg(not(target_arch = "wasm32"))]
            Cmd::Stage(_) => Ok(Vec::new()),
        }
    }
}

/// What a desktop client's script has beyond the screens' own commands, for whoever
/// stages the game and takes its picture (CLIENT.md 9, `scripts/dev/stage.sh`): frames
/// counted, the pointer put somewhere, the view turned, a key of the game held, the
/// parts of a script named, and `shot`. Not in the browser builds: their budget is for
/// what a player uses (WEB.md 9), and a page's pictures are its driver's to take.
#[cfg(not(target_arch = "wasm32"))]
pub mod stage {
    use std::fmt;

    use web_time::Duration;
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
            ("pointer", _) => match numbers(rest).as_deref() {
                Some(&[x, y]) => Ok(Cmd::Pointer(x, y)),
                _ => Err("pointer needs X and Y, in pixels"),
            },
            ("look", _) => match numbers(rest).as_deref() {
                Some(&[yaw]) => Ok(Cmd::Look(yaw, 0.0)),
                Some(&[yaw, pitch]) => Ok(Cmd::Look(yaw, pitch)),
                _ => Err("look needs a yaw, and may have a pitch, in degrees"),
            },
            ("hold", _) => match (Held::parse(first), numbers(more).as_deref()) {
                (None, _) => Err("no such key of the game"),
                (Some(held), Some(&[secs])) if secs >= 0.0 => Ok(Cmd::Hold(held, secs)),
                _ => Err("hold needs a key and a number of seconds"),
            },
            ("step" | "shot", _) if text.is_empty() => Err("says nothing"),
            ("step", _) => Ok(Cmd::Step(text.to_string())),
            // A file of the shots' directory and nowhere else.
            ("shot", _) => {
                let plain = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
                if text.starts_with('.') || text.len() > 80 || !text.chars().all(plain) {
                    Err("a shot's name is of letters, digits, - _ and .")
                } else {
                    Ok(Cmd::Shot(text.to_string()))
                }
            }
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
                // Down on the first frame, up when the time is over (counted from the press).
                Cmd::Hold(held, _) if self.phase == 0 => {
                    self.phase = 1;
                    vec![Event::Hold(held, true)]
                }
                Cmd::Hold(_, secs) if waited.as_secs_f32() < secs => Vec::new(),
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
            };
            Ok(events)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{Rect, Seen, SeenKind};
    use winit::event::MouseButton;
    use winit::keyboard::KeyCode;

    fn screen(name: &str, seen: &[(&str, SeenKind)]) -> UiState {
        let mut state = UiState::default();
        state.screen = name.into();
        state.seen = seen
            .iter()
            .enumerate()
            .map(|(i, (text, kind))| Seen {
                kind: *kind,
                text: text.to_string(),
                rect: Rect::new(100.0, 40.0 * i as f32, 80.0, 20.0),
                ..Seen::default()
            })
            .collect();
        state
    }

    #[test]
    fn a_script_is_read_line_by_line_and_nonsense_is_refused_with_its_line() {
        let s = UiScript::parse(
            "# a comment\n\nwait screen login\nfield email\ntype  a b \nkey Enter\n\
             click \"New character\"\ndclick Aldric\nexpect \"in the arena\"\nsay ready\n\
             where \"Play\"\nsleep 1.5\nquit\n",
        )
        .unwrap();
        let cmds: Vec<Cmd> = s.cmds.iter().map(|c| c.1.clone()).collect();
        assert_eq!(
            cmds,
            [
                Cmd::WaitScreen("login".into()),
                Cmd::Click("email".into(), false),
                Cmd::Type("a b".into()),
                Cmd::Key(Key::Enter),
                Cmd::Click("New character".into(), false),
                Cmd::Click("Aldric".into(), true),
                Cmd::Expect("in the arena".into()),
                Cmd::Say("ready".into()),
                Cmd::Where("Play".into()),
                Cmd::Sleep(1.5),
                Cmd::Quit,
            ]
        );
        assert_eq!(s.cmds[0].0, 3, "lines are counted as the file has them");
        for bad in [
            "dance",
            "key Hyper",
            "sleep long",
            "wait for it",
            "click",
            "sleep -1",
        ] {
            let e = UiScript::parse(bad)
                .err()
                .unwrap_or_else(|| panic!("{bad:?} was accepted"));
            assert!(e.starts_with("ui-script line 1"), "{e}");
        }
    }

    /// The script's next act: the frames it rests between lines are let pass.
    fn act(s: &mut UiScript, ui: &UiState, now: Instant) -> Result<Vec<Event>, String> {
        while s.rest > 0 {
            assert_eq!(s.step(ui, now), Ok(vec![]));
        }
        s.step(ui, now)
    }

    #[test]
    fn a_script_waits_for_the_screen_clicks_what_it_names_and_gives_up_in_words() {
        let mut s =
            UiScript::parse("wait screen login\nclick \"Log in\"\ndclick Aldric\ntype x\nquit")
                .unwrap();
        let t0 = Instant::now();
        let boot = screen("", &[]);
        assert_eq!(act(&mut s, &boot, t0), Ok(vec![]), "not there yet: wait");
        let login = screen(
            "login",
            &[
                ("Log in to play", SeenKind::Label),
                ("Log in", SeenKind::Button),
            ],
        );
        assert_eq!(act(&mut s, &login, t0), Ok(vec![]));
        // After a line the script lets two frames pass: what the line did is on the
        // screen only then, and the next line must act on that.
        assert_eq!(s.step(&login, t0), Ok(vec![]));
        assert_eq!(s.step(&login, t0), Ok(vec![]));
        // The button, not the label that also says it; pressed and let go in one frame.
        let at = (140.0, 50.0);
        assert_eq!(
            s.step(&login, t0),
            Ok(vec![Event::Press { at, double: false }, Event::Release])
        );
        // A double click: two clicks a frame apart, the second marked as the second.
        let list = screen("characters", &[("Aldric  blade", SeenKind::Row)]);
        let at = (140.0, 10.0);
        assert_eq!(
            act(&mut s, &list, t0),
            Ok(vec![Event::Press { at, double: false }, Event::Release])
        );
        assert_eq!(
            s.step(&list, t0),
            Ok(vec![Event::Press { at, double: true }, Event::Release])
        );
        assert_eq!(act(&mut s, &list, t0), Ok(vec![Event::Text("x".into())]));
        assert_eq!(act(&mut s, &list, t0), Ok(vec![Event::Quit]));
        assert!(s.done());
        assert_eq!(act(&mut s, &list, t0), Ok(vec![]));

        // What the one outside is told: a word, and where something is.
        let mut s = UiScript::parse("say the list is up\nwhere Aldric\nwhere Brena").unwrap();
        assert_eq!(
            act(&mut s, &list, t0),
            Ok(vec![Event::Say("the list is up".into())])
        );
        assert_eq!(
            act(&mut s, &list, t0),
            Ok(vec![Event::Say("where 140 10 Aldric".into())])
        );
        assert_eq!(act(&mut s, &list, t0), Ok(vec![]), "not there: wait");

        // What never shows up is given up on, with the line and what was there instead.
        let mut s = UiScript::parse("expect \"Brena\"").unwrap();
        assert_eq!(s.step(&list, t0), Ok(vec![]));
        let late = t0 + PATIENCE + Duration::from_secs(1);
        let e = s.step(&list, late).unwrap_err();
        assert!(
            e.contains("line 1") && e.contains("Brena") && e.contains("Aldric  blade"),
            "{e}"
        );
    }

    /// CLIENT.md 9, since 2026-12-23: a line addresses a widget by its `#id`.
    #[test]
    fn a_widget_is_addressed_by_its_id() {
        use crate::id;
        let mut state = UiState::default();
        state.screen = "travel".into();
        let widget = |id: crate::ui::Id, kind, text: &str, y: f32, off: bool| Seen {
            kind,
            id: Some(id),
            text: text.to_string(),
            rect: Rect::new(100.0, y, 80.0, 20.0),
            off,
            ..Seen::default()
        };
        state.seen = vec![
            widget(
                id!("travel.go"),
                SeenKind::Label,
                "Go (off: locked)",
                0.0,
                true,
            ),
            widget(id!("travel.back"), SeenKind::Button, "Natrag", 40.0, false),
        ];
        let t0 = Instant::now();
        let mut s = UiScript::parse(
            "expect #travel.go\nexpect #travel.go off\nexpect no #travel.zones\nwait #travel.back\n\
             expect #travel.back says \"Natrag\"\nclick #travel.back\ndump\n",
        )
        .unwrap();
        let mut out = Vec::new();
        for _ in 0..40 {
            out.extend(s.step(&state, t0).unwrap());
        }
        assert!(s.done());
        assert!(
            out.contains(&Event::Press {
                at: (140.0, 50.0),
                double: false
            }),
            "{out:?}"
        );
        assert!(
            out.contains(&Event::Say("dump #travel.back Button \"Natrag\"".into())),
            "{out:?}"
        );
        // What is off is drawn but takes no click: the line waits, and gives up in words.
        let mut s = UiScript::parse("click #travel.go\n").unwrap();
        assert_eq!(s.step(&state, t0).unwrap(), Vec::new());
        let late = t0 + PATIENCE + Duration::from_secs(1);
        assert!(
            s.step(&state, late)
                .unwrap_err()
                .contains("nothing to click says \"#travel.go\"")
        );
    }

    /// A line of the desktop client's own.
    fn staged(line: &(usize, Cmd)) -> stage::Cmd {
        match &line.1 {
            Cmd::Stage(cmd) => cmd.clone(),
            other => panic!("{other:?} is not one of the stage's"),
        }
    }

    #[test]
    fn a_script_names_its_steps_waits_for_frames_and_asks_for_pictures() {
        let s = UiScript::parse(
            "step the list\nwait frames 3\nwait gone \"entering\"\npointer 4 5.5\nshot 01-list_a.b",
        )
        .unwrap();
        let cmds: Vec<stage::Cmd> = s.cmds.iter().map(staged).collect();
        assert_eq!(
            cmds,
            [
                stage::Cmd::Step("the list".into()),
                stage::Cmd::WaitFrames(3),
                stage::Cmd::WaitGone("entering".into()),
                stage::Cmd::Pointer(4.0, 5.5),
                stage::Cmd::Shot("01-list_a.b".into()),
            ]
        );
        let s = UiScript::parse("look 270\nlook 90 -15\nhold W 1.5\nhold 3 0\nhold Mouse1 0.2")
            .unwrap();
        let cmds: Vec<stage::Cmd> = s.cmds.iter().map(staged).collect();
        assert_eq!(
            cmds,
            [
                stage::Cmd::Look(270.0, 0.0),
                stage::Cmd::Look(90.0, -15.0),
                stage::Cmd::Hold(stage::Held::Key(KeyCode::KeyW), 1.5),
                stage::Cmd::Hold(stage::Held::Key(KeyCode::Digit3), 0.0),
                stage::Cmd::Hold(stage::Held::Mouse(MouseButton::Left), 0.2),
            ]
        );
        // A picture is a file of the shots' directory and nowhere else.
        for bad in [
            "shot",
            "shot a/b",
            "shot ../up",
            "shot .hidden",
            "shot two words",
            "wait frames many",
            "wait gone",
            "pointer 4",
            "pointer here there",
            "look",
            "look 1 2 3",
            "hold W",
            "hold Q 1",
            "hold W -1",
            "hold 12 1",
            "step",
        ] {
            let e = UiScript::parse(bad)
                .err()
                .unwrap_or_else(|| panic!("{bad:?} was accepted"));
            assert!(e.starts_with("ui-script line 1"), "{e}");
        }

        let mut s = UiScript::parse(
            "step the list\nwait frames 3\nwait gone \"entering\"\npointer 4 5\nshot list\nclick Brena",
        )
        .unwrap();
        let t0 = Instant::now();
        let entering = screen("entering", &[("entering town", SeenKind::Label)]);
        let list = screen("characters", &[("Aldric  blade", SeenKind::Row)]);
        // The step is said, and the next line runs on the very next frame.
        assert_eq!(
            s.step(&entering, t0),
            Ok(vec![Event::Say("step the list".into())])
        );
        // Three drawn frames, then the two every line is followed by.
        for frame in 0..5 {
            assert_eq!(s.step(&entering, t0), Ok(vec![]), "frame {frame}");
            assert_eq!(s.at, if frame < 2 { 1 } else { 2 }, "frame {frame}");
        }
        // While the screen still says it, the script waits.
        assert_eq!(s.step(&entering, t0), Ok(vec![]));
        assert_eq!(s.at, 2);
        assert_eq!(act(&mut s, &list, t0), Ok(vec![]));
        assert_eq!(act(&mut s, &list, t0), Ok(vec![Event::Move((4.0, 5.0))]));
        assert_eq!(act(&mut s, &list, t0), Ok(vec![Event::Shot("list".into())]));
        // A failure says the step it was in.
        assert_eq!(act(&mut s, &list, t0), Ok(vec![]));
        let late = t0 + PATIENCE + Duration::from_secs(1);
        let e = s.step(&list, late).unwrap_err();
        assert!(
            e.contains("line 6 (step \"the list\")") && e.contains("Brena"),
            "{e}"
        );
        // A key of the game: down, held for its time, let go; then the view turned.
        let mut s = UiScript::parse("hold W 2\nlook 90 10").unwrap();
        let w = stage::Held::Key(KeyCode::KeyW);
        assert_eq!(s.step(&list, t0), Ok(vec![Event::Hold(w, true)]));
        assert_eq!(s.step(&list, t0 + Duration::from_secs(1)), Ok(vec![]));
        assert_eq!(
            s.step(&list, t0 + Duration::from_secs(2)),
            Ok(vec![Event::Hold(w, false)])
        );
        assert_eq!(act(&mut s, &list, t0), Ok(vec![Event::Look(90.0, 10.0)]));
        // And what does not go away is given up on in words.
        let mut s = UiScript::parse("wait gone Aldric").unwrap();
        assert_eq!(s.step(&list, t0), Ok(vec![]));
        let e = s.step(&list, late).unwrap_err();
        assert!(e.contains("still said \"Aldric\""), "{e}");
    }
}
