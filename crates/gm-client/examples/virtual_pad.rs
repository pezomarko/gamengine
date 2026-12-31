//! A virtual DualShock 4 for the pad's check (docs/MODES.md 18): made through
//! `/dev/uinput` as `hid-playstation` makes one of a pad on USB (Sony's ids, its name, its
//! keys and axes and their ranges), it plays what its standard input says, line by line,
//! and is gone when the input ends. The client finds it as it finds a real one.
//!
//!   cargo run -p gm-client --example virtual_pad < TIMELINE
//!
//! ```text
//! wait FILE TEXT        until a line of FILE holds TEXT (a client's log: `ui-script: ready`)
//! sleep 0.5             so many seconds
//! down cross            a button down: cross circle square triangle l1 r1 l2 r2 l3 r3
//! up cross              options share touchpad (no device here: ignored) up down left right
//! stick left 0 -1       a stick, -1 to 1 each way, y down: all the way up
//! trigger r2 1          a trigger's travel, 0 to 1
//! unplug                the pad pulled out
//! plug                  a pad plugged in again
//! ```
//!
//! The pad device alone is made: no touch pad, since a desktop's pointer driver takes a
//! touch pad for its own and would click on the desktop with it. The PS button is made and
//! never pressed (a desktop may open something for it). Linux only.

#[cfg(target_os = "linux")]
mod uinput {
    use std::fs::File;
    use std::io::{self, Write};
    use std::os::fd::AsRawFd;

    pub const EV_SYN: u16 = 0x00;
    pub const EV_KEY: u16 = 0x01;
    pub const EV_ABS: u16 = 0x03;
    pub const ABS_X: u16 = 0x00;
    pub const ABS_Y: u16 = 0x01;
    pub const ABS_Z: u16 = 0x02;
    pub const ABS_RX: u16 = 0x03;
    pub const ABS_RY: u16 = 0x04;
    pub const ABS_RZ: u16 = 0x05;
    pub const ABS_HAT0X: u16 = 0x10;
    pub const ABS_HAT0Y: u16 = 0x11;

    /// A DualShock 4's keys on `hid-playstation`, by the names of the client's UI scripts.
    pub const KEYS: [(&str, u16); 13] = [
        ("cross", 0x130),
        ("circle", 0x131),
        ("triangle", 0x133),
        ("square", 0x134),
        ("l1", 0x136),
        ("r1", 0x137),
        ("l2", 0x138),
        ("r2", 0x139),
        ("share", 0x13a),
        ("options", 0x13b),
        ("ps", 0x13c),
        ("l3", 0x13d),
        ("r3", 0x13e),
    ];
    /// Its axes and their ranges: the sticks and the triggers 0 to 255, the hat -1 to 1.
    const AXES: [(u16, i32, i32); 8] = [
        (ABS_X, 0, 255),
        (ABS_Y, 0, 255),
        (ABS_Z, 0, 255),
        (ABS_RX, 0, 255),
        (ABS_RY, 0, 255),
        (ABS_RZ, 0, 255),
        (ABS_HAT0X, -1, 1),
        (ABS_HAT0Y, -1, 1),
    ];

    const fn iow(nr: u64, size: u64) -> u64 {
        (1 << 30) | (size << 16) | ((b'U' as u64) << 8) | nr
    }
    const UI_SET_EVBIT: u64 = iow(100, 4);
    const UI_SET_KEYBIT: u64 = iow(101, 4);
    const UI_SET_ABSBIT: u64 = iow(103, 4);
    const UI_DEV_SETUP: u64 = iow(3, 92);
    const UI_ABS_SETUP: u64 = iow(4, 28);
    const UI_DEV_CREATE: u64 = ((b'U' as u64) << 8) | 1;
    const UI_DEV_DESTROY: u64 = ((b'U' as u64) << 8) | 2;

