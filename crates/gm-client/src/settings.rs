//! What the client remembers between runs (CLIENT.md 8): where the hub is, the last email,
//! how the mouse behaves. One small file of `key = value` lines (the flat part of TOML,
//! read and written here: a parser library would cost the browser build more than the
//! screens do); in a browser, one `localStorage` entry. Never a password, never a session.

/// Degrees per mouse count: Quake's `sensitivity 3` times `m_yaw 0.022`.
pub const DEFAULT_SENSITIVITY: f32 = 0.066;
/// What the settings screen's slider spans.
pub const SENSITIVITY_RANGE: (f32, f32) = (0.01, 0.20);
/// The music's volume to begin with (MUSIC.md 10.2): modest, under the game's own.
pub const DEFAULT_MUSIC: u8 = 70;

/// The sound's volume to begin with (SOUND.md 3.2).
pub const DEFAULT_VOLUME: u8 = 70;

/// A pad's look speed and dead zone to begin with (MODES.md 18; `pad::LOOK_STEP`,
/// `pad::DEAD_ZONE`, which a test holds these to).
pub const PAD_LOOK: u8 = 5;
pub const PAD_DEAD_ZONE: u8 = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The hub's address (`host:port`) and the file its certificate is in; the desktop only.
    pub hub: String,
    pub hub_cert: String,
    /// The email of the last successful login, and the character played last.
    pub email: String,
    pub character: String,
    pub sensitivity: f32,
    /// Pushing the mouse forward looks down.
    pub invert: bool,
    pub fullscreen: bool,
    /// The scale HUD and screens are drawn at: 1 to 4, or 0 for what the window's size
    /// gives (CLIENT.md 3).
    pub ui_scale: u8,
    /// The world's detail (CONTENT.md 15.2): 0 for what the device gives, 1 low (tiles
    /// at 256 a side), 2 high (512 where the device is not a phone).
    pub world_detail: u8,
    /// Sound (SOUND.md 3.2): 0 to 100, and whether it is off altogether.
    pub volume: u8,
    pub mute: bool,
    /// The music's own volume, 0 to 100 (MUSIC.md 10.2), and the "no music" box.
    pub music: u8,
    pub no_music: bool,
    /// The camera's jolt for heavy blows given and taken (FEEL.md 3.6): on, unless turned off.
    pub jolt: bool,
    /// The Classic style: one click on an enemy has the character go on striking it (MODES.md
    /// 5.7). Off, unless turned on: every click is a blow.
    pub keep_striking: bool,
    /// The keyboard alone, for who has no mouse (MODES.md 13.1): the arrows turn the view
    /// and 1 and 2 are the mouse's buttons. Off, unless turned on.
    pub keyboard_only: bool,
    /// The lock (MODES.md 16): Tab holds the view, and the body with it, on the enemy in
    /// front, and Tab lets it go. Off, unless turned on.
    pub target_lock: bool,
    /// The count (CLIENT.md 4.7): the damage dealt and the healing done by the own hand, in
    /// the fight and in the stay, on the HUD and said as each ends. Off, unless turned on.
    pub meter: bool,
    /// The weapon's homing upgrade (MODES.md 17), a switch of the player's own until a quest
    /// or a craft gives it: the first move's bolts follow whom they were let go at. Off,
    /// unless turned on.
    pub homing: bool,
    /// No friendly fire (MATRIX.md 26): the own blows, bolts, areas and harmful statuses do
    /// nothing to the own side. Off, unless turned on: a blow hurts whom it meets.
    pub spare: bool,
    /// A game pad's look (MODES.md 18): its speed, 1 to 10 (`pad::look_rate`); up and down
    /// the other way round; and how much of a stick's travel is rest, in hundredths (0 to
    /// 40). Kept whether or not a pad was ever plugged in.
    pub pad_look: u8,
    pub pad_invert: bool,
    pub pad_dead_zone: u8,
    /// Players whose chat lines are not shown (CLIENT.md 5), by name.
    pub ignored: Vec<String>,
    /// The lessons each character has had (CLIENT.md 4.10).
    pub taught: Taught,
    /// Lines with keys this build does not know (a newer build wrote them): kept as they
    /// stand and written back.
    pub unknown: Vec<String>,
    /// The file could not be read as settings: it is left alone, nothing is saved over it.
    pub read_only: bool,
}

/// How many characters' lessons are remembered: past it the one longest untaught goes.
const TAUGHT_CHARACTERS: usize = 30;

