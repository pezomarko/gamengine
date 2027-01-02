//! The editor's long commands (docs/EDITOR.md 4): Build, Check and Play run as programs of
//! the checkout (`gm-tools`, `scripts/dev/land-stack.sh`, `gm-client`) on a thread of their
//! own, their output gathered for the page, one at a time. The editor never runs a command
//! a request names: every request picks one of these by its name.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use anyhow::{Context, Result, anyhow, bail};

/// A command running or finished.
#[derive(Clone, Debug, Default)]
pub struct Job {
    pub name: String,
    pub log: String,
    /// Its exit code once it has ended (`None` while it runs).
    pub exit: Option<i32>,
    pub seconds: f64,
}

/// What the jobs need to know of the machine: the checkout, the slot, the displays.
#[derive(Clone, Debug)]
pub struct Setup {
    /// The checkout the editor works in.
    pub root: PathBuf,
    /// The land to build (`first`) and the zone's inputs (`assets/land/valley`).
    pub build: String,
    pub inputs: PathBuf,
    /// The stage slot the stack runs on.
    pub slot: u32,
    /// The display the client opens on (`None`: the one the editor has).
    pub display: Option<String>,
    /// Whether the client may sound.
    pub sound: bool,
    /// Where "Hand over" writes its folders.
    pub handover: PathBuf,
}

impl Setup {
    pub fn bin(&self, name: &str) -> PathBuf {
        self.root.join("target/release").join(name)
    }

    /// The editor's scratch directory.
    pub fn scratch(&self) -> PathBuf {
        self.root.join("target/editor")
    }

    /// The built land.
    pub fn land(&self) -> PathBuf {
        self.scratch().join("land")
    }

    /// The lands' directory the client and the stack read the land from, under the name the
    /// journey gives it (`town`, a link to the built land).
    pub fn lands(&self) -> PathBuf {
        self.scratch().join("lands")
    }

    /// The slot's directory (docs/BUILDING.md, "A stage per slot").
    pub fn slot_dir(&self) -> PathBuf {
        let root = std::env::var_os("GM_STAGE_ROOT")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|h| PathBuf::from(h).join(".local/share/gamengine/stage"))
            })
            .unwrap_or_else(|| PathBuf::from("stage"));
        root.join(format!("slot-{}", self.slot))
    }

    fn stack(&self) -> Command {
        let mut c = Command::new(self.root.join("scripts/dev/land-stack.sh"));
        c.current_dir(&self.root);
        c
    }
}

/// The one job at a time, shared with the server.
pub type Jobs = Arc<Mutex<Option<Job>>>;

fn append(jobs: &Jobs, text: &str) {
    if let Some(j) = jobs.lock().unwrap().as_mut() {
        j.log.push_str(text);
        if !text.ends_with('\n') {
            j.log.push('\n');
        }
    }
}

/// Run a command, its output into the job's log as it comes; its exit code.
fn run(jobs: &Jobs, mut cmd: Command) -> Result<i32> {
    let shown: Vec<String> = std::iter::once(cmd.get_program().to_string_lossy().into_owned())
        .chain(cmd.get_args().map(|a| a.to_string_lossy().into_owned()))
        .collect();
    append(jobs, &format!("$ {}", shown.join(" ")));
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .with_context(|| format!("starting {}", shown[0]))?;
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let j2 = jobs.clone();
    let t = std::thread::spawn(move || pump(&j2, err));
    pump(jobs, out);
    let _ = t.join();
    let status = child.wait()?;
    let code = status.code().unwrap_or(-1);
    append(jobs, &format!("(exit {code})"));
    Ok(code)
}

fn pump(jobs: &Jobs, mut r: impl std::io::Read) {
    let mut buf = [0u8; 4096];
    let mut rest = Vec::new();
    loop {
        let n = match r.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        rest.extend_from_slice(&buf[..n]);
        while let Some(k) = rest.iter().position(|&b| b == b'\n') {
            let line: Vec<u8> = rest.drain(..=k).collect();
            append(jobs, &plain(&String::from_utf8_lossy(&line)));
        }
    }
    if !rest.is_empty() {
        append(jobs, &plain(&String::from_utf8_lossy(&rest)));
    }
}