    /// The name `hid-playstation` gives a DualShock 4 on USB.
    pub const NAME: &str = "Sony Interactive Entertainment Wireless Controller";

    fn ioctl(file: &File, request: u64, arg: libc::c_ulong) -> io::Result<()> {
        // SAFETY: each request here takes an integer, or a pointer to a buffer as long as
        // its number says, which the caller passes and keeps alive across the call.
        let ok = unsafe { libc::ioctl(file.as_raw_fd(), request as _, arg) };
        if ok < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// A virtual pad: made when this is made, gone when it is dropped.
    pub struct VirtualPad {
        file: File,
    }

    impl VirtualPad {
        /// A DualShock 4 (v2, 054c:09cc) on USB, every control at rest.
        pub fn ds4() -> io::Result<VirtualPad> {
            let file = std::fs::OpenOptions::new()
                .write(true)
                .open("/dev/uinput")?;
            ioctl(&file, UI_SET_EVBIT, EV_KEY as _)?;
            ioctl(&file, UI_SET_EVBIT, EV_ABS as _)?;
            for (_, key) in KEYS {
                ioctl(&file, UI_SET_KEYBIT, key as _)?;
            }
            for (code, min, max) in AXES {
                ioctl(&file, UI_SET_ABSBIT, code as _)?;
                // struct uinput_abs_setup { u16 code; (2 bytes); struct input_absinfo {
                // value, minimum, maximum, fuzz, flat, resolution } }
                let mut setup = [0u8; 28];
                setup[..2].copy_from_slice(&code.to_ne_bytes());
                for (i, v) in [(min + max) / 2, min, max, 0, 0, 0].iter().enumerate() {
                    setup[4 + 4 * i..8 + 4 * i].copy_from_slice(&v.to_ne_bytes());
                }
                ioctl(&file, UI_ABS_SETUP, setup.as_ptr() as _)?;
            }
            // struct uinput_setup { struct input_id { bustype, vendor, product, version };
            // char name[80]; u32 ff_effects_max; }
            let mut setup = [0u8; 92];
            for (i, v) in [0x03u16, 0x054c, 0x09cc, 0x8111].iter().enumerate() {
                setup[2 * i..2 * i + 2].copy_from_slice(&v.to_ne_bytes());
            }
            setup[8..8 + NAME.len()].copy_from_slice(NAME.as_bytes());
            ioctl(&file, UI_DEV_SETUP, setup.as_ptr() as _)?;
            ioctl(&file, UI_DEV_CREATE, 0)?;
            Ok(VirtualPad { file })
        }

        fn event(&mut self, kind: u16, code: u16, value: i32) -> io::Result<()> {
            // struct input_event { struct timeval time; u16 type; u16 code; i32 value; }
            let mut ev = [0u8; 24];
            ev[16..18].copy_from_slice(&kind.to_ne_bytes());
            ev[18..20].copy_from_slice(&code.to_ne_bytes());
            ev[20..24].copy_from_slice(&value.to_ne_bytes());
            self.file.write_all(&ev)
        }

        /// Events, and the report ended.
        pub fn report(&mut self, events: &[(u16, u16, i32)]) -> io::Result<()> {
            for (kind, code, value) in events {
                self.event(*kind, *code, *value)?;
            }
            self.event(EV_SYN, 0, 0)
        }
    }

    impl Drop for VirtualPad {
        fn drop(&mut self) {
            let _ = ioctl(&self.file, UI_DEV_DESTROY, 0);
        }
    }
}

#[cfg(target_os = "linux")]
fn made() -> uinput::VirtualPad {
    match uinput::VirtualPad::ds4() {
        Ok(pad) => {
            println!("virtual-pad: made {} (054c:09cc, USB)", uinput::NAME);
            pad
        }
        Err(e) => {
            eprintln!("virtual-pad: /dev/uinput: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(target_os = "linux")]
fn send(pad: &mut Option<uinput::VirtualPad>, events: &[(u16, u16, i32)]) {
    if let Some(p) = pad
        && let Err(e) = p.report(events)
    {
        eprintln!("virtual-pad: {e}");
        std::process::exit(1);
    }
}

fn bad(n: usize, line: &str) -> ! {
    eprintln!("virtual-pad: line {}: {line:?}", n + 1);
    std::process::exit(2);
}

/// A number of a line, from `low` to 1.
fn number(v: &str, low: f32) -> Option<f32> {
    v.parse::<f32>().ok().filter(|v| (low..=1.0).contains(v))
}

#[cfg(target_os = "linux")]
fn main() {
    use std::io::BufRead;
    use std::time::{Duration, Instant};
    use uinput::*;
    let mut pad = Some(made());
    // The hat's two axes, as the d-pad's buttons hold them.
    let mut hat = (0, 0);
    for (n, line) in std::io::stdin().lock().lines().enumerate() {
        let Ok(line) = line else { break };
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [] => continue,
            [w, ..] if w.starts_with('#') => continue,
            ["sleep", secs] => match secs.parse::<f32>() {
                Ok(s) if s >= 0.0 => std::thread::sleep(Duration::from_secs_f32(s)),
                _ => bad(n, &line),
            },
            ["wait", file, text @ ..] => {
                let text = text.join(" ");
                let until = Instant::now() + Duration::from_secs(90);
                while !std::fs::read_to_string(file).is_ok_and(|t| t.contains(&text)) {
                    if Instant::now() > until {
                        eprintln!("virtual-pad: {file} never said {text:?}");
                        std::process::exit(1);
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
            [way @ ("down" | "up"), name] => {
                let v = i32::from(*way == "down");
                let hat_moved = matches!(*name, "up" | "down" | "left" | "right");
                match *name {
                    "up" => hat.1 = -v,
                    "down" => hat.1 = v,
                    "left" => hat.0 = -v,
                    "right" => hat.0 = v,
                    _ => {}
                }
                match KEYS.iter().find(|(k, _)| k == name) {
                    Some((_, code)) => send(&mut pad, &[(EV_KEY, *code, v)]),
                    None if hat_moved => send(
                        &mut pad,
                        &[(EV_ABS, ABS_HAT0X, hat.0), (EV_ABS, ABS_HAT0Y, hat.1)],
                    ),
                    // (The touch pad is a device of its own, not made here.)
                    None if *name == "touchpad" => {}
                    None => bad(n, &line),
                }
            }
            ["stick", side, x, y] => {
                let (Some(x), Some(y)) = (number(x, -1.0), number(y, -1.0)) else {
                    bad(n, &line)
                };
                let (cx, cy) = match *side {
                    "left" => (ABS_X, ABS_Y),
                    "right" => (ABS_RX, ABS_RY),
                    _ => bad(n, &line),
                };
                let value = |v: f32| ((v + 1.0) * 127.5).round() as i32;
                send(&mut pad, &[(EV_ABS, cx, value(x)), (EV_ABS, cy, value(y))]);
            }
            ["trigger", side, v] => {
                let Some(v) = number(v, 0.0) else {
                    bad(n, &line)
                };
                let (axis, key) = match *side {
                    "l2" => (ABS_Z, 0x138),
                    "r2" => (ABS_RZ, 0x139),
                    _ => bad(n, &line),
                };
                let travel = (v * 255.0).round() as i32;
                send(
                    &mut pad,
                    &[(EV_ABS, axis, travel), (EV_KEY, key, i32::from(v > 0.0))],
                );
            }
            ["unplug"] => {
                pad = None;
                println!("virtual-pad: pulled out");
            }
            ["plug"] => pad = Some(made()),
            _ => bad(n, &line),
        }
        println!("virtual-pad: {line}");
    }
    println!("virtual-pad: done");
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("virtual-pad: Linux only");
    std::process::exit(2);
}