/// The lessons each character has had, by its name, whoever learned last at the end
/// (CLIENT.md 4.10): `Ana: look move; Brann: look`. (A name holds neither sign.)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Taught(Vec<(String, Vec<String>)>);

impl Taught {
    /// The marks `who` has had, the first had first.
    pub fn of(&self, who: &str) -> &[String] {
        self.0
            .iter()
            .find(|(name, _)| name == who)
            .map_or(&[], |(_, had)| had.as_slice())
    }

    pub fn had(&self, who: &str, lesson: &str) -> bool {
        self.0
            .iter()
            .any(|(name, had)| name == who && had.iter().any(|l| l == lesson))
    }

    pub fn learn(&mut self, who: &str, lesson: &str) {
        if self.had(who, lesson) {
            return;
        }
        let mut had = match self.0.iter().position(|(name, _)| name == who) {
            Some(i) => self.0.remove(i).1,
            None => Vec::new(),
        };
        had.push(lesson.to_string());
        self.0.push((who.to_string(), had));
        if self.0.len() > TAUGHT_CHARACTERS {
            self.0.remove(0);
        }
    }

    pub fn forget(&mut self, who: &str) {
        self.0.retain(|(name, _)| name != who);
    }

    fn parse(text: &str) -> Taught {
        let one = |part: &str| {
            let (who, had) = part.split_once(':')?;
            let had: Vec<String> = had.split_whitespace().map(str::to_string).collect();
            (!had.is_empty()).then(|| (who.trim().to_string(), had))
        };
        Taught(text.split(';').filter_map(one).collect())
    }

    fn to_text(&self) -> String {
        let one = |(who, had): &(String, Vec<String>)| format!("{who}: {}", had.join(" "));
        self.0.iter().map(one).collect::<Vec<_>>().join("; ")
    }
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            hub: String::new(),
            hub_cert: String::new(),
            email: String::new(),
            character: String::new(),
            sensitivity: DEFAULT_SENSITIVITY,
            invert: false,
            fullscreen: false,
            ui_scale: 0,
            world_detail: 0,
            volume: DEFAULT_VOLUME,
            mute: false,
            music: DEFAULT_MUSIC,
            no_music: false,
            jolt: true,
            keep_striking: false,
            keyboard_only: false,
            target_lock: false,
            meter: false,
            homing: false,
            spare: false,
            pad_look: PAD_LOOK,
            pad_invert: false,
            pad_dead_zone: PAD_DEAD_ZONE,
            ignored: Vec::new(),
            taught: Taught::default(),
            unknown: Vec::new(),
            read_only: false,
        }
    }
}

