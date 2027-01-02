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
            append(jobs, &String::from_utf8_lossy(&line));
        }
    }
    if !rest.is_empty() {
        append(jobs, &String::from_utf8_lossy(&rest));
    }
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

/// Whether the slot's stack is up.
pub fn stack_up(setup: &Setup) -> bool {
    let out = setup
        .stack()
        .args(["status", "--slot", &setup.slot.to_string()])
        .output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).contains("hub: up"),
        Err(_) => false,
    }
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
    if stack_up(setup) {
        if was == have && stack_land(setup).is_some_and(|l| l == setup.lands().join("town")) {
            append(jobs, "the stack is up on this land already");
            return Ok(());
        }
        append(jobs, "the stack runs another land: stopping it");
        play_stop(setup, jobs)?;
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

/// The character the slot's client last played, from its settings file.
pub fn character(setup: &Setup) -> Option<String> {
    let text = std::fs::read_to_string(setup.slot_dir().join("settings.toml")).ok()?;
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("character"))?;
    let v = line.split_once('=')?.1.trim().trim_matches('"').to_string();
    (!v.is_empty()).then_some(v)
}

/// The character set down at a place of the land (offline: the client must be closed).
pub fn play_place(setup: &Setup, jobs: &Jobs, at: [f64; 3], yaw: f64) -> Result<()> {
    let name = character(setup).ok_or_else(|| {
        anyhow!("no character yet: open the client once, make an account and a character, and leave it; then press Play again")
    })?;
    let mut c = setup.stack();
    c.args(["place", "--slot", &setup.slot.to_string(), "--", &name])
        .arg(format!("{:.1},{:.1},{:.1}", at[0], at[1], at[2]))
        .arg(format!("{yaw:.1}"));
    if run(jobs, c)? != 0 {
        bail!("{name} was not placed (is the client still open? it must be closed)");
    }
    Ok(())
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
        .arg(setup.lands())
        .stdin(Stdio::null())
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
