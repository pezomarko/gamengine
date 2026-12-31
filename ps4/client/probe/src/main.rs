//! The console probe (docs/PS4.md 9): every call of `gm-ps4` once, on the console, without the
//! game in the way, each step said before it begins and every wait bounded. Started as a line of
//! the client's runs.txt (`ps4/client/client_main.c`), its output in runs/NAME.txt.
//!
//!   gm-console-probe [--pad-secs N] [--ime-secs N] [--tone-secs N] [--usb-secs N] [--no-rumble]
//!
//! - the system: the CPU's clock, the confirm button, the system's state;
//! - the pad: the first user's, read every 50 ms for `--pad-secs` (5), each change said; the light
//!   bar blue for a second, the small motor for a fifth of one (not with `--no-rumble`);
//! - the sound: the main port, a 440 Hz tone a tenth of full scale for `--tone-secs` (1), how
//!   long each grain waited;
//! - the keyboard on the screen: the system's dialog up for `--ime-secs` (6) at most, closed by
//!   the program if the player has not finished it; what was typed is said;
//! - a USB keyboard and mouse (`--usb-secs`, 0: not asked): opened and read every 50 ms, each
//!   change said (the keys held as USB usages, the modifiers; the mouse's moves, buttons, wheel).
//!
//! Off the console it says so and does nothing.

#[cfg(target_vendor = "sony")]
fn main() {
    console::run(std::env::args().skip(1).collect());
}

#[cfg(not(target_vendor = "sony"))]
fn main() {
    eprintln!("gm-console-probe: the PS4's alone (gm-ps4 is empty elsewhere)");
    std::process::exit(2);
}

#[cfg(target_vendor = "sony")]
mod console {
    use std::time::{Duration, Instant};

    use gm_ps4::{audio, ime, pad, system};

    struct Opts {
        pad_secs: f32,
        ime_secs: f32,
        tone_secs: f32,
        usb_secs: f32,
        rumble: bool,
    }

    fn opts(args: Vec<String>) -> Opts {
        let mut o = Opts {
            pad_secs: 5.0,
            ime_secs: 6.0,
            tone_secs: 1.0,
            usb_secs: 0.0,
            rumble: true,
        };
        let mut it = args.into_iter();
        while let Some(a) = it.next() {
            let mut num = || it.next().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
            match a.as_str() {
                "--pad-secs" => o.pad_secs = num(),
                "--ime-secs" => o.ime_secs = num(),
                "--tone-secs" => o.tone_secs = num(),
                "--usb-secs" => o.usb_secs = num(),
                "--no-rumble" => o.rumble = false,
                other => say(&format!("unknown argument {other}: left alone")),
            }
        }
        o
    }

    fn say(line: &str) {
        println!("probe {line}");
    }

    pub fn run(args: Vec<String>) {
        let o = opts(args);
        let t0 = Instant::now();
        say(&format!(
            "start: CPU {} MHz, Cross confirms {:?}, the system's state {:?}",
            system::cpu_mhz(),
            system::cross_confirms(),
            system::status()
        ));
        let user = match system::initial_user() {
            Ok(u) => {
                say(&format!("user: {u} (0x{u:08x})"));
                Some(u)
            }
            Err(e) => {
                say(&format!("FAIL user: {e}"));
                None
            }
        };
        if let Some(u) = user {
            pad_part(u, &o);
        }
        tone_part(&o);
        if let Some(u) = user {
            ime_part(u, &o);
            if o.usb_secs > 0.0 {
                usb_part(u, &o);
            }
        }
        say(&format!(
            "end: {:.1} s; the system's state {:?}",
            t0.elapsed().as_secs_f32(),
            system::status()
        ));
    }