fn quoted(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A value as it is written after the `=`: a text in double quotes (`\\"` and `\\\\` for a
/// quote and a backslash inside), a text in single quotes as it stands, or a bare word;
/// then nothing, or a comment.
fn value(written: &str) -> Option<String> {
    let written = written.trim();
    let (text, rest) = if let Some(inner) = written.strip_prefix('"') {
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.char_indices();
        let end = loop {
            match chars.next()? {
                (_, '\\') => out.push(chars.next()?.1),
                (i, '"') => break i + 1,
                (_, c) => out.push(c),
            }
        };
        (out, &inner[end..])
    } else if let Some(inner) = written.strip_prefix('\'') {
        let end = inner.find('\'')?;
        (inner[..end].to_string(), &inner[end + 1..])
    } else {
        let end = written.find('#').unwrap_or(written.len());
        (written[..end].trim().to_string(), "")
    };
    let rest = rest.trim();
    (rest.is_empty() || rest.starts_with('#')).then_some(text)
}

impl Settings {
    /// Read settings; a line with a key this build does not know is kept as it stands (a
    /// newer build wrote it).
    pub fn parse(text: &str) -> Result<Settings, String> {
        let mut s = Settings::default();
        // (Some editors begin a file with a byte-order mark.)
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let bad = || format!("line {}: {line:?}", n + 1);
            let (key, written) = line.split_once('=').ok_or_else(bad)?;
            let key = key.trim();
            let text = value(written).ok_or_else(bad)?;
            let flag = || text.parse::<bool>().map_err(|_| bad());
            match key {
                "hub" => s.hub = text,
                "hub_cert" => s.hub_cert = text,
                "email" => s.email = text,
                "character" => s.character = text,
                "sensitivity" => {
                    let v: f32 = text.parse().map_err(|_| bad())?;
                    if !v.is_finite() {
                        return Err(bad());
                    }
                    s.sensitivity = v.clamp(SENSITIVITY_RANGE.0, SENSITIVITY_RANGE.1);
                }
                "invert" => s.invert = flag()?,
                // The camera is the character's mode's since MODES.md: an old file's
                // word is read and dropped.
                "third_person" => {
                    flag()?;
                }
                "fullscreen" => s.fullscreen = flag()?,
                "ui_scale" => s.ui_scale = text.parse::<u8>().map_err(|_| bad())?.min(4),
                "world_detail" => s.world_detail = text.parse::<u8>().map_err(|_| bad())?.min(2),
                "volume" => s.volume = text.parse::<u8>().map_err(|_| bad())?.min(100),
                "mute" => s.mute = flag()?,
                "music" => s.music = text.parse::<u8>().map_err(|_| bad())?.min(100),
                "no_music" => s.no_music = flag()?,
                "jolt" => s.jolt = flag()?,
                "keep_striking" => s.keep_striking = flag()?,
                "keyboard_only" => s.keyboard_only = flag()?,
                "target_lock" => s.target_lock = flag()?,
                "meter" => s.meter = flag()?,
                "homing" => s.homing = flag()?,
                "spare" => s.spare = flag()?,
                "pad_look" => s.pad_look = text.parse::<u8>().map_err(|_| bad())?.clamp(1, 10),
                "pad_invert" => s.pad_invert = flag()?,
                "pad_dead_zone" => s.pad_dead_zone = text.parse::<u8>().map_err(|_| bad())?.min(40),
                // Names hold no comma.
                "ignored" => {
                    s.ignored = text
                        .split(',')
                        .map(str::trim)
                        .filter(|n| !n.is_empty())
                        .map(str::to_string)
                        .collect()
                }
                "taught" => s.taught = Taught::parse(&text),
                _ => s.unknown.push(line.to_string()),
            }
        }
        Ok(s)
    }

    pub fn to_text(&self) -> String {
        let mut text = format!(
            "# gamengine client settings (docs/CLIENT.md 8)\n\
             hub = {}\nhub_cert = {}\nemail = {}\ncharacter = {}\nsensitivity = {}\n\
             invert = {}\nfullscreen = {}\nui_scale = {}\nworld_detail = {}\nvolume = {}\nmute = {}\n\
             music = {}\nno_music = {}\njolt = {}\nkeep_striking = {}\nkeyboard_only = {}\ntarget_lock = {}\n\
             meter = {}\nhoming = {}\nspare = {}\npad_look = {}\npad_invert = {}\npad_dead_zone = {}\n\
             ignored = {}\ntaught = {}\n",
            quoted(&self.hub),
            quoted(&self.hub_cert),
            quoted(&self.email),
            quoted(&self.character),
            self.sensitivity,
            self.invert,
            self.fullscreen,
            self.ui_scale,
            self.world_detail,
            self.volume,
            self.mute,
            self.music,
            self.no_music,
            self.jolt,
            self.keep_striking,
            self.keyboard_only,
            self.target_lock,
            self.meter,
            self.homing,
            self.spare,
            self.pad_look,
            self.pad_invert,
            self.pad_dead_zone,
            quoted(&self.ignored.join(",")),
            quoted(&self.taught.to_text())
        );
        for line in &self.unknown {
            text.push_str(line);
            text.push('\n');
        }
        text
    }
}

/// The PS4's folder that lasts (docs/PS4.md 9): the settings, the run's log, the model cache and
/// Mesa's shader cache are kept under it; the game's own files are read where the program is.
#[cfg(target_vendor = "sony")]
pub const CONSOLE_HOME: &str = "/data/gamengine";

#[cfg(not(target_arch = "wasm32"))]
mod place {
    use std::path::{Path, PathBuf};

    use super::Settings;

    /// On the PS4 `/data/gamengine/settings.toml` (`CONSOLE_HOME`: the console starts a program
    /// with no environment).
    #[cfg(target_vendor = "sony")]
    pub fn default_path() -> Option<PathBuf> {
        Some(PathBuf::from(super::CONSOLE_HOME).join("settings.toml"))
    }

    /// `$XDG_CONFIG_HOME/gamengine/settings.toml`, `~/.config/...`, `%APPDATA%\...`.
    #[cfg(not(target_vendor = "sony"))]
    pub fn default_path() -> Option<PathBuf> {
        let dir = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
        Some(dir.join("gamengine").join("settings.toml"))
    }

    /// What a build ships beside its program (`client.toml`, the same format): where its
    /// hub is and the file its certificate is in (looked for beside `client.toml` when the
    /// path is relative). Used where neither the command line nor the person's own
    /// settings name a hub, and never written into them.
    pub fn site_hub(root: &Path) -> Option<(String, PathBuf)> {
        let text = std::fs::read_to_string(root.join("client.toml")).ok()?;
        match Settings::parse(&text) {
            Ok(site) if !site.hub.is_empty() => {
                let cert = PathBuf::from(&site.hub_cert);
                let cert = if cert.is_relative() {
                    root.join(cert)
                } else {
                    cert
                };
                Some((site.hub, cert))
            }
            Ok(_) => None,
            Err(e) => {
                log::warn!("{}: {e}", root.join("client.toml").display());
                None
            }
        }
    }

    impl Settings {
        /// The settings in `path`: the defaults when there is no such file, and the
        /// defaults marked `read_only` when the file is not settings.
        pub fn load(path: &Path) -> Settings {
            match std::fs::read_to_string(path) {
                Ok(text) => Settings::parse(&text).unwrap_or_else(|e| {
                    log::warn!(
                        "{} is not a settings file ({e}); using the defaults and leaving it alone",
                        path.display()
                    );
                    Settings {
                        read_only: true,
                        ..Settings::default()
                    }
                }),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Settings::default(),
                Err(e) => {
                    log::warn!("reading {}: {e}; using the defaults", path.display());
                    Settings {
                        read_only: true,
                        ..Settings::default()
                    }
                }
            }
        }

        /// Written beside itself and renamed: a crash leaves the old file or the new one.
        pub fn save(&self, path: &Path) {
            if self.read_only {
                return;
            }
            let write = || -> std::io::Result<()> {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                // (A name of this process's own: two clients may be saving at once. The
                // one that saves last is the one whose settings stay.)
                let partial = path.with_extension(format!("part{}", std::process::id()));
                std::fs::write(&partial, self.to_text())?;
                std::fs::rename(&partial, path)
            };
            if let Err(e) = write() {
                log::warn!("saving {}: {e}", path.display());
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use place::{default_path, site_hub};

#[cfg(target_arch = "wasm32")]
mod place {
    use super::Settings;

    const KEY: &str = "gamengine.settings";

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    impl Settings {
        /// The page's stored settings; the defaults when there are none or the browser
        /// keeps no storage for this page.
        pub fn load() -> Settings {
            storage()
                .and_then(|s| s.get_item(KEY).ok()?)
                .and_then(|text| Settings::parse(&text).ok())
                .unwrap_or_default()
        }

        pub fn save(&self) {
            if let Some(s) = storage() {
                let _ = s.set_item(KEY, &self.to_text());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_survive_a_round_trip() {
        let s = Settings {
            hub: "127.0.0.1:4400".into(),
            hub_cert: "C:\\Users\\a \"b\"\\hub.der".into(),
            email: "someone@example.com".into(),
            character: "Željko".into(),
            sensitivity: 0.09,
            invert: true,
            volume: 35,
            mute: true,
            music: 40,
            no_music: true,
            jolt: false,
            keep_striking: true,
            keyboard_only: true,
            target_lock: true,
            meter: true,
            homing: true,
            spare: true,
            pad_look: 8,
            pad_invert: true,
            pad_dead_zone: 20,
            fullscreen: false,
            ui_scale: 3,
            world_detail: 2,
            ignored: vec!["Mallory".into(), "Ana-Marija".into()],
            taught: Taught::parse("Željko O'Neil: look move; Ana Marija: look"),
            unknown: vec!["chorus = 0.5".into()],
            read_only: false,
        };
        assert_eq!(Settings::parse(&s.to_text()).unwrap(), s);
        assert_eq!(Settings::parse("").unwrap(), Settings::default());
    }

    /// FEEL.md 3.6, CLIENT.md 8: the camera's jolt is on to begin with and kept when it is
    /// turned off, natively in the file and in a browser's store, which holds this same text
    /// (`place::save`: `localStorage`, `gamengine.settings`); a file of before it reads as on.
    #[test]
    fn the_camera_s_jolt_is_on_and_kept_off_when_turned_off() {
        assert!(Settings::default().jolt);
        assert!(
            Settings::parse("volume = 40\n").unwrap().jolt,
            "a file of before it"
        );
        let off = Settings {
            jolt: false,
            ..Settings::default()
        };
        let stored = off.to_text();
        assert!(stored.contains("jolt = false\n"), "{stored}");
        assert_eq!(
            Settings::parse(&stored).unwrap(),
            off,
            "the browser's store"
        );
        assert!(Settings::parse("jolt = sometimes").is_err());
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir = std::env::temp_dir().join(format!("gm-jolt-{}", std::process::id()));
            let path = dir.join("settings.toml");
            off.save(&path);
            assert!(!Settings::load(&path).jolt, "the file");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    /// MODES.md 5.7: every click is a blow for everybody who has not said otherwise, and for
    /// a file of before the switch; what was switched on stays on.
    #[test]
    fn the_striking_goes_on_by_itself_only_for_who_switched_it_on() {
        assert!(!Settings::default().keep_striking);
        assert!(!Settings::parse("jolt = true\n").unwrap().keep_striking);
        let on = Settings {
            keep_striking: true,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&on.to_text()).unwrap(), on);
    }

    /// The keyboard alone is for who asked for it (MODES.md 13.1): off in a new file and in
    /// a file of before the switch; what was switched on stays on.
    #[test]
    fn the_keyboard_is_alone_only_for_who_switched_it_on() {
        assert!(!Settings::default().keyboard_only);
        assert!(!Settings::parse("jolt = true\n").unwrap().keyboard_only);
        let on = Settings {
            keyboard_only: true,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&on.to_text()).unwrap(), on);
    }

    /// No friendly fire (MATRIX.md 26) is for who asked for it: off in a new file and in a
    /// file of before the switch; what was switched on stays on.
    #[test]
    fn the_own_side_is_spared_only_by_who_switched_it_on() {
        assert!(!Settings::default().spare);
        assert!(!Settings::parse("jolt = true\n").unwrap().spare);
        let on = Settings {
            spare: true,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&on.to_text()).unwrap(), on);
    }

    /// The homing upgrade's switch (MODES.md 17) is off in a new file and in a file of
    /// before it; what was switched on stays on.
    #[test]
    fn homing_is_only_for_who_switched_it_on() {
        assert!(!Settings::default().homing);
        assert!(!Settings::parse("jolt = true\n").unwrap().homing);
        let on = Settings {
            homing: true,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&on.to_text()).unwrap(), on);
    }

    /// The count is for who asked for it (CLIENT.md 4.7): off in a new file and in a file of
    /// before the switch; what was switched on stays on.
    #[test]
    fn the_count_is_only_for_who_switched_it_on() {
        assert!(!Settings::default().meter);
        assert!(!Settings::parse("jolt = true\n").unwrap().meter);
        let on = Settings {
            meter: true,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&on.to_text()).unwrap(), on);
    }

    /// The lock is for who asked for it (MODES.md 16): off in a new file and in a file of
    /// before the switch; what was switched on stays on.
    #[test]
    fn the_lock_is_only_for_who_switched_it_on() {
        assert!(!Settings::default().target_lock);
        assert!(!Settings::parse("jolt = true\n").unwrap().target_lock);
        let on = Settings {
            target_lock: true,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&on.to_text()).unwrap(), on);
    }

    /// A pad's settings (MODES.md 18): the look at its middle step, not inverted, a dead zone
    /// of twelve hundredths, in a new file and in a file of before them; what was set stays,
    /// and what is out of range is brought into it.
    #[test]
    fn a_pad_s_settings_begin_at_the_middle_and_are_kept() {
        for s in [
            Settings::default(),
            Settings::parse("jolt = true\n").unwrap(),
        ] {
            assert_eq!((s.pad_look, s.pad_invert, s.pad_dead_zone), (5, false, 12));
        }
        let set = Settings {
            pad_look: 9,
            pad_invert: true,
            pad_dead_zone: 3,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&set.to_text()).unwrap(), set);
        let wild = Settings::parse("pad_look = 0\npad_dead_zone = 90\n").unwrap();
        assert_eq!((wild.pad_look, wild.pad_dead_zone), (1, 40));
        assert!(Settings::parse("pad_invert = maybe").is_err());
        assert!(Settings::parse("pad_look = fast").is_err());
        #[cfg(not(target_arch = "wasm32"))]
        {
            assert_eq!(PAD_LOOK, crate::pad::LOOK_STEP);
            assert_eq!(f32::from(PAD_DEAD_ZONE) / 100.0, crate::pad::DEAD_ZONE);
        }
    }

    #[test]
    fn the_lessons_are_each_character_s_own_and_the_oldest_is_forgotten() {
        let mut t = Taught::default();
        t.learn("Ana", "look");
        t.learn("Ana", "look");
        t.learn("Brann", "look");
        t.learn("Ana", "move");
        assert_eq!(t.to_text(), "Brann: look; Ana: look move");
        assert_eq!(Taught::parse(&t.to_text()), t);
        assert!(t.had("Ana", "move") && !t.had("Brann", "move"));
        assert!(!t.had("Vesna", "look"), "a new character has had none");
        t.forget("Ana");
        assert!(!t.had("Ana", "look") && t.had("Brann", "look"));
        for n in 0..TAUGHT_CHARACTERS {
            t.learn(&format!("Kin{n}"), "look");
        }
        assert!(!t.had("Brann", "look") && t.had("Kin0", "look"));
        // What a hand spoiled is no lesson of anybody's, and no reason to lose the file.
        assert_eq!(
            Taught::parse("; Ana ; Brann:  ; Vesna: look"),
            Taught::parse("Vesna: look")
        );
    }

    #[test]
    fn a_file_written_by_hand_is_read_as_it_was_meant() {
        // A byte-order mark, a comment after a value, single quotes, a bare word.
        let s = Settings::parse(
            "\u{feff}hub = \"play.example.com:4400\"   # the hub\n\
             hub_cert = 'C:\\Games\\hub.der'\nemail = someone@example.com\n\
             invert = true # upside down\nui_scale = 3\n",
        )
        .unwrap();
        assert_eq!(s.hub, "play.example.com:4400");
        assert_eq!(s.hub_cert, "C:\\Games\\hub.der");
        assert_eq!(s.email, "someone@example.com");
        assert!(s.invert);
        assert_eq!(s.ui_scale, 3);
        // A `#` inside quotes is the text's own.
        assert_eq!(
            Settings::parse("email = \"a#b@example.com\"")
                .unwrap()
                .email,
            "a#b@example.com"
        );
    }

    #[test]
    fn a_key_from_a_newer_build_is_kept_and_nonsense_is_refused() {
        let s =
            Settings::parse("# a comment\n\nchorus = 0.5\ninvert = true\nvolume = 250\n").unwrap();
        assert!(s.invert);
        assert_eq!(s.volume, 100, "a volume past the top is the top");
        assert_eq!((s.music, s.no_music), (70, false), "the music by default");
        // What this build does not know is written back as it stood.
        assert!(s.to_text().ends_with("chorus = 0.5\n"), "{}", s.to_text());
        assert!(Settings::parse("invert = yes").is_err());
        assert!(Settings::parse("email = \"a\"b\"").is_err());
        assert!(Settings::parse("email = \"unfinished").is_err());
        assert!(Settings::parse("sensitivity = fast").is_err());
        assert!(Settings::parse("sensitivity = NaN").is_err());
        assert!(Settings::parse("just a line").is_err());
        // Out of the slider's range: brought back into it.
        let s = Settings::parse("sensitivity = 40").unwrap();
        assert_eq!(s.sensitivity, SENSITIVITY_RANGE.1);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_build_names_its_hub() {
        let dir = std::env::temp_dir().join(format!("gm-site-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("client.toml"),
            "hub = \"203.0.113.7:4400\"\nhub_cert = \"hub-cert.der\"\n",
        )
        .unwrap();
        assert_eq!(
            site_hub(&dir),
            Some(("203.0.113.7:4400".to_string(), dir.join("hub-cert.der")))
        );
        // Nothing shipped, or a file that names no hub: nothing.
        assert_eq!(site_hub(&std::env::temp_dir().join("gm-site-none")), None);
        std::fs::write(dir.join("client.toml"), "invert = true\n").unwrap();
        assert_eq!(site_hub(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_file_that_is_not_settings_is_left_alone() {
        let dir = std::env::temp_dir().join(format!("gm-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.toml");
        assert_eq!(
            Settings::load(&path),
            Settings::default(),
            "no file: the defaults"
        );
        std::fs::write(&path, "this is somebody's notes\n").unwrap();
        let s = Settings::load(&path);
        assert!(s.read_only);
        s.save(&path);
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "this is somebody's notes\n"
        );
        // A good one is saved and read back.
        let good = dir.join("good.toml");
        let mut s = Settings::load(&good);
        s.email = "someone@example.com".into();
        s.save(&good);
        assert_eq!(Settings::load(&good).email, "someone@example.com");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
