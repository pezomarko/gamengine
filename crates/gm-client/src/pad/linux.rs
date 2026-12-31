//! The pad on Linux, read from the kernel's input devices with nothing between: no libudev
//! (whose headers a build machine may not have), no pad library, and no `unsafe` (the crate
//! forbids it): what a device is comes from sysfs (`/sys/class/input/eventN/device`: its
//! ids, its name, the codes it can report), and its events from its node
//! (`/dev/input/eventN`), read by a thread of its own that blocks in `read` and hands the
//! frame what came. A DualShock 4 on USB or Bluetooth (the kernel's `hid-playstation` or
//! `hid-sony`), a DualSense, and any pad the kernel reads by its gamepad codes (`BTN_SOUTH`
//! and a stick) are found. One pad at a time: the first found, Sony's before others.
//!
//! **Plugged in and pulled out at any time.** While no pad is there sysfs is looked through
//! once a second; a node is opened only when sysfs says it is a pad (a keyboard's is never
//! opened). A pad's node is the seat user's a few milliseconds after it appears (udev's
//! `uaccess`): one that cannot be opened yet is tried at the next look. A read that fails
//! (`ENODEV`: pulled out) ends the pad, every control comes up, and the looking begins
//! again. A DualShock's touch pad is a device of its own beside it, read for its click
//! alone; its motion sensors are not read. Nothing is written to a device and nothing is
//! grabbed: other programs read the pad as before.
//!
//! **What is not asked of the device** (it would take an `ioctl`): an axis's range, which
//! is a DualShock's and a DualSense's own (0 to 255, the hat −1 to 1) and is learnt from the
//! values of another pad (`Range::learn`); and where the controls stand when it is opened,
//! taken as at rest until each first moves.

use std::collections::HashSet;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use super::{Backend, Control, State};

/// Event types and codes of `linux/input-event-codes.h`.
pub(crate) mod code {
    pub const EV_SYN: u16 = 0x00;
    pub const EV_KEY: u16 = 0x01;
    pub const EV_ABS: u16 = 0x03;
    pub const SYN_DROPPED: u16 = 3;
    pub const BTN_LEFT: u16 = 0x110;
    pub const BTN_SOUTH: u16 = 0x130;
    pub const BTN_EAST: u16 = 0x131;
    pub const BTN_NORTH: u16 = 0x133;
    pub const BTN_WEST: u16 = 0x134;
    pub const BTN_TL: u16 = 0x136;
    pub const BTN_TR: u16 = 0x137;
    pub const BTN_TL2: u16 = 0x138;
    pub const BTN_TR2: u16 = 0x139;
    pub const BTN_SELECT: u16 = 0x13a;
    pub const BTN_START: u16 = 0x13b;
    pub const BTN_MODE: u16 = 0x13c;
    pub const BTN_THUMBL: u16 = 0x13d;
    pub const BTN_THUMBR: u16 = 0x13e;
    pub const BTN_DPAD_UP: u16 = 0x220;
    pub const BTN_DPAD_DOWN: u16 = 0x221;
    pub const BTN_DPAD_LEFT: u16 = 0x222;
    pub const BTN_DPAD_RIGHT: u16 = 0x223;
    pub const ABS_X: u16 = 0x00;
    pub const ABS_Y: u16 = 0x01;
    pub const ABS_Z: u16 = 0x02;
    pub const ABS_RX: u16 = 0x03;
    pub const ABS_RY: u16 = 0x04;
    pub const ABS_RZ: u16 = 0x05;
    pub const ABS_GAS: u16 = 0x09;
    pub const ABS_BRAKE: u16 = 0x0a;
    pub const ABS_HAT0X: u16 = 0x10;
    pub const ABS_HAT0Y: u16 = 0x11;
    pub const ABS_MT_SLOT: u16 = 0x2f;
    pub const BUS_USB: u16 = 0x03;
    pub const BUS_BLUETOOTH: u16 = 0x05;
    pub const SONY: u16 = 0x054c;
}
use code::*;

/// The size of one `struct input_event` on a 64-bit kernel: its time (two longs), its
/// type and code (two `u16`), its value (`i32`).
pub const EVENT_BYTES: usize = 24;

