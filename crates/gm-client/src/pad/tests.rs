use super::*;
use crate::keys::{Action, Style};

fn near(a: (f32, f32), b: (f32, f32)) -> bool {
    (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4
}

/// MODES.md 18: inside the dead zone a stick is at rest; past it the rest of its travel is
/// stretched to the whole, so the first step past the line is a small one, and the whole
/// push (nearly the edge, at any angle) is 1. The look's curve squares the push.
#[test]
fn a_stick_rests_inside_its_dead_zone_and_grows_smoothly_past_it() {
    let dead = DEAD_ZONE;
    assert_eq!(shaped((0.0, 0.0), dead), (0.0, 0.0));
    assert_eq!(shaped((0.11, 0.0), dead), (0.0, 0.0), "inside the zone");
    assert_eq!(
        shaped((0.06, -0.06), dead),
        (0.0, 0.0),
        "radial: a diagonal too"
    );
    let just = shaped((dead + 0.01, 0.0), dead);
    assert!(
        just.0 > 0.0 && just.0 < 0.02,
        "a small step past the line: {just:?}"
    );
    assert!(
        near(shaped((0.96, 0.0), dead), (1.0, 0.0)),
        "the edge is the whole"
    );
    assert!(near(shaped((0.0, -1.0), dead), (0.0, -1.0)));
    let diagonal = shaped((0.8, 0.8), dead);
    assert!(
        (diagonal.0.hypot(diagonal.1) - 1.0).abs() < 1e-4,
        "{diagonal:?}"
    );
    assert!((diagonal.0 - diagonal.1).abs() < 1e-6, "the way is kept");
    // Half way past the zone is half the push: a walk at half speed.
    let half = shaped((dead + (1.0 - dead - 0.05) / 2.0, 0.0), dead);
    assert!((half.0 - 0.5).abs() < 1e-4, "{half:?}");
    assert_eq!(shaped((f32::NAN, 0.0), dead), (0.0, 0.0));
    // A dead zone of nothing reads the stick as it is (but for the edge).
    assert!(near(shaped((0.5, 0.0), 0.0), (0.5 / 0.95, 0.0)));
    // The curve: half the push turns a quarter as fast, the whole as fast as the step says.
    assert!(near(curved((0.5, 0.0)), (0.25, 0.0)));
    assert!(near(curved((0.0, -1.0)), (0.0, -1.0)));
    assert!(near(curved((0.3, 0.4)), (0.15, 0.2)), "its way is kept");
    assert_eq!(
        (look_rate(1), look_rate(5), look_rate(10)),
        (60.0, 180.0, 330.0)
    );
    assert_eq!(look_rate(0), 60.0);
}

fn pad_of(state: State) -> Pad {
    Pad::new(Box::new(Fake { state }))
}

fn on(buttons: &[Control]) -> State {
    let mut s = State {
        connected: true,
        ..State::default()
    };
    for b in buttons {
        s.set(*b, true);
    }
    s
}

/// The fake's state, set by the test between reads.
fn set(pad: &mut Pad, state: State) {
    pad.scripted = Some(Fake { state });
}

/// A press is told once, in the frame it went down; a release once; a trigger is down by
/// its travel from 0.35 and up again under 0.25, by its bit as well.
#[test]
fn a_press_and_a_release_are_told_once_and_a_trigger_by_its_travel() {
    let t = Tuning::default();
    let mut pad = pad_of(on(&[]));
    let f = pad.poll(&t);
    assert!(f.connected && f.changed && f.pressed.is_empty());
    set(&mut pad, on(&[Control::Cross, Control::Up]));
    let f = pad.poll(&t);
    assert_eq!(f.pressed, [Control::Cross, Control::Up]);
    assert!(f.holds(Control::Cross) && !f.changed);
    let f = pad.poll(&t);
    assert!(
        f.pressed.is_empty() && f.holds(Control::Cross),
        "held: no second press"
    );
    set(&mut pad, on(&[Control::Up]));
    assert_eq!(pad.poll(&t).released, [Control::Cross]);
    let travel = |v: f32| State {
        r2: v,
        ..on(&[Control::Up])
    };
    for (v, down, told) in [
        (0.3, false, None),
        (0.36, true, Some(true)),
        (0.3, true, None),
        (0.26, true, None),
        (0.2, false, Some(false)),
    ] {
        set(&mut pad, travel(v));
        let f = pad.poll(&t);
        assert_eq!(f.holds(Control::R2), down, "R2 at {v}");
        match told {
            Some(true) => assert_eq!(f.pressed, [Control::R2], "at {v}"),
            Some(false) => assert_eq!(f.released, [Control::R2], "at {v}"),
            None => assert!(f.pressed.is_empty() && f.released.is_empty(), "at {v}"),
        }
    }
    // A pad with no travel reported, only the trigger's bit.
    set(&mut pad, on(&[Control::L2]));
    assert_eq!(pad.poll(&t).pressed, [Control::L2]);
}

/// MODES.md 18: a pad plugged in is told, its controls read; pulled out, everything it held
/// comes up at once and its words are no longer the game's; plugged in again, it reads anew.
#[test]
fn a_pad_comes_and_goes_and_what_it_held_comes_up_with_it() {
    let t = Tuning::default();
    let mut pad = pad_of(State::default());
    let f = pad.poll(&t);
    assert!(!f.connected && !f.changed && !pad.connected());
    set(&mut pad, on(&[]));
    let f = pad.poll(&t);
    assert!(f.connected && f.changed && pad.connected());
    assert!(!pad.named(), "plugged in, not yet used");
    set(
        &mut pad,
        State {
            left: (0.0, -1.0),
            ..on(&[Control::L1, Control::R2])
        },
    );
    let f = pad.poll(&t);
    assert!(pad.named(), "used: the game names its controls");
    assert_eq!(f.pressed, [Control::L1, Control::R2]);
    assert!(near(f.left, (0.0, -1.0)));
    let mut hands = Hands::default();
    let held = hands.play(&f, Style::Action);
    assert!(held.contains(&Act::Action(Action::Guard, true)));
    // Pulled out with both held.
    set(&mut pad, State::default());
    let f = pad.poll(&t);
    assert!(!f.connected && f.changed && !pad.named());
    assert_eq!(f.released, [Control::L1, Control::R2]);
    assert_eq!(f.left, (0.0, 0.0));
    let up = hands.play(&f, Style::Action);
    assert_eq!(
        up,
        [
            Act::Action(Action::Guard, false),
            Act::Action(Action::Attack, false)
        ]
    );
    // And again: a fresh pad, nothing held over.
    set(&mut pad, on(&[Control::Cross]));
    let f = pad.poll(&t);
    assert!(f.changed && f.connected);
    assert_eq!(f.pressed, [Control::Cross]);
}

/// What a control pressed alone, and with R1 held, does in a style.
fn does(style: Style, c: Control, second: bool) -> Vec<Action> {
    let mut hands = Hands::default();
    let mut f = Frame {
        connected: true,
        pressed: vec![c],
        held: c.bit(),
        ..Frame::default()
    };
    if second {
        f.held |= SECOND.bit();
    }
    hands
        .play(&f, style)
        .into_iter()
        .map(|a| match a {
            Act::Action(a, true) => a,
            other => panic!("{other:?}"),
        })
        .collect()
}

/// MODES.md 18's table, button by button in each style: what the docs' two third-person
/// styles do under the mouse and the keys (4.6, 5.5) is under the same fingers of a pad in
/// both, and First Person has its gun's where the others have a guard.
#[test]
fn each_button_does_its_action_in_each_style() {
    use Action as A;
    use Control as C;
    let every = [Style::Action, Style::Rpg, Style::Fps];
    for style in every {
        let at = |c, second| does(style, c, second);
        assert_eq!(at(C::R2, false), [A::Attack], "{style:?}");
        assert_eq!(at(C::Circle, false), [A::Crouch], "{style:?}");
        assert_eq!(at(C::Triangle, false), [A::Sit], "{style:?}");
        assert_eq!(at(C::Square, false), [A::Use], "{style:?}");
        assert_eq!(at(C::Options, false), [A::Menu], "{style:?}");
        assert_eq!(at(C::Touchpad, false), [A::OpenJourney], "{style:?}");
        for (n, c) in [C::Up, C::Right, C::Down, C::Left].into_iter().enumerate() {
            assert_eq!(at(c, false), [A::Item(n as u8 + 1)], "{style:?} {c:?}");
        }
        for (n, c) in [C::Square, C::Triangle, C::Circle, C::Cross]
            .into_iter()
            .enumerate()
        {
            assert_eq!(at(c, true), [A::Skill(n as u8 + 1)], "{style:?} R1+{c:?}");
        }
        assert_eq!(at(C::Touchpad, true), [A::OpenBag]);
        assert_eq!(at(C::Options, true), [A::Controls]);
        assert_eq!(at(C::Left, true), [A::Chat]);
        assert_eq!(at(C::R3, true), [A::Report]);
        assert_eq!(at(C::L1, true), [A::StallOpen]);
        assert_eq!(at(C::L2, true), [A::StallClose]);
        assert_eq!(at(C::R2, true), [A::Travel]);
        assert_eq!(at(C::L3, true), [A::Viewport]);
        // R1 alone is the second set's hand, and nothing; so are Share and PS.
        for c in [C::R1, C::Share, C::Ps] {
            assert!(at(c, false).is_empty(), "{style:?} {c:?}");
        }
    }
    // The action style: the jump is the dodge with a dash ready, as Space is; the lock R3.
    assert_eq!(does(Style::Action, C::Cross, false), [A::Jump, A::Dodge]);
    assert_eq!(does(Style::Action, C::L2, false), [A::Second]);
    assert_eq!(does(Style::Action, C::L1, false), [A::Guard]);
    assert_eq!(does(Style::Action, C::R3, false), [A::Lock]);
    assert!(does(Style::Action, C::L3, false).is_empty());
    // Classic: the second move at the target, the guard, the next enemy on R3.
    assert_eq!(does(Style::Rpg, C::Cross, false), [A::Jump]);
    assert_eq!(does(Style::Rpg, C::L2, false), [A::Second]);
    assert_eq!(does(Style::Rpg, C::L1, false), [A::Guard]);
    assert_eq!(does(Style::Rpg, C::R3, false), [A::NextTarget]);
    // First Person: the sights on L2, a reload where a guard would be, a soft walk on L3,
    // the long gun, the pistol and the knife on R1 and the d-pad.
    assert_eq!(does(Style::Fps, C::L2, false), [A::Scope]);
    assert_eq!(does(Style::Fps, C::L1, false), [A::Reload]);
    assert_eq!(does(Style::Fps, C::L3, false), [A::Walk]);
    assert!(does(Style::Fps, C::R3, false).is_empty());
    for (n, c) in [C::Up, C::Right, C::Down].into_iter().enumerate() {
        assert_eq!(does(Style::Fps, c, true), [A::Weapon(n as u8 + 1)]);
    }
    assert!(
        does(Style::Action, C::Up, true).is_empty(),
        "no weapons but a gun's"
    );
}

/// What a control's press did is let go with that control: R1 let go first does not turn a
/// held skill into the item on the same button, and R1 pressed after it does not either.
#[test]
fn a_release_lets_go_of_what_the_press_did() {
    let mut hands = Hands::default();
    let frame = |pressed: &[Control], released: &[Control], held: &[Control]| Frame {
        connected: true,
        pressed: pressed.to_vec(),
        released: released.to_vec(),
        held: held.iter().fold(0, |b, c| b | c.bit()),
        ..Frame::default()
    };
    let (r1, sq) = (Control::R1, Control::Square);
    assert!(
        hands
            .play(&frame(&[r1], &[], &[r1]), Style::Action)
            .is_empty()
    );
    let down = hands.play(&frame(&[sq], &[], &[r1, sq]), Style::Action);
    assert_eq!(down, [Act::Action(Action::Skill(1), true)]);
    assert!(
        hands
            .play(&frame(&[], &[r1], &[sq]), Style::Action)
            .is_empty()
    );
    let up = hands.play(&frame(&[], &[sq], &[]), Style::Action);
    assert_eq!(up, [Act::Action(Action::Skill(1), false)]);
    // Held before R1: the button's own action, let go as itself.
    let down = hands.play(&frame(&[sq], &[], &[sq]), Style::Action);
    assert_eq!(down, [Act::Action(Action::Use, true)]);
    hands.play(&frame(&[r1], &[], &[r1, sq]), Style::Action);
    let up = hands.play(&frame(&[], &[sq], &[r1]), Style::Action);
    assert_eq!(up, [Act::Action(Action::Use, false)]);
    // Let go elsewhere (a screen came up): nothing is let go twice.
    hands.play(&frame(&[Control::L1], &[], &[Control::L1]), Style::Action);
    hands.forget();
    assert!(
        hands
            .play(&frame(&[], &[Control::L1], &[]), Style::Action)
            .is_empty()
    );
}

/// CLIENT.md 3, a pad on the screens: Cross is Enter on the focus until the stick moves the
/// pointer, then the left button where it is (down and up with Cross: a drag); the d-pad
/// is the arrows, a held one repeating; L1 and R1 the focus back and on; Circle and Options
/// Escape; the touch pad the journey's key.
#[test]
fn on_a_screen_the_pad_moves_the_focus_or_the_pointer_and_cross_presses() {
    let mut hands = Hands::default();
    let press = |c: Control| Frame {
        connected: true,
        pressed: vec![c],
        held: c.bit(),
        ..Frame::default()
    };
    let release = |c: Control| Frame {
        connected: true,
        released: vec![c],
        ..Frame::default()
    };
    assert_eq!(
        hands.screens(&press(Control::Cross), 0.016),
        [Act::Key(Key::Enter)]
    );
    assert!(hands.screens(&release(Control::Cross), 0.016).is_empty());
    for (c, key) in [
        (Control::Circle, Key::Escape),
        (Control::Options, Key::Escape),
        (Control::Touchpad, Key::Journey),
        (Control::L1, Key::BackTab),
        (Control::R1, Key::Tab),
    ] {
        assert_eq!(hands.screens(&press(c), 0.016), [Act::Key(key)], "{c:?}");
        hands.screens(&release(c), 0.016);
    }
    // The stick moves the pointer: Cross is the button where it is, down and up.
    let pushed = Frame {
        connected: true,
        left: (0.5, 0.0),
        ..Frame::default()
    };
    assert!(hands.screens(&pushed, 0.016).is_empty());
    assert!(hands.pointing);
    assert_eq!(
        hands.screens(&press(Control::Cross), 0.016),
        [Act::Click(true)]
    );
    assert_eq!(
        hands.screens(&release(Control::Cross), 0.016),
        [Act::Click(false)]
    );
    // A screen that goes away under Cross held lets the button come up in the game.
    assert_eq!(
        hands.screens(&press(Control::Cross), 0.016),
        [Act::Click(true)]
    );
    assert_eq!(
        hands.play(&Frame::default(), Style::Action),
        [Act::Click(false)]
    );
    assert!(hands.play(&Frame::default(), Style::Action).is_empty());
    hands.screens(&pushed, 0.016);
    // The d-pad takes the focus back, and repeats after 0.4 s, every 0.08 s.
    assert_eq!(
        hands.screens(&press(Control::Down), 0.016),
        [Act::Key(Key::Down)]
    );
    assert!(!hands.pointing);
    let held = Frame {
        connected: true,
        held: Control::Down.bit(),
        ..Frame::default()
    };
    assert!(hands.screens(&held, 0.3).is_empty());
    assert_eq!(hands.screens(&held, 0.11), [Act::Key(Key::Down)]);
    assert!(hands.screens(&held, 0.05).is_empty());
    assert_eq!(hands.screens(&held, 0.04), [Act::Key(Key::Down)]);
    hands.screens(&release(Control::Down), 0.016);
    assert!(hands.screens(&held, 1.0).is_empty(), "let go: no repeat");
    // A button of the game does nothing on a screen.
    assert!(hands.screens(&press(Control::R2), 0.016).is_empty());
    assert_eq!(
        hands.screens(&press(Control::Cross), 0.016),
        [Act::Key(Key::Enter)]
    );
}

/// A script's name for each button is its own, and goes back to it.
#[test]
fn every_button_has_a_script_name_and_a_cap() {
    for c in Control::BUTTONS {
        assert_eq!(Control::parse(c.word()), Some(c));
        assert!(!c.cap().is_empty() && !c.name().is_empty());
        assert!(c.name().is_ascii(), "{c:?}: a sentence spells it");
    }
    assert_eq!(Control::parse("start"), None);
    assert_eq!(crate::keys::spelled("R1+\u{25a1}"), "R1+Square");
    assert_eq!(
        crate::keys::spelled("R1+\u{25a1}\u{25b3}"),
        "R1+Square Triangle"
    );
    assert_eq!(crate::keys::spelled("\u{25b2}"), "D-pad up");
    assert_eq!(crate::keys::spelled("Shift"), "Shift");
}

/// MODES.md 18, WORDS.md 3.8: where the game names a key it names the pad's control once
/// the pad was the hands' last: a sentence spells a picture by its name, a sentence's caps
/// are the pictures, and the four keys of walking are the one stick; the keyboard's as ever.
#[test]
fn the_game_s_words_name_the_pad_s_controls() {
    use crate::keys::Platform;
    use crate::notice::Piece;
    let said = crate::words::caps(
        "{k.skill1} for the first skill, {k.use} to use",
        Style::Action,
        Platform::Pad,
    );
    assert_eq!(said, "R1+Square for the first skill, Square to use");
    let keyboard = crate::words::caps(
        "{k.skill1} for the first skill",
        Style::Action,
        Platform::Native,
    );
    assert_eq!(keyboard, "1 for the first skill");
    let caps: Vec<String> = crate::notice::pieces(
        "{k.move} to walk, {k.jump} to jump",
        Style::Rpg,
        Platform::Pad,
    )
    .into_iter()
    .filter_map(|p| match p {
        Piece::Cap(cap) => Some(cap),
        Piece::Words(_) => None,
    })
    .collect();
    assert_eq!(caps, ["L stick", "\u{2715}"]);
    let keys: Vec<String> = crate::notice::pieces("{k.move} to walk", Style::Rpg, Platform::Native)
        .into_iter()
        .filter_map(|p| match p {
            Piece::Cap(cap) => Some(cap),
            Piece::Words(_) => None,
        })
        .collect();
    assert_eq!(keys, ["W", "A", "S", "D"]);
}

#[cfg(target_os = "linux")]
mod linux_tests {
    use super::super::linux::code::*;
    use super::super::linux::{Evdev, Event, Identity};
    use super::*;
    use std::path::{Path, PathBuf};

    /// A directory of its own for a test's devices: `sys/eventN/device/...` as sysfs has
    /// them, `dev/eventN` holding the events the device "sends" (then its end: pulled out).
    struct Devices {
        root: PathBuf,
    }

    impl Devices {
        fn new(name: &str) -> Devices {
            let root = std::env::temp_dir().join(format!("gm-pad-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(root.join("sys")).unwrap();
            std::fs::create_dir_all(root.join("dev")).unwrap();
            Devices { root }
        }

        fn backend(&self) -> Evdev {
            Evdev::in_dirs(self.root.join("sys"), self.root.join("dev"))
        }

        /// A device in sysfs: its ids, its name, the keys and axes it reports (as bit
        /// numbers), and its node with these events in it (none: no node).
        fn add(
            &self,
            n: u32,
            ids: (u16, u16, u16),
            name: &str,
            keys: &[u16],
            abs: &[u16],
            events: Option<&[Event]>,
        ) {
            let device = self.root.join(format!("sys/event{n}/device"));
            std::fs::create_dir_all(device.join("id")).unwrap();
            std::fs::create_dir_all(device.join("capabilities")).unwrap();
            let write = |p: &str, text: String| std::fs::write(device.join(p), text).unwrap();
            write("id/bustype", format!("{:04x}\n", ids.0));
            write("id/vendor", format!("{:04x}\n", ids.1));
            write("id/product", format!("{:04x}\n", ids.2));
            write("name", format!("{name}\n"));
            write("uniq", "a4:ae:12:00:00:01\n".into());
            write("capabilities/key", bits(keys));
            write("capabilities/abs", bits(abs));
            if let Some(events) = events {
                let bytes: Vec<u8> = events.iter().flat_map(|e| e.bytes()).collect();
                std::fs::write(self.root.join(format!("dev/event{n}")), bytes).unwrap();
            }
        }
    }

    impl Drop for Devices {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    /// A bit mask as sysfs writes it: 64-bit words of hex, the highest first.
    fn bits(set: &[u16]) -> String {
        let words = set
            .iter()
            .map(|b| *b as usize / 64)
            .max()
            .map_or(1, |w| w + 1);
        let mut out = vec![0u64; words];
        for b in set {
            out[*b as usize / 64] |= 1 << (b % 64);
        }
        let text: Vec<String> = out.iter().rev().map(|w| format!("{w:x}")).collect();
        text.join(" ") + "\n"
    }

    fn ev(kind: u16, code: u16, value: i32) -> Event {
        Event { kind, code, value }
    }

    const DS4_KEYS: &[u16] = &[
        BTN_SOUTH, BTN_EAST, BTN_NORTH, BTN_WEST, BTN_TL, BTN_TR, BTN_TL2, BTN_TR2, BTN_SELECT,
        BTN_START, BTN_MODE, BTN_THUMBL, BTN_THUMBR,
    ];
    const DS4_ABS: &[u16] = &[
        ABS_X, ABS_Y, ABS_Z, ABS_RX, ABS_RY, ABS_RZ, ABS_HAT0X, ABS_HAT0Y,
    ];

    /// Poll until the reader's thread has handed over what the node held (it reads at
    /// its own pace), or a second has gone by.
    fn settled(pad: &mut Evdev, until: impl Fn(&State) -> bool) -> State {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            let s = pad.poll();
            if until(&s) || std::time::Instant::now() > end {
                return s;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn sysfs_says_what_a_device_is() {
        let d = Devices::new("ids");
        d.add(
            3,
            (0x03, 0x054c, 0x09cc),
            "Sony Interactive Entertainment Wireless Controller",
            DS4_KEYS,
            DS4_ABS,
            None,
        );
        d.add(
            4,
            (0x03, 0x054c, 0x09cc),
            "Sony Interactive Entertainment Wireless Controller Touchpad",
            &[BTN_LEFT, 0x14a],
            &[0x2f, 0x35, 0x36],
            None,
        );
        d.add(
            1,
            (0x11, 0x0001, 0x0001),
            "AT Translated Set 2 keyboard",
            &[1, 2, 30, 116, 143],
            &[],
            None,
        );
        let id = |n| Identity::read(&d.root.join(format!("sys/event{n}/device"))).unwrap();
        let pad = id(3);
        assert!(pad.gamepad && !pad.touchpad);
        assert_eq!(
            pad.kind(),
            "DualShock 4, USB (054c:09cc Sony Interactive Entertainment Wireless Controller)"
        );
        let touch = id(4);
        assert!(touch.touchpad && !touch.gamepad);
        let keyboard = id(1);
        assert!(!keyboard.gamepad && !keyboard.touchpad);
        assert!(Identity::read(Path::new("/nonexistent")).is_none());
    }

    /// The backend finds the pad (and not the keyboard, whose node it never opens), reads
    /// its buttons, sticks, triggers and hat, sees it pulled out (its node gone), and finds
    /// it again when it is back, at another place.
    #[test]
    fn the_kernel_s_pad_is_found_read_lost_and_found_again() {
        let d = Devices::new("read");
        // A keyboard with no node: opened, it would fail; it is looked at once and left.
        d.add(
            0,
            (0x11, 1, 1),
            "AT Translated Set 2 keyboard",
            &[1, 30, 116],
            &[],
            None,
        );
        let events = [
            ev(EV_KEY, BTN_SOUTH, 1),
            ev(EV_ABS, ABS_X, 255),
            ev(EV_ABS, ABS_Y, 0),
            ev(EV_ABS, ABS_RZ, 255),
            ev(EV_ABS, ABS_HAT0Y, -1),
            ev(EV_KEY, BTN_TR, 1),
            ev(EV_SYN, 0, 0),
        ];
        d.add(
            7,
            (0x05, 0x054c, 0x05c4),
            "Wireless Controller",
            DS4_KEYS,
            DS4_ABS,
            Some(&events),
        );
        let mut pad = d.backend();
        let s = settled(&mut pad, |s| s.held(Control::R1));
        assert!(s.connected, "found");
        assert!(
            pad.name().starts_with("DualShock 4, Bluetooth"),
            "{}",
            pad.name()
        );
        assert!(s.held(Control::Cross) && s.held(Control::R1) && s.held(Control::Up));
        assert!(!s.held(Control::Down));
        assert!(near(s.left, (1.0, -1.0)), "{:?}", s.left);
        assert_eq!(s.r2, 1.0);
        // Pulled out: its node and its place in sysfs go; everything is at rest.
        std::fs::remove_file(d.root.join("dev/event7")).unwrap();
        std::fs::remove_dir_all(d.root.join("sys/event7")).unwrap();
        let s = settled(&mut pad, |s| !s.connected);
        assert!(!s.connected && s.buttons == 0 && s.left == (0.0, 0.0));
        // Plugged in again, at another place (a new node).
        d.add(
            9,
            (0x03, 0x054c, 0x09cc),
            "Sony Interactive Entertainment Wireless Controller",
            DS4_KEYS,
            DS4_ABS,
            Some(&[ev(EV_KEY, BTN_EAST, 1)]),
        );
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let s = settled(&mut pad, |s| s.held(Control::Circle));
        assert!(s.connected && s.held(Control::Circle));
        assert!(!s.held(Control::Cross), "nothing held over from the other");
    }

    /// A touch pad's click is the touch pad's button; and another maker's pad whose sticks
    /// are signed sixteen bits is read once its values say so.
    #[test]
    fn a_touch_pad_clicks_and_another_pad_s_range_is_learnt() {
        let d = Devices::new("touch");
        d.add(
            2,
            (0x03, 0x054c, 0x09cc),
            "Sony Interactive Entertainment Wireless Controller",
            DS4_KEYS,
            DS4_ABS,
            Some(&[ev(EV_KEY, BTN_WEST, 1)]),
        );
        d.add(
            3,
            (0x03, 0x054c, 0x09cc),
            "Sony Interactive Entertainment Wireless Controller Touchpad",
            &[BTN_LEFT],
            &[0x2f],
            Some(&[ev(EV_KEY, BTN_LEFT, 1)]),
        );
        let mut pad = d.backend();
        let s = settled(&mut pad, |s| {
            s.held(Control::Touchpad) && s.held(Control::Square)
        });
        assert!(s.held(Control::Touchpad) && s.held(Control::Square));

        let d = Devices::new("xbox");
        let events = [
            ev(EV_ABS, ABS_X, -32768),
            ev(EV_ABS, ABS_RY, 32767),
            ev(EV_ABS, ABS_RZ, 1023),
            ev(EV_KEY, BTN_NORTH, 1),
        ];
        d.add(
            5,
            (0x03, 0x045e, 0x0b12),
            "Microsoft X-Box pad",
            DS4_KEYS,
            &[ABS_X, ABS_Y, ABS_RX, ABS_RY, ABS_Z, ABS_RZ],
            Some(&events),
        );
        let mut pad = d.backend();
        let s = settled(&mut pad, |s| s.held(Control::Triangle));
        assert!(pad.name().starts_with("pad, USB"), "{}", pad.name());
        assert!(
            near(s.left, (-1.0, 0.0)) && near(s.right, (0.0, 1.0)),
            "{s:?}"
        );
        assert_eq!(s.r2, 1.0);
    }
}

/// The real kernel (MODES.md 18, the check): a virtual DualShock 4 made through
/// `/dev/uinput` by `examples/virtual_pad.rs` is found by the backend the client reads, its
/// stick and buttons come through, and its going is seen. It needs a writable `/dev/uinput`
/// and the example built (`cargo test` builds it):
/// `cargo test -p gm-client -- --ignored the_kernel_reads_a_virtual_dualshock`.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs a writable /dev/uinput and makes an input device"]
fn the_kernel_reads_a_virtual_dualshock() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let exe = std::env::current_exe().unwrap();
    let example = exe
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("examples/virtual_pad");
    assert!(
        example.exists(),
        "no {} (cargo test builds it)",
        example.display()
    );
    let mut child = Command::new(&example)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut pad = super::linux::Evdev::new();
    let wait = |pad: &mut super::linux::Evdev, what: &str, until: &dyn Fn(&State) -> bool| {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            let s = pad.poll();
            if until(&s) {
                return s;
            }
            assert!(std::time::Instant::now() < end, "{what}: {s:?}");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    };
    let s = wait(&mut pad, "found", &|s| s.connected);
    assert!(pad.name().contains("054c:09cc"), "{}", pad.name());
    assert_eq!(s.buttons, 0);
    writeln!(stdin, "stick left 0 -1\ndown cross\ndown up\ntrigger r2 1").unwrap();
    let s = wait(&mut pad, "pressed", &|s| {
        s.held(Control::Cross) && s.held(Control::Up) && s.r2 > 0.99
    });
    assert!(s.left.1 < -0.99 && s.left.0.abs() < 0.01, "{:?}", s.left);
    writeln!(stdin, "up cross\nup up\nstick left 0 0\nunplug").unwrap();
    wait(&mut pad, "pulled out", &|s| !s.connected);
    // Plugged in again: found (within the second's look), then read. (What is pressed
    // before its node is opened is not known: nothing asks the device, `pad/linux.rs`.)
    writeln!(stdin, "plug").unwrap();
    wait(&mut pad, "back", &|s| s.connected);
    writeln!(stdin, "down circle").unwrap();
    wait(&mut pad, "read again", &|s| s.held(Control::Circle));
    drop(stdin);
    child.wait().unwrap();
    wait(&mut pad, "gone at the end", &|s| !s.connected);
}