    fn pad_part(user: i32, o: &Opts) {
        say("pad: opening");
        let p = match pad::Pad::open(user) {
            Ok(p) => p,
            Err(e) => return say(&format!("FAIL pad: {e}")),
        };
        say(&format!(
            "pad: opened; reading every 50 ms for {} s (each change said)",
            o.pad_secs
        ));
        match p.set_light([40, 80, 255]) {
            Ok(()) => say("pad: light bar blue for a second"),
            Err(e) => say(&format!("pad: light bar {e}")),
        }
        if o.rumble {
            match p.rumble(0, 120) {
                Ok(()) => say("pad: the small motor for 0.2 s"),
                Err(e) => say(&format!("pad: rumble {e}")),
            }
        }
        let start = Instant::now();
        let mut last: Option<pad::Reading> = None;
        let mut reads = 0;
        let mut failed = 0;
        let mut stopped = false;
        let mut lit = true;
        while start.elapsed().as_secs_f32() < o.pad_secs {
            if !stopped && start.elapsed() > Duration::from_millis(200) {
                let _ = p.rumble(0, 0);
                stopped = true;
            }
            if lit && start.elapsed() > Duration::from_secs(1) {
                p.reset_light();
                lit = false;
            }
            match p.read() {
                Ok(r) => {
                    reads += 1;
                    // Sticks within a few steps of where they were are the same reading.
                    let moved =
                        |a: (u8, u8), b: (u8, u8)| a.0.abs_diff(b.0) > 8 || a.1.abs_diff(b.1) > 8;
                    let changed = last.is_none_or(|l| {
                        l.buttons != r.buttons
                            || l.connected != r.connected
                            || moved(l.left, r.left)
                            || moved(l.right, r.right)
                            || l.l2.abs_diff(r.l2) > 16
                            || l.r2.abs_diff(r.r2) > 16
                    });
                    if changed {
                        say(&format!(
                            "pad: {:.2} s connected {} buttons 0x{:06x} left {:?} right {:?} l2 {} r2 {} connections {}",
                            start.elapsed().as_secs_f32(),
                            r.connected,
                            r.buttons,
                            r.left,
                            r.right,
                            r.l2,
                            r.r2,
                            r.connections
                        ));
                        last = Some(r);
                    }
                }
                Err(e) => {
                    if failed == 0 {
                        say(&format!("FAIL pad read: {e}"));
                    }
                    failed += 1;
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        if !stopped {
            let _ = p.rumble(0, 0);
        }
        say(&format!("pad: {reads} reads, {failed} failed; closing"));
    }

    fn tone_part(o: &Opts) {
        say("sound: opening the main port (512 frames a grain, 48 kHz, 16-bit stereo)");
        let port = match audio::Port::open(512) {
            Ok(p) => p,
            Err(e) => return say(&format!("FAIL sound: {e}")),
        };
        let frames = port.frames();
        let grains = (o.tone_secs * audio::Port::RATE as f32 / frames as f32).ceil() as usize;
        say(&format!(
            "sound: a 440 Hz tone at a tenth of full scale, {grains} grains (each waits for the port: about 10.7 ms)"
        ));
        let mut buf = vec![0i16; 2 * frames];
        let mut phase = 0.0f32;
        let step = 440.0 * std::f32::consts::TAU / audio::Port::RATE as f32;
        let mut waits = Vec::with_capacity(grains);
        let began = Instant::now();
        for g in 0..grains {
            for f in 0..frames {
                // A soft start and end, so the speakers do not click.
                let at = (g * frames + f) as f32 / (grains * frames) as f32;
                let env = (at * 20.0).min(1.0).min((1.0 - at) * 20.0);
                let v = (phase.sin() * 3276.0 * env) as i16;
                buf[2 * f] = v;
                buf[2 * f + 1] = v;
                phase = (phase + step) % std::f32::consts::TAU;
            }
            let t = Instant::now();
            if let Err(e) = port.output(&buf) {
                return say(&format!("FAIL sound output at grain {g}: {e}"));
            }
            waits.push(t.elapsed().as_secs_f32() * 1000.0);
        }
        let total = began.elapsed().as_secs_f32();
        waits.sort_by(|a, b| a.total_cmp(b));
        let n = waits.len().max(1);
        say(&format!(
            "sound: {grains} grains in {total:.3} s ({:.1} ms a grain); a grain waited {:.2} ms at the median, {:.2} at most",
            total * 1000.0 / n as f32,
            waits.get(n / 2).copied().unwrap_or(0.0),
            waits.last().copied().unwrap_or(0.0)
        ));
        say("sound: closing the port");
    }

    fn usb_part(user: i32, o: &Opts) {
        say("usb: opening the keyboard and the mouse");
        let keyboard = gm_ps4::usb::Keyboard::open(user)
            .map_err(|e| say(&format!("usb: no keyboard: {e}")))
            .ok();
        let mut mouse = gm_ps4::usb::Mouse::open(user)
            .map_err(|e| say(&format!("usb: no mouse: {e}")))
            .ok();
        say(&format!(
            "usb: keyboard {}, mouse {}; reading every 50 ms for {} s (each change said)",
            if keyboard.is_some() {
                "open"
            } else {
                "not open"
            },
            if mouse.is_some() { "open" } else { "not open" },
            o.usb_secs
        ));
        let start = Instant::now();
        let mut last_keys = None;
        let mut moved = (0i64, 0i64, 0i64);
        let mut last_buttons = None;
        while start.elapsed().as_secs_f32() < o.usb_secs {
            if let Some(k) = &keyboard {
                match k.read() {
                    Ok(keys) if last_keys.as_ref() != Some(&keys) => {
                        say(&format!(
                            "usb: {:.2} s keyboard connected {} held {:x?} mods 0x{:02x} locks 0x{:x}",
                            start.elapsed().as_secs_f32(),
                            keys.connected,
                            keys.held,
                            keys.mods,
                            keys.locks
                        ));
                        last_keys = Some(keys);
                    }
                    Ok(_) => {}
                    Err(e) => {
                        say(&format!("FAIL usb keyboard read: {e}"));
                        break;
                    }
                }
            }
            if let Some(m) = &mut mouse {
                match m.read() {
                    Ok(mv) => {
                        moved = (
                            moved.0 + i64::from(mv.dx),
                            moved.1 + i64::from(mv.dy),
                            moved.2 + i64::from(mv.wheel),
                        );
                        if last_buttons != Some((mv.connected, mv.buttons)) {
                            say(&format!(
                                "usb: {:.2} s mouse connected {} buttons 0x{:x}; moved so far {:?}",
                                start.elapsed().as_secs_f32(),
                                mv.connected,
                                mv.buttons,
                                moved
                            ));
                            last_buttons = Some((mv.connected, mv.buttons));
                        }
                    }
                    Err(e) => {
                        say(&format!("FAIL usb mouse read: {e}"));
                        break;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        say(&format!(
            "usb: the mouse moved (x, y, wheel) {moved:?} in all; closing"
        ));
    }

    fn ime_part(user: i32, o: &Opts) {
        say(&format!(
            "keyboard: opening the dialog (up {} s at most; the player may type and confirm)",
            o.ime_secs
        ));
        let mut d = match ime::Dialog::open(
            user,
            "gamengine probe: the keyboard on the screen",
            "hello",
            24,
            false,
            ime::Kind::Text,
        ) {
            Ok(d) => d,
            Err(e) => return say(&format!("FAIL keyboard: {e}")),
        };
        let start = Instant::now();
        let mut polls = 0;
        loop {
            polls += 1;
            match d.poll() {
                Ok(ime::Polled::Running) => {}
                Ok(ime::Polled::Typed(text)) => {
                    return say(&format!(
                        "keyboard: typed {text:?} after {:.1} s ({polls} polls)",
                        start.elapsed().as_secs_f32()
                    ));
                }
                Ok(ime::Polled::Cancelled) => {
                    return say(&format!(
                        "keyboard: cancelled by the player after {:.1} s",
                        start.elapsed().as_secs_f32()
                    ));
                }
                Err(e) => return say(&format!("FAIL keyboard poll: {e}")),
            }
            if start.elapsed().as_secs_f32() >= o.ime_secs {
                say(&format!(
                    "keyboard: still up after {} s ({polls} polls): closing it (waits {} ms at most)",
                    o.ime_secs,
                    ime::CLOSE_WAIT.as_millis()
                ));
                match d.close() {
                    Ok(()) => say("keyboard: closed"),
                    Err(e) => say(&format!("FAIL keyboard close: {e}")),
                }
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