/// One event as the kernel wrote it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub kind: u16,
    pub code: u16,
    pub value: i32,
}

impl Event {
    /// An event out of its bytes (the time is not read).
    pub fn of(bytes: &[u8]) -> Event {
        let u16_at = |i: usize| u16::from_ne_bytes([bytes[i], bytes[i + 1]]);
        Event {
            kind: u16_at(16),
            code: u16_at(18),
            value: i32::from_ne_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]),
        }
    }

    /// Its bytes, as the kernel writes it (a test's device).
    #[cfg(test)]
    pub fn bytes(&self) -> [u8; EVENT_BYTES] {
        let mut out = [0u8; EVENT_BYTES];
        out[16..18].copy_from_slice(&self.kind.to_ne_bytes());
        out[18..20].copy_from_slice(&self.code.to_ne_bytes());
        out[20..24].copy_from_slice(&self.value.to_ne_bytes());
        out
    }
}

/// An axis's range: what a DualShock's is, or what the values seen of another pad's say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub min: i32,
    pub max: i32,
}

impl Range {
    /// The range an axis is taken to have before anything is seen of it: a DualShock's,
    /// and most HID pads', 0 to 255; the hat's −1 to 1.
    fn first(code: u16) -> Range {
        match code {
            ABS_HAT0X | ABS_HAT0Y => Range { min: -1, max: 1 },
            _ => Range { min: 0, max: 255 },
        }
    }

    /// A value outside the range widens it to the next of the ranges pads have: a stick
    /// that leaves 0 to 255 is a signed sixteen bits' (an Xbox pad's), a trigger past 255
    /// goes up to the next power of two (one of 0 to 1023).
    fn learn(&mut self, code: u16, v: i32) {
        if (self.min..=self.max).contains(&v) {
            return;
        }
        let stick = matches!(code, ABS_X | ABS_Y | ABS_RX | ABS_RY);
        if stick || v < 0 {
            *self = Range {
                min: -32768,
                max: 32767,
            };
        } else {
            self.max = (v as u32 + 1).next_power_of_two() as i32 - 1;
        }
    }

    /// −1 to 1 over the range, the middle 0.
    fn centred(self, v: i32) -> f32 {
        let span = (self.max - self.min).max(1) as f32;
        ((v - self.min) as f32 / span * 2.0 - 1.0).clamp(-1.0, 1.0)
    }

    /// 0 to 1 over the range.
    fn travel(self, v: i32) -> f32 {
        let span = (self.max - self.min).max(1) as f32;
        ((v - self.min) as f32 / span).clamp(0.0, 1.0)
    }
}

/// What a device is, by its identity and what it can report (sysfs).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Identity {
    pub bus: u16,
    pub vendor: u16,
    pub product: u16,
    pub name: String,
    pub uniq: String,
    /// It reports `BTN_SOUTH` and a left stick: a pad.
    pub gamepad: bool,
    /// It reports a click and a multi-touch surface: a touch pad.
    pub touchpad: bool,
}

impl Identity {
    /// A device's identity, read from its directory in sysfs (`.../eventN/device`).
    pub fn read(device: &Path) -> Option<Identity> {
        let text = |name: &str| std::fs::read_to_string(device.join(name)).ok();
        let hex = |name: &str| u16::from_str_radix(text(name)?.trim(), 16).ok();
        let keys = Bits::parse(&text("capabilities/key").unwrap_or_default());
        let abs = Bits::parse(&text("capabilities/abs").unwrap_or_default());
        let touchpad = keys.has(BTN_LEFT) && abs.has(ABS_MT_SLOT);
        let gamepad = keys.has(BTN_SOUTH) && abs.has(ABS_X) && abs.has(ABS_Y) && !touchpad;
        Some(Identity {
            bus: hex("id/bustype")?,
            vendor: hex("id/vendor")?,
            product: hex("id/product")?,
            name: text("name").unwrap_or_default().trim().to_string(),
            uniq: text("uniq").unwrap_or_default().trim().to_string(),
            gamepad,
            touchpad,
        })
    }

