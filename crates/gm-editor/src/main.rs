//! `gm-editor`: the land editor (docs/EDITOR.md). A zone of the land seen from above in a
//! browser page on this machine, its things picked and read from the zone's own tables, the
//! land built from those tables, checked, and played on a stage slot of its own.
//!
//! ```text
//! gm-editor [--root DIR] [--zone NAME] [--zone-key KEY] [--build LAND] [--slot S] [--port N]
//!           [--display :N] [--sound]
//! ```
//!
//! `--root` the checkout (default: the working directory); `--zone` the inputs under
//! `assets/land/` (`valley`), `--zone-key` the zone's key in the built land
//! (`monastery_valley`), `--build` what `gm-tools land build` builds (`first`); `--slot` the
//! stage slot the stack runs on (53); `--port` the page's port (28000 + the slot, outside the
//! slot's own twenty); `--display` where the client opens (default: this display); `--sound`
//! lets the client sound (muted otherwise). It prints the page's URL with this start's token
//! and serves until it is ended.

mod http;
mod jobs;
mod land;
mod tables;
mod things;

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

use http::{Request, Response};
use jobs::{Jobs, Setup};
use land::Built;
use things::Zone;

const PAGE: &str = include_str!("../page/index.html");

struct State {
    setup: Setup,
    zone_key: String,
    zone: Mutex<Zone>,
    built: Mutex<Option<Built>>,
    jobs: Jobs,
    /// The client the editor opened, while it runs.
    client: Mutex<Option<std::process::Child>>,
    /// Where Play sets the character down: x, y, z, yaw.
    spot: Mutex<Option<[f64; 4]>>,
}

fn usage() -> ! {
    eprintln!(
        "gm-editor [--root DIR] [--zone NAME] [--zone-key KEY] [--build LAND] [--slot S] [--port N] [--display :N] [--sound]"
    );
    std::process::exit(2);
}

fn args() -> Result<(Setup, String, u16)> {
    let mut root = std::env::current_dir()?;
    let mut zone = "valley".to_string();
    let mut key = "monastery_valley".to_string();
    let mut build = "first".to_string();
    let mut slot: u32 = 53;
    let mut port: Option<u16> = None;
    let mut display = None;
    let mut sound = false;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut value = || it.next().unwrap_or_else(|| usage());
        match a.as_str() {
            "--root" => root = PathBuf::from(value()),
            "--zone" => zone = value(),
            "--zone-key" => key = value(),
            "--build" => build = value(),
            "--slot" => slot = value().parse().context("--slot")?,
            "--port" => port = Some(value().parse().context("--port")?),
            "--display" => display = Some(value()),
            "--sound" => sound = true,
            _ => usage(),
        }
    }
    if slot > 99 {
        bail!("--slot S is 0 to 99");
    }
    let root = root
        .canonicalize()
        .with_context(|| format!("--root {}", root.display()))?;
    let inputs = root.join("assets/land").join(&zone);
    if !inputs.is_dir() {
        bail!("no zone {zone}: {} is not a directory", inputs.display());
    }
    let port = port.unwrap_or(28000 + slot as u16);
    Ok((
        Setup {
            root,
            build,
            inputs,
            slot,
            display,
            sound,
        },
        key,
        port,
    ))
}

/// Sixteen random bytes as hex, from the system.
fn token() -> Result<String> {
    use std::io::Read;
    let mut b = [0u8; 16];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut b)?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

fn main() -> Result<()> {
    let (setup, zone_key, port) = args()?;
    let token = token()?;
    let address = format!("127.0.0.1:{port}");
    for b in ["gm-tools", "gm-hub", "gm-server", "gm-client"] {
        if !setup.bin(b).is_file() {
            eprintln!(
                "gm-editor: {} is missing: build it (cargo build --release -p {b}) or start through scripts/dev/land-editor.sh",
                setup.bin(b).display()
            );
        }
    }
    let zone = Zone::read(&setup.inputs)?;
    let built = match Built::open(&setup.land()) {
        Ok(b) => {
            eprintln!(
                "gm-editor: the built land {} ({} instances)",
                setup.land().display(),
                b.instances.len()
            );
            Some(b)
        }
        Err(e) => {
            eprintln!("gm-editor: no built land yet ({e:#}): press Build in the page");
            None
        }
    };
    let state = Arc::new(State {
        setup,
        zone_key,
        zone: Mutex::new(zone),
        built: Mutex::new(built),
        jobs: Arc::new(Mutex::new(None)),
        client: Mutex::new(None),
        spot: Mutex::new(None),
    });
    let listener =
        TcpListener::bind(&address).with_context(|| format!("listening on {address}"))?;
    println!("gm-editor: the page is http://{address}/?token={token}");
    println!(
        "gm-editor: zone {} of {}, slot {}",
        state.zone_key,
        state.setup.inputs.display(),
        state.setup.slot
    );
    let a2 = address.clone();
    http::serve(listener, move |req| {
        if let Err(why) = http::allowed(req, &a2, &token) {
            return Response::error(403, why);
        }
        match route(&state, req) {
            Ok(r) => r,
            Err(e) => Response::json(&json!({"error": format!("{e:#}")})),
        }
    });
    Ok(())
}

