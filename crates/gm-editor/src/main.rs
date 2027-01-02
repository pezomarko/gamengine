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

mod edit;
mod handover;
mod http;
mod jobs;
mod journal;
mod land;
mod params;
mod tables;
mod things;

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

use edit::Lists;
use http::{Request, Response};
use jobs::{Jobs, Setup};
use journal::Journal;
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
    /// Every change the editor wrote, for the way back and the hand-over.
    journal: Mutex<Journal>,
    /// The pack's models, the content's creatures, the words' names.
    lists: Lists,
}

fn usage() -> ! {
    eprintln!(
        "gm-editor [--root DIR] [--zone NAME] [--zone-key KEY] [--build LAND] [--slot S] [--port N] [--display :N] [--sound] [--handover DIR]\n\
         gm-editor replay JOURNAL.json [--root DIR] [--zone NAME]   the journal's changes placed by content on the checkout's tables"
    );
    std::process::exit(2);
}

/// The arguments: the setup, the zone's key, the page's port, and the journal to replay when
/// the first word is `replay`.
fn args() -> Result<(Setup, String, u16, Option<PathBuf>)> {
    let mut root = std::env::current_dir()?;
    let mut zone = "valley".to_string();
    let mut key = "monastery_valley".to_string();
    let mut build = "first".to_string();
    let mut slot: u32 = 53;
    let mut port: Option<u16> = None;
    let mut display = None;
    let mut sound = false;
    let mut handover: Option<PathBuf> = None;
    let mut replay: Option<PathBuf> = None;
    let mut it = std::env::args().skip(1).peekable();
    if it.peek().is_some_and(|a| a == "replay") {
        it.next();
        replay = Some(PathBuf::from(it.next().unwrap_or_else(|| usage())));
    }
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
            "--handover" => handover = Some(PathBuf::from(value())),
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
    let handover = handover.unwrap_or_else(|| root.join("target/editor/handover"));
    Ok((
        Setup {
            root,
            build,
            inputs,
            slot,
            display,
            sound,
            handover,
        },
        key,
        port,
        replay,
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
    let (setup, zone_key, port, replay) = args()?;
    if let Some(journal_path) = replay {
        return handover::replay_command(&journal_path, &setup.inputs);
    }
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
        Err(_) => {
            eprintln!(
                "gm-editor: no land built yet in {}: building it now (about 12 s)",
                setup.land().display()
            );
            None
        }
    };
    let first_build = built.is_none();
    let journal = Journal::load(&setup.scratch().join("journal.json"));
    let lists = edit::lists(&setup.root);
    eprintln!(
        "gm-editor: {} models, {} creatures, {} named places; {} changes in the journal",
        lists.models.len(),
        lists.creatures.len(),
        lists.places.len(),
        journal.entries.len()
    );
    let state = Arc::new(State {
        setup,
        zone_key,
        zone: Mutex::new(zone),
        built: Mutex::new(built),
        jobs: Arc::new(Mutex::new(None)),
        client: Mutex::new(None),
        spot: Mutex::new(None),
        journal: Mutex::new(journal),
        lists,
    });
    let listener = match TcpListener::bind(&address) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            bail!(
                "gm-editor seems to be running already on http://{address}/ (the port is taken): use the page its own terminal printed, or end it first"
            );
        }
        Err(e) => return Err(e).with_context(|| format!("listening on {address}")),
    };
    if first_build {
        let st = state.clone();
        jobs::start(&state.jobs, "Build", move |j| {
            jobs::build(&st.setup, j)?;
            reload_land(&st);
            Ok(())
        })?;
    }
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
            let l = &s.lists;
            Ok(Response::json(&json!({
                "root": s.setup.root.display().to_string(),
                "zone": s.zone_key,
                "zone_name": zone_name(s),
                "inputs": s.setup.inputs.display().to_string(),
                "slot": s.setup.slot,
                "files": zone.files(),
                "things": things,
                "land": land,
                "job": job_json(s),
                "play": play_json(s),
                "spot": *s.spot.lock().unwrap(),
                "lists": {
                    "models": l.models,
                    "creatures": l.creatures,
                    "bounds": l.bounds.iter().map(|(m, a, b)| json!([m, a, b])).collect::<Vec<_>>(),
                    "names": l.names,
                    "places": l.places,
                },
                "changes": changes_json(s),
            })))
        }
        ("GET", "/api/changes") => Ok(Response::json(&changes_json(s))),
        ("POST", "/api/set") => {
            let v = body_json(req)?;
            let id = v
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("id missing"))?;
            let changes: Vec<(String, String)> = v
                .get("changes")
                .and_then(Value::as_object)
                .ok_or_else(|| anyhow!("changes missing"))?
                .iter()
                .map(|(k, v)| {
                    (
                        k.clone(),
                        v.as_str()
                            .map(str::to_string)
                            .unwrap_or_else(|| v.to_string()),
                    )
                })
                .collect();
            let mut zone = s.zone.lock().unwrap();
            check_was(&zone, id, &v)?;
            let mut j = s.journal.lock().unwrap();
            let id = edit::set(&mut zone, &mut j, &s.lists, id, &changes)?;
            let built = s.built.lock().unwrap();
            let warnings = warnings_at(s, &zone, built.as_ref(), &id, old_place(&v));
            Ok(Response::json(&json!({"id": id, "warnings": warnings})))
        }
        ("POST", "/api/move") => {
            let v = body_json(req)?;
            let id = v
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("id missing"))?;
            let (x, y) = (
                f(&v, "x").ok_or_else(|| anyhow!("x missing"))?,
                f(&v, "y").ok_or_else(|| anyhow!("y missing"))?,
            );
            // A yaw that is there but no number (a word in the box) is refused, not taken as none.
            let yaw = match v.get("yaw") {
                None | Some(Value::Null) => None,
                Some(y) => Some(y.as_f64().ok_or_else(|| {
                    anyhow!("a yaw is a number of degrees (0 east, 90 north), not {y}")
                })?),
            };
            let mut zone = s.zone.lock().unwrap();
            check_was(&zone, id, &v)?;
            let mut j = s.journal.lock().unwrap();
            let built = s.built.lock().unwrap();
            let id = edit::move_to(&mut zone, &mut j, &s.lists, built.as_ref(), id, x, y, yaw)?;
            let warnings = warnings_at(s, &zone, built.as_ref(), &id, old_place(&v));
            Ok(Response::json(&json!({"id": id, "warnings": warnings})))
        }
        ("POST", "/api/add") => {
            let v = body_json(req)?;
            let kind = v
                .get("kind")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("kind missing"))?;
            let what = v
                .get("what")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("what missing"))?;
            let (x, y) = (
                f(&v, "x").ok_or_else(|| anyhow!("x missing"))?,
                f(&v, "y").ok_or_else(|| anyhow!("y missing"))?,
            );
            let mut zone = s.zone.lock().unwrap();
            let mut j = s.journal.lock().unwrap();
            let built = s.built.lock().unwrap();
            let new = edit::New {
                kind: kind.to_string(),
                what: what.to_string(),
                x,
                y,
                yaw: f(&v, "yaw").unwrap_or(0.0),
            };
            let id = edit::add(&mut zone, &mut j, built.as_ref(), &s.lists, &new)?;
            let warnings = warnings_at(s, &zone, built.as_ref(), &id, None);
            Ok(Response::json(&json!({"id": id, "warnings": warnings})))
        }
        ("POST", "/api/delete") => {
            let v = body_json(req)?;
            let id = v
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("id missing"))?;
            let mut zone = s.zone.lock().unwrap();
            check_was(&zone, id, &v)?;
            let mut j = s.journal.lock().unwrap();
            edit::delete(&mut zone, &mut j, &s.lists, id)?;
            Ok(Response::json(&json!({"ok": true})))
        }
        ("POST", "/api/discard") => {
            let v = body_json(req)?;
            let id = v
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("id missing"))?;
            let mut zone = s.zone.lock().unwrap();
            check_was(&zone, id, &v)?;
            let mut j = s.journal.lock().unwrap();
            let words = edit::discard_thing(&mut zone, &mut j, &s.lists, id)?;
            Ok(Response::json(&json!({"words": words})))
        }
        ("POST", "/api/restore") => {
            let v = body_json(req)?;
            let index = v
                .get("index")
                .and_then(Value::as_u64)
                .ok_or_else(|| anyhow!("index missing"))? as usize;
            let mut zone = s.zone.lock().unwrap();
            let mut j = s.journal.lock().unwrap();
            let words = edit::restore(&mut zone, &mut j, index)?;
            Ok(Response::json(&json!({"words": words})))
        }
        ("POST", "/api/handover") => {
            let j = s.journal.lock().unwrap();
            if j.entries.is_empty() {
                bail!("nothing to hand over: the journal holds no change");
            }
            let dir = handover::write(&s.setup.root, &s.setup.inputs, &j, &s.setup.handover)?;
            Ok(Response::json(&json!({"dir": dir.display().to_string()})))
        }
        ("POST", "/api/update") => {
            // The page asked first.
            if s.jobs
                .lock()
                .unwrap()
                .as_ref()
                .is_some_and(|j| j.exit.is_none())
            {
                bail!("a job runs: wait for it");
            }
            let mut zone = s.zone.lock().unwrap();
            let mut j = s.journal.lock().unwrap();
            let words =
                handover::update(&s.setup.root, &s.setup.inputs, &mut j, &s.setup.handover)?;
            *zone = Zone::read(&s.setup.inputs)?;
            Ok(Response::json(&json!({"words": words})))
        }
        ("POST", "/api/discard-all") => {
            // The page asked first. The patch of what goes is written before anything goes.
            let rel = journal::relative(&s.setup.root, &s.setup.inputs)?;
            let out = s.setup.scratch().join(format!(
                "discarded-{}.patch",
                journal::now().replace([' ', ':'], "-")
            ));
            let written = journal::discard_all(&s.setup.root, &rel, &out)?;
            let mut zone = s.zone.lock().unwrap();
            *zone = Zone::read(&s.setup.inputs)?;
            s.journal.lock().unwrap().clear()?;
            Ok(Response::json(
                &json!({"patch": written.display().to_string()}),
            ))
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
            // The land's lock is held only to read where it is and which build it is: the
            // drawing runs without it, so that nothing else waits for the draw.
            let (dir, hash, side) = {
                let built = s.built.lock().unwrap();
                let b = built.as_ref().ok_or_else(|| anyhow!("no built land"))?;
                (b.dir.clone(), b.hash, b.side)
            };
            let cache = s.setup.scratch().join("plans");
            let path = land::picture(
                &s.setup.bin("gm-tools"),
                &s.setup.root,
                &land::Drawn { dir, hash, side },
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
            // `{"x": .., "y": .., "yaw": ..}` sets the spot; `{"clear": true}` clears it;
            // anything else is refused and the spot stays.
            let v = body_json(req)?;
            let spot = if v.get("clear").and_then(Value::as_bool) == Some(true) {
                None
            } else {
                let (x, y) = (
                    f(&v, "x")
                        .ok_or_else(|| anyhow!("the spot needs x and y (units), or clear: true"))?,
                    f(&v, "y")
                        .ok_or_else(|| anyhow!("the spot needs x and y (units), or clear: true"))?,
                );
                let built = s.built.lock().unwrap();
                let z = f(&v, "z").or_else(|| built.as_ref().and_then(|b| b.height(x, y)));
                let z = z.ok_or_else(|| {
                    anyhow!("no ground under ({x:.0}, {y:.0}): off the land, or not built yet")
                })?;
                Some([x, y, z + 26.0, f(&v, "yaw").unwrap_or(0.0)])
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
            // Only the client this program opened is ended, by its own handle: asked to end
            // first (so that it logs out), ended outright after five seconds.
            let mut g = s.client.lock().unwrap();
            let closed = match g.take() {
                Some(c) => {
                    jobs::close_client(c);
                    true
                }
                None => false,
            };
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
                // The editor's own account and character, made at the first need.
                jobs::ensure_character(&st.setup, j)?;
                let spot = *st.spot.lock().unwrap();
                match spot {
                    Some([x, y, z, yaw]) => {
                        // What the built land says of the spot before the game is asked (P1):
                        // a body cannot stand in the water, in a solid, on a thing.
                        let doubts = {
                            let built = st.built.lock().unwrap();
                            built
                                .as_ref()
                                .map(|b| b.trouble(x, y, z - 26.0, &st.zone_key, "the spot", &[]))
                                .unwrap_or_default()
                        };
                        if !doubts.is_empty()
                            && let Some(job) = j.lock().unwrap().as_mut()
                        {
                            job.log.push_str(&format!(
                                "DOUBT: {}: a body may not be able to stand there; the game then sets you down beside it or at the nearest rest place\n",
                                doubts.join("; ")
                            ));
                        }
                        jobs::play_place(&st.setup, j, [x, y, z], yaw)?;
                    }
                    None => {
                        if let Some(job) = j.lock().unwrap().as_mut() {
                            job.log.push_str("no spot chosen (Play here, then a click on the plan): the character arrives where it was\n");
                        }
                    }
                }
                let mark = jobs::zone_log_len(&st.setup);
                open_client(&st, j)?;
                if let Some([x, y, ..]) = spot {
                    // Where the game set him down, read from the zone's own log (P1): said on
                    // the page, so that he knows why he stands somewhere else.
                    jobs::report_arrival(&st.setup, j, mark, [x, y]);
                }
                Ok(())
            })?;
            Ok(Response::json(&json!({"ok": true})))
        }
        _ => Ok(Response::error(404, "no such page")),
    }
}