    /// What it is called in the log: "DualShock 4, USB (054c:09cc ...)".
    pub fn kind(&self) -> String {
        let what = match (self.vendor, self.product) {
            (SONY, 0x05c4 | 0x09cc | 0x0ba0) => "DualShock 4",
            (SONY, 0x0ce6) => "DualSense",
            (SONY, 0x0df2) => "DualSense Edge",
            (SONY, _) => "PlayStation pad",
            _ => "pad",
        };
        let bus = match self.bus {
            BUS_USB => "USB",
            BUS_BLUETOOTH => "Bluetooth",
            _ => "another bus",
        };
        format!(
            "{what}, {bus} ({:04x}:{:04x} {})",
            self.vendor, self.product, self.name
        )
    }

    fn sony(&self) -> bool {
        self.vendor == SONY
    }

    /// Whether `t` is this pad's touch pad: of the same maker and model, on the same
    /// connection where both say theirs.
    fn owns(&self, t: &Identity) -> bool {
        let same = self.uniq.is_empty() || t.uniq.is_empty() || self.uniq == t.uniq;
        t.touchpad && t.vendor == self.vendor && t.product == self.product && same
    }
}

/// A bit mask as sysfs writes it: words of hex, the most significant first, each as wide as
/// the kernel's `long` (64 bits on the kernels this reads).
#[derive(Default)]
struct Bits(Vec<u64>);

impl Bits {
    fn parse(text: &str) -> Bits {
        let words = text.split_whitespace().rev();
        Bits(
            words
                .map(|w| u64::from_str_radix(w, 16).unwrap_or(0))
                .collect(),
        )
    }

    fn has(&self, bit: u16) -> bool {
        let (word, at) = (bit as usize / 64, bit % 64);
        self.0.get(word).is_some_and(|w| w >> at & 1 == 1)
    }
}

/// The control a key code of a pad is, by the kernel's gamepad codes (Documentation/input/
/// gamepad.rst): the face buttons by where they sit.
pub fn control_of(code: u16) -> Option<Control> {
    Some(match code {
        BTN_SOUTH => Control::Cross,
        BTN_EAST => Control::Circle,
        BTN_NORTH => Control::Triangle,
        BTN_WEST => Control::Square,
        BTN_TL => Control::L1,
        BTN_TR => Control::R1,
        BTN_TL2 => Control::L2,
        BTN_TR2 => Control::R2,
        BTN_SELECT => Control::Share,
        BTN_START => Control::Options,
        BTN_MODE => Control::Ps,
        BTN_THUMBL => Control::L3,
        BTN_THUMBR => Control::R3,
        BTN_DPAD_UP => Control::Up,
        BTN_DPAD_DOWN => Control::Down,
        BTN_DPAD_LEFT => Control::Left,
        BTN_DPAD_RIGHT => Control::Right,
        _ => return None,
    })
}

/// The ranges of a pad's axes as far as they are known (`Range`), by code.
#[derive(Clone, Debug, Default)]
pub struct Axes(Vec<(u16, Range)>);

impl Axes {
    fn range(&mut self, code: u16, v: i32) -> Range {
        let at = match self.0.iter().position(|(c, _)| *c == code) {
            Some(i) => i,
            None => {
                self.0.push((code, Range::first(code)));
                self.0.len() - 1
            }
        };
        self.0[at].1.learn(code, v);
        self.0[at].1
    }
}