fn num_arg(req: &Request, name: &str) -> Result<f64> {
    req.arg(name)
        .ok_or_else(|| anyhow!("{name} missing"))?
        .parse()
        .with_context(|| format!("{name} is not a number"))
}

fn body_json(req: &Request) -> Result<Value> {
    if req.body.is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_slice(&req.body).context("the body is not JSON")
}

fn f(v: &Value, k: &str) -> Option<f64> {
    v.get(k).and_then(Value::as_f64)
}

/// Whether the client the editor opened still runs (and forget it when it has ended).
fn client_running(state: &State) -> bool {
    let mut g = state.client.lock().unwrap();
    if let Some(c) = g.as_mut() {
        match c.try_wait() {
            Ok(None) => return true,
            _ => *g = None,
        }
    }
    false
}

fn route(state: &Arc<State>, req: &Request) -> Result<Response> {
    let s = state;
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => Ok(Response::html(PAGE)),
        ("GET", "/api/state") => {
            let zone = s.zone.lock().unwrap();
            let things: Vec<Value> = zone.things().iter().map(|t| t.to_json()).collect();
            let built = s.built.lock().unwrap();
            let land = match built.as_ref() {
                Some(b) => b.summary(&s.zone_key)?,
                None => Value::Null,
            };
            Ok(Response::json(&json!({
                "root": s.setup.root.display().to_string(),
                "zone": s.zone_key,
                "inputs": s.setup.inputs.display().to_string(),
                "slot": s.setup.slot,
                "files": zone.files(),
                "things": things,
                "land": land,
                "job": job_json(s),
                "play": play_json(s),
                "spot": *s.spot.lock().unwrap(),
            })))
        }
        ("GET", "/api/job") => Ok(Response::json(
            &json!({"job": job_json(s), "play": play_json(s)}),
        )),
        ("GET", "/api/ground") => {
            let (x, y) = (num_arg(req, "x")?, num_arg(req, "y")?);
            let built = s.built.lock().unwrap();
            let b = built.as_ref().ok_or_else(|| anyhow!("no built land"))?;
            Ok(Response::json(&b.ground(x, y)))
        }
        ("GET", "/api/near") => {
            let (x, y) = (num_arg(req, "x")?, num_arg(req, "y")?);
            let within = num_arg(req, "within").unwrap_or(192.0).clamp(1.0, 3200.0);
            let built = s.built.lock().unwrap();
            let b = built.as_ref().ok_or_else(|| anyhow!("no built land"))?;
            let zone = s.zone.lock().unwrap();
            Ok(Response::json(&match b.nearest(x, y, within) {
                Some((i, d)) => json!({
                    "model": i.model, "x": i.at[0], "y": i.at[1], "z": i.at[2],
                    "yaw": i.yaw, "scale": i.scale, "distance": d,
                    "rules": zone.rules_naming(&i.model),
                    "ground": b.ground(x, y),
                }),
                None => json!({"model": Value::Null, "ground": b.ground(x, y)}),
            }))
        }
        ("GET", "/plan.png") => {
            let tiles = [
                num_arg(req, "c0")? as i32,
                num_arg(req, "c1")? as i32,
                num_arg(req, "r0")? as i32,
                num_arg(req, "r1")? as i32,
            ];
            let scale = num_arg(req, "scale")?;
            let built = s.built.lock().unwrap();
            let b = built.as_ref().ok_or_else(|| anyhow!("no built land"))?;
            let cache = s.setup.scratch().join("plans");
            let path = land::picture(
                &s.setup.bin("gm-tools"),
                &s.setup.root,
                b,
                &cache,
                tiles,
                scale,
            )?;
            Ok(Response::png(std::fs::read(&path)?))
        }
        ("POST", "/api/reload") => {
            *s.zone.lock().unwrap() = Zone::read(&s.setup.inputs)?;
            reload_land(s);
            Ok(Response::json(&json!({"ok": true})))
        }
        ("POST", "/api/build") => {
            let st = state.clone();
            jobs::start(&s.jobs, "Build", move |j| {
                jobs::build(&st.setup, j)?;
                reload_land(&st);
                Ok(())
            })?;
            Ok(Response::json(&json!({"ok": true})))
        }
        ("POST", "/api/check") => {
            let st = state.clone();
            jobs::start(&s.jobs, "Check", move |j| jobs::check(&st.setup, j))?;
            Ok(Response::json(&json!({"ok": true})))
        }
        ("POST", "/api/spot") => {
            let v = body_json(req)?;
            let spot = match (f(&v, "x"), f(&v, "y")) {
                (Some(x), Some(y)) => {
                    let built = s.built.lock().unwrap();
                    let z = f(&v, "z").or_else(|| built.as_ref().and_then(|b| b.height(x, y)));
                    let z = z.ok_or_else(|| {
                        anyhow!("no ground under ({x}, {y}): build the land first")
                    })?;
                    Some([x, y, z + 26.0, f(&v, "yaw").unwrap_or(0.0)])
                }
                _ => None,
            };
            *s.spot.lock().unwrap() = spot;
            Ok(Response::json(&json!({"spot": spot})))
        }
        ("POST", "/api/play/start") => {
            let st = state.clone();
            jobs::start(&s.jobs, "Stack start", move |j| {
                jobs::play_start(&st.setup, j)
            })?;
            Ok(Response::json(&json!({"ok": true})))
        }
        ("POST", "/api/play/stop") => {
            let st = state.clone();
            jobs::start(&s.jobs, "Stack stop", move |j| {
                jobs::play_stop(&st.setup, j)
            })?;
            Ok(Response::json(&json!({"ok": true})))
        }
        ("POST", "/api/play/client") => {
            if client_running(s) {
                bail!("the client is open already");
            }
            let st = state.clone();
            jobs::start(&s.jobs, "Client", move |j| open_client(&st, j))?;
            Ok(Response::json(&json!({"ok": true})))
        }
        ("POST", "/api/play/close") => {
            // Only the client this program opened is ended, by its own handle.
            let mut g = s.client.lock().unwrap();
            let closed = match g.as_mut() {
                Some(c) => {
                    let _ = c.kill();
                    let _ = c.wait();
                    true
                }
                None => false,
            };
            *g = None;
            Ok(Response::json(&json!({"closed": closed})))
        }
        ("POST", "/api/play") => {
            // Play: the stack on the built land, the character at the spot, the client.
            if client_running(s) {
                bail!("the client is open already: close it first (Esc, Quit), then press Play");
            }
            let st = state.clone();
            jobs::start(&s.jobs, "Play", move |j| {
                jobs::play_start(&st.setup, j)?;
                let spot = *st.spot.lock().unwrap();
                match spot {
                    Some([x, y, z, yaw]) => {
                        if jobs::character(&st.setup).is_some() {
                            jobs::play_place(&st.setup, j, [x, y, z], yaw)?;
                        } else if let Some(job) = j.lock().unwrap().as_mut() {
                            job.log.push_str(
                                "no character yet: make an account and a character in the client (you arrive at the Gateway); the next Play sets it down where you pointed\n",
                            );
                        }
                    }
                    None => {
                        if let Some(job) = j.lock().unwrap().as_mut() {
                            job.log.push_str("no spot chosen (Play here, then a click on the plan): the character arrives where it was\n");
                        }
                    }
                }
                open_client(&st, j)
            })?;
            Ok(Response::json(&json!({"ok": true})))
        }
        _ => Ok(Response::error(404, "no such page")),
    }
}

fn open_client(st: &State, j: &Jobs) -> Result<()> {
    let child = jobs::play_client(&st.setup, j)?;
    *st.client.lock().unwrap() = Some(child);
    Ok(())
}

fn reload_land(s: &State) {
    let b = Built::open(&s.setup.land()).ok();
    *s.built.lock().unwrap() = b;
}

fn job_json(s: &State) -> Value {
    match s.jobs.lock().unwrap().as_ref() {
        Some(j) => json!({"name": j.name, "log": j.log, "exit": j.exit, "seconds": j.seconds}),
        None => Value::Null,
    }
}

fn play_json(s: &State) -> Value {
    json!({
        "slot": s.setup.slot,
        "stack": jobs::stack_up(&s.setup),
        "character": jobs::character(&s.setup),
        "client": client_running(s),
        "display": s.setup.display,
        "sound": s.setup.sound,
    })
}