/// A line without the terminal's colour codes (`ESC [ ... m`, as the hub and the zones
/// print them).
fn plain(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// Start `name` unless a job runs; `work` runs on a thread and its result ends the job.
pub fn start(
    jobs: &Jobs,
    name: &str,
    work: impl FnOnce(&Jobs) -> Result<()> + Send + 'static,
) -> Result<()> {
    {
        let mut g = jobs.lock().unwrap();
        if let Some(j) = g.as_ref()
            && j.exit.is_none()
        {
            bail!("{} is still running: wait for it", j.name);
        }
        *g = Some(Job {
            name: name.to_string(),
            ..Job::default()
        });
    }
    let jobs = jobs.clone();
    std::thread::spawn(move || {
        let t0 = Instant::now();
        let r = work(&jobs);
        let mut g = jobs.lock().unwrap();
        if let Some(j) = g.as_mut() {
            match r {
                Ok(()) => j.exit = Some(0),
                Err(e) => {
                    j.log.push_str(&format!("FAILED: {e:#}\n"));
                    j.exit = Some(1);
                }
            }
            j.seconds = t0.elapsed().as_secs_f64();
        }
    });
    Ok(())
}

/// Build the land from the checkout's tables into the scratch directory, whole.
pub fn build(setup: &Setup, jobs: &Jobs) -> Result<()> {
    let land = setup.land();
    if land.exists() {
        std::fs::remove_dir_all(&land).with_context(|| format!("clearing {}", land.display()))?;
    }
    let mut c = Command::new(setup.bin("gm-tools"));
    c.current_dir(&setup.root)
        .args(["land", "build", &setup.build, "--out"])
        .arg(&land)
        .arg("--inputs")
        .arg(&setup.inputs);
    if run(jobs, c)? != 0 {
        bail!("the land did not build");
    }
    link_lands(setup)?;
    Ok(())
}

/// The lands' directory with `town` pointing at the built land.
fn link_lands(setup: &Setup) -> Result<()> {
    let lands = setup.lands();
    std::fs::create_dir_all(&lands)?;
    let town = lands.join("town");
    if std::fs::symlink_metadata(&town).is_ok() {
        std::fs::remove_file(&town)?;
    }
    std::os::unix::fs::symlink(setup.land(), &town)
        .with_context(|| format!("linking {}", town.display()))
}

/// `land check` on the built land: its lines, the faults among them.
pub fn check(setup: &Setup, jobs: &Jobs) -> Result<()> {
    if !setup.land().join("land.gmlm").is_file() {
        bail!("no built land: press Build first");
    }
    let mut c = Command::new(setup.bin("gm-tools"));
    c.current_dir(&setup.root)
        .args(["land", "check"])
        .arg(setup.land())
        .arg("--inputs")
        .arg(setup.inputs.join("../pair"));
    if run(jobs, c)? != 0 {
        bail!("the check found faults (listed above)");
    }
    Ok(())
}

/// The slot's stack: up (the hub runs), half (its Postgres runs but not its hub), or down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stack {
    Up,
    Half,
    Down,
}

pub fn stack_state(setup: &Setup) -> Stack {
    let out = setup
        .stack()
        .args(["status", "--slot", &setup.slot.to_string()])
        .output();
    let text = match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).into_owned(),
        Err(_) => return Stack::Down,
    };
    if text.contains("hub: up") {
        Stack::Up
    } else if text.contains("postgres: up") {
        Stack::Half
    } else {
        Stack::Down
    }
}

/// Whether the slot's stack is up.
pub fn stack_up(setup: &Setup) -> bool {
    stack_state(setup) == Stack::Up
}

/// The land the stack was started on, by the slot's `land` file.
fn stack_land(setup: &Setup) -> Option<PathBuf> {
    std::fs::read_to_string(setup.slot_dir().join("land"))
        .ok()
        .map(|s| PathBuf::from(s.trim()))
}

/// The hash the stack's land was when it started (kept by the editor beside the slot's files).
fn stack_hash_file(setup: &Setup) -> PathBuf {
    setup.scratch().join(format!("stack-{}.hash", setup.slot))
}

/// The built land's hash, as `landhash` reads it: the FNV-1a 64 of the manifest's bytes.
pub fn land_hash(land: &Path) -> Option<u64> {
    let bytes = std::fs::read(land.join("land.gmlm")).ok()?;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    Some(h)
}