/// One event of a pad applied to its state: a key a button; a stick's axis centred over
/// its range, a trigger's travel from rest; the hat's two axes the d-pad. The report's end
/// and anything else changes nothing; a report the kernel dropped lets every button go
/// (what was held is not known until it moves again).
pub fn apply(state: &mut State, axes: &mut Axes, ev: Event) {
    match ev.kind {
        EV_KEY => {
            if let Some(c) = control_of(ev.code) {
                state.set(c, ev.value != 0);
            }
        }
        EV_ABS => {
            let range = axes.range(ev.code, ev.value);
            let v = ev.value;
            match ev.code {
                ABS_X => state.left.0 = range.centred(v),
                ABS_Y => state.left.1 = range.centred(v),
                ABS_RX => state.right.0 = range.centred(v),
                ABS_RY => state.right.1 = range.centred(v),
                ABS_Z | ABS_BRAKE => state.l2 = range.travel(v),
                ABS_RZ | ABS_GAS => state.r2 = range.travel(v),
                ABS_HAT0X => {
                    state.set(Control::Left, v < 0);
                    state.set(Control::Right, v > 0);
                }
                ABS_HAT0Y => {
                    state.set(Control::Up, v < 0);
                    state.set(Control::Down, v > 0);
                }
                _ => {}
            }
        }
        EV_SYN if ev.code == SYN_DROPPED => {
            state.buttons &= Control::Touchpad.bit();
        }
        _ => {}
    }
}

/// What a device's reader hands the frame.
enum Got {
    Events(Vec<Event>),
    /// The device is gone (pulled out), or its node could not be read any more.
    Gone,
}

/// An open device being read: its identity, where it is in sysfs, and what its reader sends.
struct Device {
    id: Identity,
    sys: PathBuf,
    got: Receiver<Got>,
    axes: Axes,
    /// Its reader said it is gone: what came before that is the frame's, and the device is
    /// let go at the next.
    gone: bool,
}

impl Device {
    /// Its node opened and a reader started on it; `None` while it cannot be opened.
    fn open(node: &Path, sys: PathBuf, id: Identity) -> Option<Device> {
        let mut file = std::fs::File::open(node).ok()?;
        let (tx, got) = channel();
        let name = node.display().to_string();
        let path = node.to_path_buf();
        let spawned = std::thread::Builder::new()
            .name("gm-pad".into())
            .spawn(move || {
                let mut buf = [0u8; EVENT_BYTES * 64];
                loop {
                    match file.read(&mut buf) {
                        Ok(n) if n >= EVENT_BYTES => {
                            let events = buf[..n - n % EVENT_BYTES]
                                .chunks_exact(EVENT_BYTES)
                                .map(Event::of)
                                .collect();
                            if tx.send(Got::Events(events)).is_err() {
                                return;
                            }
                        }
                        // The end of a file standing in for a device (a test's): more may
                        // be written to it, and it is gone when its node is. (A device's
                        // read never ends so: it waits, or fails once pulled out.)
                        Ok(_) if path.exists() => {
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                        // Pulled out (`ENODEV`).
                        _ => {
                            let _ = tx.send(Got::Gone);
                            return;
                        }
                    }
                }
            });
        if let Err(e) = spawned {
            log::warn!("pad: no reader for {name}: {e}");
            return None;
        }
        Some(Device {
            id,
            sys,
            got,
            axes: Axes::default(),
            gone: false,
        })
    }

    /// What came since the last frame, applied (a touch pad's click as its button alone);
    /// whether the reader said it is gone is kept (`gone`).
    fn read(&mut self, state: &mut State, touch: bool) {
        while !self.gone {
            match self.got.try_recv() {
                Ok(Got::Events(events)) => {
                    for ev in events {
                        match touch {
                            true if ev.kind == EV_KEY && ev.code == BTN_LEFT => {
                                state.set(Control::Touchpad, ev.value != 0);
                            }
                            true => {}
                            false => apply(state, &mut self.axes, ev),
                        }
                    }
                }
                Ok(Got::Gone) | Err(TryRecvError::Disconnected) => self.gone = true,
                Err(TryRecvError::Empty) => return,
            }
        }
    }
}

/// How often sysfs is looked through while no pad is there (and, with a pad, for its touch
/// pad while it has none).
const SCAN: Duration = Duration::from_secs(1);

/// The kernel's pads, as a `Backend`.
pub struct Evdev {
    /// Where the devices are told of (`/sys/class/input`) and where their nodes are
    /// (`/dev/input`): a test's directories in its place.
    sys: PathBuf,
    dev: PathBuf,
    pad: Option<Device>,
    touch: Option<Device>,
    state: State,
    next_scan: Instant,
    /// Devices that are no pad, by their place in sysfs: not looked at again while they
    /// stand (a device plugged in again has another place).
    not_pads: HashSet<PathBuf>,
}

impl Default for Evdev {
    fn default() -> Self {
        Evdev::new()
    }
}

impl Evdev {
    pub fn new() -> Evdev {
        Evdev::in_dirs("/sys/class/input", "/dev/input")
    }