/// A request's `was` (the thing's name and place as the page had them) held against the
/// thing at that id now: a line number shifts when a row above it goes (a second tab, a
/// reload not yet made), and the change would land on another thing. A request without it
/// is refused: a line number alone names no thing.
fn check_was(zone: &Zone, id: &str, v: &Value) -> Result<()> {
    let Some(was) = v.get("was").filter(|w| w.is_object()) else {
        bail!(
            "the change names no thing: every change carries `was`, the thing's name and place as the page had them (name, x, y), so that it cannot land on another line: press Reload and pick it again"
        );
    };
    let t = edit::thing(zone, id)?;
    let name = was.get("name").and_then(Value::as_str).unwrap_or("");
    let (x, y) = (
        f(was, "x").unwrap_or(t.at[0]),
        f(was, "y").unwrap_or(t.at[1]),
    );
    if name != t.name || (x - t.at[0]).abs() > 0.5 || (y - t.at[1]).abs() > 0.5 {
        bail!(
            "the thing at {id} is {} at {:.0}, {:.0} now, not {name} at {x:.0}, {y:.0}: the tables changed (another tab, or a change outside the editor): press Reload and pick it again",
            t.name,
            t.at[0],
            t.at[1]
        );
    }
    Ok(())
}

/// Warnings on where a thing stands now, from the built land (a wall, the water, the zone's
/// edge, another thing, another person) and from the tables (a pad's level far from the
/// ground, a plot across a wall): said at the change, not minutes later by the check, as
/// warnings he may overrule. `old` is where the thing stood before the change (the request's
/// `was`), so that its own built instance there is not "another thing".
fn warnings_at(
    s: &State,
    zone: &Zone,
    built: Option<&Built>,
    id: &str,
    old: Option<[f64; 2]>,
) -> Vec<String> {
    let (Some(b), Ok(t)) = (built, edit::thing(zone, id)) else {
        return Vec::new();
    };
    let name = edit::plain_name(&t, &s.lists);
    match t.shape {
        things::Shape::Point => {
            // A person stands on the ground wherever its row's z came from (the zone sets
            // its feet down): tested at the foot, on the new ground. A row keeps its z (a
            // barrel on a wall top stands where its table says).
            let ground = b.height(t.at[0], t.at[1]).unwrap_or(0.0);
            let z = if t.kind == "person" || t.at[2] == 0.0 {
                ground
            } else {
                t.at[2]
            };
            // A thing is not in the way of itself: its own instance where the land was built
            // with it, and the solids its row `replaces` or `hides` ("... at X Y; ...").
            let mut own: Vec<[f64; 2]> = vec![old.unwrap_or([t.at[0], t.at[1]])];
            for (k, v) in &t.cells {
                if k == "replaces" || k == "hides" {
                    own.extend(places_named(v));
                }
            }
            let mut out = b.trouble(t.at[0], t.at[1], z, &s.zone_key, &name, &own);
            if t.kind == "person" {
                // Another person of the tables within three quarters of a metre: the built
                // land holds no people, so `trouble` cannot see them.
                for o in zone.things() {
                    if o.kind != "person" || o.id == t.id {
                        continue;
                    }
                    let d = ((o.at[0] - t.at[0]).powi(2) + (o.at[1] - t.at[1]).powi(2)).sqrt();
                    if d < 24.0 {
                        out.push(format!(
                            "{name} stands on another person ({}, {:.1} m off)",
                            edit::plain_name(&o, &s.lists),
                            d / things::U
                        ));
                        break;
                    }
                }
            }
            out
        }
        things::Shape::Rect { x0, y0, x1, y1 } => {
            let mut out = Vec::new();
            if t.kind == "level pad" {
                // Its level against the ground under its middle (a pad 50 m up is a cliff).
                let level = t
                    .cells
                    .iter()
                    .find(|(k, _)| k == "level_m")
                    .and_then(|(_, v)| v.trim().parse::<f64>().ok());
                if let (Some(level), Some(g)) = (level, b.height(t.at[0], t.at[1])) {
                    let off = level - g / things::U;
                    if off.abs() > 5.0 {
                        out.push(format!(
                            "the pad {name} is set {:.1} m {} the ground under its middle (ground {:.1} m, level {level} m): a cliff, unless that is wanted",
                            off.abs(),
                            if off > 0.0 { "above" } else { "below" },
                            g / things::U
                        ));
                    }
                }
            }
            // A field across a wall or a house is a fault he should see; a level pad stands
            // under buildings by design (the Green's, the monastery's), so it is not told.
            if t.kind != "level pad"
                && let Some(w) = b.solid_in_rect([x0, y0, x1, y1], &name)
            {
                out.push(w);
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Where a change's request says the thing stood (`was`: x, y), or none.
fn old_place(v: &Value) -> Option<[f64; 2]> {
    let was = v.get("was")?;
    Some([f(was, "x")?, f(was, "y")?])
}

/// The places a dressing row's `replaces` or `hides` cell names (`shrine (the abbey path):
/// pillar at 87783 96370; the shrine_bowl at 87768 96380`): every "at X Y", in units.
fn places_named(cell: &str) -> Vec<[f64; 2]> {
    let mut out = Vec::new();
    for part in cell.split(';') {
        let Some((_, tail)) = part.rsplit_once(" at ") else {
            continue;
        };
        let mut it = tail.split_whitespace();
        if let (Some(x), Some(y)) = (
            it.next().and_then(|s| s.parse::<f64>().ok()),
            it.next().and_then(|s| s.parse::<f64>().ok()),
        ) {
            out.push([x, y]);
        }
    }
    out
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

/// The zone's name in the game's words: its `[zone] words = "place.KEY"` row of params.toml
/// looked up in the words' places, else the words of its own key, else the key.
fn zone_name(s: &State) -> String {
    let key = std::fs::read_to_string(s.setup.inputs.join("params.toml"))
        .ok()
        .and_then(|t| {
            t.lines()
                .find_map(|l| {
                    l.trim()
                        .strip_prefix("words")
                        .and_then(|r| r.trim_start().strip_prefix('='))
                })
                .map(|v| {
                    v.trim()
                        .trim_matches('"')
                        .split('#')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_string()
                })
        })
        .and_then(|w| w.strip_prefix("place.").map(str::to_string))
        .unwrap_or_else(|| s.zone_key.clone());
    s.lists
        .places
        .iter()
        .find(|(k, _)| *k == key || *k == s.zone_key)
        .map(|(_, n)| n.clone())
        .unwrap_or_else(|| s.zone_key.clone())
}

/// The changes as the page shows them: the journal in words, git's stat of the zone's folder,
/// and whether the land was built since the last change.
fn changes_json(s: &State) -> Value {
    let j = s.journal.lock().unwrap();
    let rel = journal::relative(&s.setup.root, &s.setup.inputs).unwrap_or_default();
    let stat = journal::patch(&s.setup.root, &rel)
        .map(|(_, st)| st)
        .unwrap_or_default();
    let built_at = std::fs::metadata(s.setup.land().join("land.gmlm"))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    let last_change = j.entries.last().map(|e| e.when.clone());
    // The journal's clock is UTC text; the build's is the epoch: compared in the same form.
    let built_text = built_at.map(journal::stamp);
    let unbuilt = match (&last_change, &built_text) {
        (Some(c), Some(b)) => c > b,
        (Some(_), None) => true,
        _ => false,
    };
    json!({
        "journal": j.to_json(),
        "stat": stat,
        "unbuilt": unbuilt,
        "built_at": built_text,
        "head": journal::head(&s.setup.root).unwrap_or_default(),
    })
}

fn job_json(s: &State) -> Value {
    match s.jobs.lock().unwrap().as_ref() {
        // `words`: the job's own result sentence where it has one (Play: where the game set
        // him down), for the page's result line and for anything that reads the API.
        Some(j) => json!({
            "name": j.name, "log": j.log, "exit": j.exit, "seconds": j.seconds,
            "words": j.log.lines().rev().find_map(|l| l.strip_prefix("ARRIVAL: ")),
        }),
        None => Value::Null,
    }
}

fn play_json(s: &State) -> Value {
    json!({
        "slot": s.setup.slot,
        "stack": jobs::stack_up(&s.setup),
        "character": jobs::CHARACTER,
        "own": jobs::character(&s.setup),
        "client": client_running(s),
        "display": s.setup.display,
        "sound": s.setup.sound,
    })
}