/// The stack started on the built land (stopped first if it runs another build of it).
pub fn play_start(setup: &Setup, jobs: &Jobs) -> Result<()> {
    if !setup.land().join("land.gmlm").is_file() {
        bail!("no built land: press Build first");
    }
    link_lands(setup)?;
    let have = land_hash(&setup.land());
    let was = std::fs::read_to_string(stack_hash_file(setup))
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok());
    match stack_state(setup) {
        Stack::Up => {
            if was == have && stack_land(setup).is_some_and(|l| l == setup.lands().join("town")) {
                append(jobs, "the stack is up on this land already");
                return Ok(());
            }
            append(jobs, "the stack runs another land: stopping it");
            play_stop(setup, jobs)?;
        }
        Stack::Half => {
            // The hub or the zones are gone but the slot's Postgres still runs (the editor was
            // ended while its stack was up): stopped whole, then started anew.
            append(
                jobs,
                "a half stack was found on the slot (its database up, its hub down): stopping it before the start",
            );
            play_stop(setup, jobs)?;
        }
        Stack::Down => {}
    }
    let fresh = !setup.slot_dir().join("pg").is_dir();
    let mut c = setup.stack();
    c.args([
        "start",
        "--slot",
        &setup.slot.to_string(),
        "--journey",
        "--land",
    ])
    .arg(setup.lands().join("town"))
    .args(["--people", "0"]);
    if fresh {
        c.arg("--fresh");
    }
    if run(jobs, c)? != 0 {
        bail!("the stack did not start");
    }
    if let Some(h) = have {
        std::fs::create_dir_all(setup.scratch())?;
        std::fs::write(stack_hash_file(setup), h.to_string())?;
    }
    settings_for_play(setup)?;
    Ok(())
}

pub fn play_stop(setup: &Setup, jobs: &Jobs) -> Result<()> {
    let mut c = setup.stack();
    c.args(["stop", "--slot", &setup.slot.to_string()]);
    run(jobs, c)?;
    Ok(())
}

/// The client's settings file of the slot: the stack wrote its hub lines; the editor adds
/// `mute` (unless sound was asked) and keeps whatever the player set.
fn settings_for_play(setup: &Setup) -> Result<PathBuf> {
    let path = setup.slot_dir().join("settings.toml");
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut lines: Vec<String> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("mute"))
        .map(str::to_string)
        .collect();
    lines.push(format!("mute = {}", !setup.sound));
    std::fs::write(&path, lines.join("\n") + "\n")?;
    Ok(path)
}

/// A value of the slot's client settings file (`character`, `email`), as the client wrote it.
fn setting(setup: &Setup, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(setup.slot_dir().join("settings.toml")).ok()?;
    let line = text.lines().find(|l| {
        l.trim_start()
            .strip_prefix(key)
            .is_some_and(|r| r.trim_start().starts_with('='))
    })?;
    let v = line.split_once('=')?.1.trim().trim_matches('"').to_string();
    (!v.is_empty()).then_some(v)
}

/// The character the slot's client last played, from its settings file.
pub fn character(setup: &Setup) -> Option<String> {
    setting(setup, "character")
}

/// The editor's own character on the slot's hub: what Play places and signs in.
pub const CHARACTER: &str = "Editor";

/// The editor's own account on the slot's hub: its address and a password the editor drew,
/// kept in `editor-account` in the slot's directory (mode 600, beside the stack's own
/// secrets), made at the first need. Never shown on the page, in a log or in a terminal.
pub fn editor_account(setup: &Setup) -> Result<(String, String)> {
    let path = setup.slot_dir().join("editor-account");
    if let Ok(text) = std::fs::read_to_string(&path) {
        let mut lines = text.lines();
        if let (Some(e), Some(p)) = (lines.next(), lines.next())
            && !e.is_empty()
            && !p.is_empty()
        {
            return Ok((e.to_string(), p.to_string()));
        }
    }
    use std::io::Read;
    let mut b = [0u8; 18];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut b)?;
    let password: String = b.iter().map(|x| format!("{x:02x}")).collect();
    let email = format!("editor-{}@editor.local", setup.slot);
    std::fs::create_dir_all(setup.slot_dir())?;
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&path)
        .with_context(|| format!("writing {}", path.display()))?;
    writeln!(f, "{email}\n{password}")?;
    Ok((email, password))
}