    /// The pads of other directories (a test's).
    pub fn in_dirs(sys: impl Into<PathBuf>, dev: impl Into<PathBuf>) -> Evdev {
        Evdev {
            sys: sys.into(),
            dev: dev.into(),
            pad: None,
            touch: None,
            state: State::default(),
            next_scan: Instant::now(),
            not_pads: HashSet::new(),
        }
    }

    /// Look through the devices for a pad (or, with one, for its touch pad).
    fn scan(&mut self) {
        let Ok(entries) = std::fs::read_dir(&self.sys) else {
            return;
        };
        let mut names: Vec<String> = entries
            .flatten()
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .filter(|n| n.starts_with("event"))
            .collect();
        names.sort_by_key(|n| n[5..].parse::<u32>().unwrap_or(u32::MAX));
        let open: Vec<PathBuf> = self
            .pad
            .iter()
            .chain(&self.touch)
            .map(|d| d.sys.clone())
            .collect();
        let mut pads: Vec<(String, PathBuf, Identity)> = Vec::new();
        for name in names {
            // The device's own place: another each time one is plugged in.
            let link = self.sys.join(&name);
            let sys = std::fs::canonicalize(&link).unwrap_or(link);
            if self.not_pads.contains(&sys) || open.contains(&sys) {
                continue;
            }
            let Some(id) = Identity::read(&sys.join("device")) else {
                continue;
            };
            match &self.pad {
                None if id.gamepad => pads.push((name, sys, id)),
                Some(pad) if pad.id.owns(&id) => {
                    if let Some(device) = Device::open(&self.dev.join(&name), sys, id) {
                        log::info!("pad: its touch pad at {}", self.dev.join(&name).display());
                        self.touch = Some(device);
                    }
                    return;
                }
                // A touch pad may come before its pad, and a second pad waits while the first
                // is played: neither is put aside for good.
                _ if id.touchpad || id.gamepad => {}
                _ => {
                    self.not_pads.insert(sys);
                }
            }
        }
        // Sony's first, then by the node's number; one that cannot be opened yet waits for
        // the next look.
        pads.sort_by_key(|(_, _, id)| !id.sony());
        for (name, sys, id) in pads {
            let node = self.dev.join(&name);
            let kind = id.kind();
            if let Some(device) = Device::open(&node, sys, id) {
                log::info!("pad: {kind} at {}", node.display());
                self.state = State {
                    connected: true,
                    ..State::default()
                };
                self.pad = Some(device);
                // Its touch pad, now that it is known whose it is.
                self.scan();
                return;
            }
        }
    }

    fn lost(&mut self) {
        if let Some(pad) = self.pad.take() {
            log::info!("pad: {} is gone", pad.id.kind());
        }
        self.touch = None;
        self.state = State::default();
        // Looked for again in a second: a node that is still there and failed (not pulled
        // out) is not opened again every frame.
        self.next_scan = Instant::now() + SCAN;
    }
}

impl Backend for Evdev {
    fn poll(&mut self) -> State {
        if self.pad.as_ref().is_some_and(|p| p.gone) {
            self.lost();
        }
        if self.touch.as_ref().is_some_and(|t| t.gone) {
            self.touch = None;
            self.state.set(Control::Touchpad, false);
        }
        let now = Instant::now();
        if (self.pad.is_none() || self.touch.is_none()) && now >= self.next_scan {
            self.next_scan = now + SCAN;
            self.scan();
        }
        let mut state = self.state;
        if let Some(pad) = &mut self.pad {
            pad.read(&mut state, false);
        }
        if let Some(touch) = &mut self.touch {
            touch.read(&mut state, true);
        }
        state.connected = self.pad.is_some();
        self.state = state;
        state
    }

    fn name(&self) -> String {
        self.pad.as_ref().map(|p| p.id.kind()).unwrap_or_default()
    }
}
