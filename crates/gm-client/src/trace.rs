//! What was drawn of every body, frame by frame, for whoever measures how a walk looks
//! (CLIENT.md 9.2): a build with the `trace` feature writes it to the file `GM_TRACE_BODIES`
//! names, and `scripts/dev/walks.py` reads it. A client that is shipped has none of it: the
//! functions are empty there, and are compiled all the same, so they cannot fall behind.
//!
//! A line begins with what it is of:
//! - `N id name`: a body's name, or what it is;
//! - `S secs tick id x y z yaw anim`: a body's record as the zone sent it, when it came;
//! - `F secs dt tick`: a frame, how long since the last, and the zone's tick it shows;
//! - `B id x y z told drawn anim phase speed vx vy`: a body in that frame: where it is
//!   drawn, the yaw the zone told and the yaw drawn, its stance, the stride's phase and
//!   the speed the animator reads, and the velocity the drawing was told.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;

use glam::Vec3;
use gm_model::anim::Animator;
use gm_net::quant;
use gm_net::snapshot::Snapshot;
use web_time::Instant;

use crate::avatars::Body;

struct Trace {
    out: Box<dyn Write>,
    began: Instant,
    named: HashMap<u32, String>,
    /// The yaw the zone told and the velocity of the bodies of this frame.
    told: HashMap<u32, (f32, Vec3)>,
}

thread_local! {
    static TRACE: RefCell<Option<Trace>> = RefCell::new(open());
}

fn open() -> Option<Trace> {
    let path = std::env::var_os("GM_TRACE_BODIES")?;
    let file = std::fs::File::create(&path)
        .map_err(|e| log::error!("no trace: {}: {e}", path.display()))
        .ok()?;
    Some(Trace {
        out: Box::new(std::io::BufWriter::with_capacity(1 << 20, file)),
        began: Instant::now(),
        named: HashMap::new(),
        told: HashMap::new(),
    })
}

fn with(f: impl FnOnce(&mut Trace) -> std::io::Result<()>) {
    if cfg!(feature = "trace") {
        TRACE.with_borrow_mut(|t| {
            if let Some(trace) = t
                && let Err(e) = f(trace)
            {
                log::error!("the trace ends: {e}");
                *t = None;
            }
        });
    }
}

/// A snapshot of the zone's as it came.
pub fn came(snapshot: Option<&Snapshot>) {
    with(|t| {
        let Some(s) = snapshot else { return Ok(()) };
        let secs = t.began.elapsed().as_secs_f64();
        for e in &s.entities {
            let [x, y, z] = quant::dequantize_pos3(e.pos);
            let yaw = quant::wire_to_yaw(e.yaw);
            writeln!(
                t.out,
                "S {secs:.4} {} {} {x} {y} {z} {yaw} {}",
                s.server_tick, e.id, e.anim
            )?;
        }
        Ok(())
    });
}

/// A frame begins that shows the zone at `tick`.
pub fn frame(dt: f32, tick: f64) {
    with(|t| {
        t.told.clear();
        let secs = t.began.elapsed().as_secs_f64();
        writeln!(t.out, "F {secs:.4} {dt:.5} {tick:.4}")
    });
}

/// What the zone, or the own prediction, told of a body before it was made a drawing.
pub fn told(id: u32, name: impl FnOnce() -> String, yaw: f32, vel: Vec3) {
    with(|t| {
        t.told.insert(id, (yaw, vel));
        let name = name();
        if t.named.get(&id) != Some(&name) {
            writeln!(t.out, "N {id} {name}")?;
            t.named.insert(id, name);
        }
        Ok(())
    });
}

/// A number of the animator's: its fields are its own, and what it prints of itself says
/// them.
fn read(printed: &str, field: &str) -> f32 {
    printed
        .split_once(field)
        .map(|(_, rest)| rest.split([',', ' ', '}']).next().unwrap_or(""))
        .and_then(|n| n.parse().ok())
        .unwrap_or(f32::NAN)
}

/// A body as it is drawn.
pub fn drawn(body: &Body, animator: &Animator) {
    with(|t| {
        let Some(&(told, vel)) = t.told.get(&body.key) else {
            return Ok(());
        };
        let printed = format!("{animator:?}");
        writeln!(
            t.out,
            "B {} {:.3} {:.3} {:.3} {told:.2} {:.3} {} {:.4} {:.2} {:.2} {:.2}",
            body.key,
            body.origin.x,
            body.origin.y,
            body.origin.z,
            body.yaw,
            body.anim,
            read(&printed, ", phase: "),
            read(&printed, ", speed: "),
            vel.x,
            vel.y,
        )
    });
}