/// The editor's account and its character made on the slot's hub, or signed in once when
/// they exist (gm-bot's `--register`, as the stack makes its people's accounts; the password
/// goes through the environment, not the command line). After a `--fresh` start of the stack
/// the account is made anew.
pub fn ensure_character(setup: &Setup, jobs: &Jobs) -> Result<()> {
    let (email, password) = editor_account(setup)?;
    let hub = setting(setup, "hub")
        .ok_or_else(|| anyhow!("no stack on slot {}: start it first", setup.slot))?;
    let mut c = Command::new(setup.bin("gm-bot"));
    c.current_dir(&setup.root)
        .env("GM_BOT_PASSWORD", &password)
        .args(["--hub", &hub, "--hub-cert"])
        .arg(setup.slot_dir().join("hub.der"))
        .args(["--maps-dir"])
        .arg(setup.root.join("assets/maps/built"))
        .arg("--content")
        .arg(setup.root.join("assets/content"))
        .args(["--user", &email, "--register", "--character", CHARACTER])
        .args([
            "--body", "soldier", "--mode", "action", "--zone", "", "--land",
        ])
        .arg(setup.lands().join("town"))
        .args(["--secs", "0"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let o = c.output().context("starting gm-bot")?;
    if !o.status.success() {
        bail!(
            "the editor's character {CHARACTER} could not be made or signed in on the slot's hub: {}",
            plain(&String::from_utf8_lossy(&o.stderr))
                .lines()
                .last()
                .unwrap_or("")
        );
    }
    append(
        jobs,
        &format!("the editor's character {CHARACTER} ({email}) is ready on the slot"),
    );
    Ok(())
}

/// The editor's character set down at a place of the land. The hub places only a character
/// that is out of the game, and holds one whose client was ended without a logout for up to
/// about a minute: the placing is tried again every three seconds for that long, with a word
/// in the log while it waits.
pub fn play_place(setup: &Setup, jobs: &Jobs, at: [f64; 3], yaw: f64) -> Result<()> {
    let name = CHARACTER;
    let mut tries = 0;
    loop {
        let mut c = setup.stack();
        c.args(["place", "--slot", &setup.slot.to_string(), "--", name])
            .arg(format!("{:.1},{:.1},{:.1}", at[0], at[1], at[2]))
            .arg(format!("{yaw:.1}"));
        if run(jobs, c)? == 0 {
            return Ok(());
        }
        tries += 1;
        if tries >= 24 {
            bail!(
                "{name} was not placed in a minute: the hub still holds it as playing (is a client of it open somewhere?)"
            );
        }
        if tries == 1 {
            append(
                jobs,
                "the hub still holds the character as playing (a client just closed lets go after up to a minute): waiting for it",
            );
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}

/// The zone's log on the slot (the journey's land zone is `town`, as land-stack.sh names it).
fn zone_log(setup: &Setup) -> PathBuf {
    setup.slot_dir().join("log/town.log")
}

/// How long the zone's log is now: arrivals after this mark are this Play's.
pub fn zone_log_len(setup: &Setup) -> u64 {
    std::fs::metadata(zone_log(setup))
        .map(|m| m.len())
        .unwrap_or(0)
}

/// A field of the zone's arrival line (`at=94512.0,108480.0,9000.0`, `left="94736.0,..."`,
/// `how="rest"`), its quotes off.
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let k = format!(" {key}=");
    let rest = &line[line.find(&k)? + k.len()..];
    Some(if let Some(q) = rest.strip_prefix('"') {
        q.split('"').next().unwrap_or("")
    } else {
        rest.split_whitespace().next().unwrap_or("")
    })
}

/// Where the game set the character down, read from the zone's own log (P1): the zone logs
/// every arrival on land with the place it left (`left`, the spot Play placed it at), the
/// place it stands (`at`) and how it chose it (`left`: as it was; `rest`: the nearest rest
/// place, since a body cannot stand there; `first`, `door`, `no place`, `spawn`). Waited for
/// up to a minute after the client opened; the words go into the job's log as `ARRIVAL:`,
/// which the page shows as the result.
pub fn report_arrival(setup: &Setup, jobs: &Jobs, mark: u64, spot: [f64; 2]) {
    let path = zone_log(setup);
    let want = format!("{:.1},{:.1},", spot[0], spot[1]);
    let t0 = Instant::now();
    while t0.elapsed() < std::time::Duration::from_secs(60) {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let new = &bytes[(mark as usize).min(bytes.len())..];
        let text = String::from_utf8_lossy(new);
        let Some(line) = text
            .lines()
            .map(plain)
            .filter(|l| l.contains("an arrival on land"))
            .find(|l| field(l, "left").is_some_and(|v| v.starts_with(&want)))
        else {
            continue;
        };
        let at: Vec<f64> = field(&line, "at")
            .unwrap_or("")
            .split(',')
            .filter_map(|s| s.parse().ok())
            .collect();
        let how = field(&line, "how").unwrap_or("?");
        let words = match at.as_slice() {
            [ax, ay, ..] => {
                let d = ((ax - spot[0]).powi(2) + (ay - spot[1]).powi(2)).sqrt() / 32.0;
                if how == "left" || d < 1.5 {
                    format!(
                        "ARRIVAL: you stand where you pointed ({:.1}, {:.1} m).",
                        spot[0] / 32.0,
                        spot[1] / 32.0
                    )
                } else {
                    format!(
                        "ARRIVAL: the game set you down at {:.1}, {:.1} m, {d:.0} m from the spot you pointed at ({:.1}, {:.1} m): a body cannot stand there (among crops, in the water, in a wall, on a thing), so the zone put you {}.",
                        ax / 32.0,
                        ay / 32.0,
                        spot[0] / 32.0,
                        spot[1] / 32.0,
                        match how {
                            "rest" => "at the nearest rest place",
                            "first" => "where a newcomer arrives",
                            "door" => "at the door you came from",
                            _ => "where it puts a body with no place",
                        }
                    )
                }
            }
            _ => format!("ARRIVAL: the zone's log says: {line}"),
        };
        append(jobs, &words);
        return;
    }
    append(
        jobs,
        &format!(
            "ARRIVAL: the zone has not said in a minute where it set you down (is the client signed in? its zone's log is {})",
            path.display()
        ),
    );
}

/// The client the editor opened, ended: asked to end first (SIGINT, so that it logs out and
/// the hub lets the character go at once), ended outright after five seconds.
pub fn close_client(mut child: std::process::Child) {
    let _ = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status();
    for _ in 0..50 {
        if let Ok(Some(_)) = child.try_wait() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// The client opened on the slot's stack: a window on the display the editor was told, or
/// its own. The child, so that the editor knows while it runs.
pub fn play_client(setup: &Setup, jobs: &Jobs) -> Result<std::process::Child> {
    let settings = setup.slot_dir().join("settings.toml");
    if !settings.is_file() {
        bail!("no stack on slot {}: start it first", setup.slot);
    }
    let mut c = Command::new(setup.bin("gm-client"));
    c.current_dir(&setup.root)
        .arg("--settings")
        .arg(&settings)
        .args(["--size", "1920x1080", "--lands-dir"])
        .arg(setup.lands());
    // Signed in straight away as the editor's own account and character (the client's own
    // --user/--password/--character; the password is a throwaway of this slot's stack).
    let (email, password) = editor_account(setup)?;
    let hub = setting(setup, "hub").unwrap_or_default();
    c.args(["--hub", &hub, "--hub-cert"])
        .arg(setup.slot_dir().join("hub.der"))
        .args([
            "--user",
            &email,
            "--password",
            &password,
            "--character",
            CHARACTER,
        ]);
    append(
        jobs,
        &format!("the client signs in as {email}, character {CHARACTER}"),
    );
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(d) = &setup.display {
        c.env("DISPLAY", d);
    }
    let child = c.spawn().context("starting gm-client")?;
    append(
        jobs,
        &format!(
            "gm-client started (pid {}) on {}{}",
            child.id(),
            setup.display.as_deref().unwrap_or("this display"),
            if setup.sound {
                ", with sound"
            } else {
                ", muted"
            }
        ),
    );
    Ok(child)
}
