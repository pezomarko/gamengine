#!/usr/bin/env python3
"""The takes' tray icon on his PC: shoot, press, look, shoot again (docs/BUILDING.md, "filmed takes").

  tray.py              the icon (one at a time)
  tray.py take WEAPON SKILL [CLIP]    a take from here, its steps printed, no bench opened; CLIP: one
                       that lies on the dev box, instead of the phone's newest
  tray.py --install    starts with his login, and now; --remove undoes that and takes the files away

`take.sh tray-install` and `tray-remove` on the dev box call the last two. The icon is GTK 3's
StatusIcon: old, but it is what the panel's status tray there shows already, it needs no package,
and it has a tooltip, which the newer indicators have not.
"""

import sys

sys.dont_write_bytecode = True

import fcntl
import os
import signal
import subprocess
import threading
import time
import warnings
from pathlib import Path

import taking

HERE = Path(__file__).resolve().parent
START = Path.home() / ".config/autostart/gamengine-capture.desktop"
OURS = ("tray.py", "taking.py", "idle.svg", "working.svg", "refused.svg", "where.json", "skills.txt",
        "last.txt", "tray.lock", "run.lock", "tray.log")
MINE = "my-skills.txt"  # his own lines; no install and no removal touches them
ENTRY = f"""[Desktop Entry]
Type=Application
Name=Filmed takes
Comment=From the phone's newest clip to a take in the pose bench
Exec=/usr/bin/python3 "{HERE}/tray.py"
Icon={HERE}/idle.svg
Terminal=false
X-GNOME-Autostart-enabled=true
"""


def notice(head, body, bad=False):
    """On his screen; a refusal stays until he takes it away."""
    how = ["-u", "critical"] if bad else ["-t", "30000"]
    picture = HERE / ("refused.svg" if bad else "idle.svg")
    plain = body.replace("&", "&amp;").replace("<", "&lt;")
    try:
        subprocess.run(["notify-send", "-a", "Filmed takes", "-i", str(picture), *how, "--", head, plain],
                       timeout=5, check=False)
    except (OSError, subprocess.TimeoutExpired) as e:
        print(f"no notice could be shown: {e}", file=sys.stderr)


def skills(bench):
    """The menu's weapons and their skills, and what is wrong with his lines."""
    texts = []
    for name in ("skills.txt", MINE):
        try:
            texts.append((HERE / name).read_text())
        except FileNotFoundError:
            texts.append("")
        except (OSError, UnicodeDecodeError) as e:
            return [], [f"{name} cannot be read ({e})"]
    return taking.skills(*texts, taking._known(bench))


# The icon


def show():
    lock = open(HERE / "tray.lock", "a+")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        sys.exit("The tray icon is there already.")
    lock.truncate(0)
    lock.write(str(os.getpid()))
    lock.flush()
    warnings.simplefilter("ignore")
    import gi

    gi.require_version("Gtk", "3.0")
    from gi.repository import GLib, Gtk

    tray = Tray(Gtk, GLib)
    GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, signal.SIGTERM, tray.quit)
    GLib.timeout_add(3000, tray.say_where)
    Gtk.main()


class Tray:
    def __init__(self, Gtk, GLib):
        self.Gtk, self.GLib = Gtk, GLib
        self.job, self.step, self.since = None, "", 0.0
        self.menu = None
        self.bench = taking.Taking().bench
        self.icon = Gtk.StatusIcon.new_from_file(str(HERE / "idle.svg"))
        self.icon.set_title("Filmed takes")
        self.icon.set_tooltip_text("Filmed takes")
        self.icon.connect("activate", lambda icon: self.popup(0, Gtk.get_current_event_time()))
        self.icon.connect("popup-menu", lambda icon, button, at: self.popup(button, at))

    def say_where(self):
        print(f"the icon is in the panel: {self.icon.is_embedded()}", flush=True)
        return False

    def popup(self, button, at):
        self.menu = self.made_menu()
        self.menu.popup(None, None, self.Gtk.StatusIcon.position_menu, self.icon, button, at)

    def made_menu(self):
        """Made anew each time: his list may have changed. Nothing in it is grey but while a take is
        being made, and then its first lines say so: a grey line with no reason reads as broken."""
        top = self.Gtk.Menu()

        def add(words, does=None, menu=top, more="", under=None):
            item = self.Gtk.MenuItem.new_with_label(words)
            item.set_sensitive(does is not None or under is not None)
            if more:
                item.set_tooltip_text(more)
            if under is not None:
                item.set_submenu(under)
            elif does:
                item.connect("activate", lambda _: does())
            menu.append(item)

        def line(menu=top):
            menu.append(self.Gtk.SeparatorMenuItem())

        add("Open the pose bench", self.open_bench)
        line()
        weapons, wrong = skills(self.bench)
        if self.job:
            add(f"A take is being made: {self.busy_words()}")
            add("The weapons can be pressed again when it is done.")
        for _, name, has in weapons:
            under = None if self.job else self.Gtk.Menu()
            for k, s in enumerate(has if under is not None else []):
                if s.every and k and not has[k - 1].every:
                    line(under)
                add(skill_words(s), lambda s=s: self.take(s), under, what_it_does(s))
            add(name, under=under)
        if not weapons and not wrong:
            wrong = ["there is no list of skills: run take.sh tray-install on the dev box"]
        line()
        for words in wrong:
            add(f"Not understood: {words}", lambda: self.look_at(HERE / MINE))
        add(f"Change this list ({MINE})", lambda: self.look_at(HERE / MINE))
        add("What the last take said", self.last)
        add("The takes folder", lambda: self.look_at(self.bench / "takes"))
        line()
        add("Quit" if not self.job else "Quit (the take that is being made is dropped)", self.quit)
        top.show_all()
        return top

    def busy_words(self):
        return f"{self.step} ... {time.monotonic() - self.since:.0f} s"

    def open_bench(self):
        try:
            words = taking.open_bench(self.bench)
        except taking.Refused as e:
            return notice("The pose bench", str(e), True)
        if "already" in words:
            notice("The pose bench", words)

    def look_at(self, path):
        if not path.exists():
            return notice("Filmed takes", f"There is nothing yet at {path}.")
        none = subprocess.DEVNULL
        subprocess.Popen(["xdg-open", str(path)], stdin=none, stdout=none, stderr=none, start_new_session=True)

    def last(self):
        file = HERE / "last.txt"
        if not file.exists():
            return notice("Filmed takes", "No take was made from here yet.")
        G = self.Gtk
        window = G.Window(title="What the last take said")
        window.set_default_size(860, 380)
        text = G.TextView(editable=False, cursor_visible=False, wrap_mode=G.WrapMode.WORD, margin=12)
        text.get_buffer().set_text(file.read_text())
        frame = G.ScrolledWindow()
        frame.add(text)
        window.add(frame)
        window.show_all()

    def take(self, skill):
        if self.job:
            return
        self.job = taking.Taking(says=lambda step: self.GLib.idle_add(self.at_step, step))
        self.since = time.monotonic()
        self.at_step("Beginning")
        self.icon.set_from_file(str(HERE / "working.svg"))
        self.GLib.timeout_add(1000, self.tick)
        threading.Thread(target=self.work, args=(skill,), daemon=True).start()

    def at_step(self, step):
        self.step = step
        self.tick()
        return False

    def tick(self):
        if self.job:
            self.icon.set_tooltip_text(self.busy_words())
        return bool(self.job)

    def work(self, skill):
        """Beside the window's own thread."""
        try:
            self.GLib.idle_add(self.done, self.job.whole(skill))
        except taking.Refused as e:
            self.GLib.idle_add(self.refused, skill.key, str(e))
        except Exception as e:  # whatever else: said, never a dead icon that looks busy
            self.GLib.idle_add(self.refused, skill.key, f"The tray itself failed: {type(e).__name__}: {e}")

    def done(self, made):
        self.job = None
        self.icon.set_from_file(str(HERE / "idle.svg"))
        self.icon.set_tooltip_text(f"The last {'film' if made.film else 'take'}: {made.names[-1]}")
        if not made.film:  # (a film is nothing the bench can show)
            try:
                taking.open_bench(self.bench)
            except taking.Refused as e:
                made = made._replace(line=f"{made.line} {e}")
        tell_done(made)

    def refused(self, label, why):
        self.job = None
        self.icon.set_from_file(str(HERE / "refused.svg"))
        self.icon.set_tooltip_text(f"No take: {why}")
        notice(f"No take: {label}", why, True)

    def quit(self):
        if self.job:
            self.job.stop()
        self.Gtk.main_quit()
        return False


def skill_words(s):
    return f"{s.name} ({s.key})" + ("" if s.blow else ": film only")


def what_it_does(s):
    if s.blow:
        return f"The phone's newest clip becomes the take {s.key}, laid over the game's movement “{s.blow}”."
    return (
        f"The phone's newest clip is kept as the film {s.key}. The game plays this skill by the body's "
        "own clip, and only a weapon's path can be read from a film yet: no take is made."
    )


def tell_done(made):
    names = made.names
    if made.film:
        return notice(f"Kept as film: {names[0]}", made.line)
    # (The bench reads the takes each time its list is opened: an open one needs no new start.)
    head = f"New take: {names[0]}" if len(names) == 1 else f"{len(names)} new takes: {'; '.join(names)}"
    notice(head, f"{made.line}\nIn the pose bench press “Filmed takes”: it is in the list.")


def take_by_hand(weapon, skill, clip=None):
    began = time.monotonic()
    job = taking.Taking(says=lambda step: print(f"{time.monotonic() - began:5.1f} s  {step}", flush=True))
    weapons, wrong = skills(job.bench)
    print(*wrong, sep="\n", end="\n" if wrong else "")
    has = {s.key: s for _, _, its in weapons for s in its}
    if f"{weapon}_{skill}" not in has:
        sys.exit(f"The menu has no {weapon}_{skill}. It has: {' '.join(has)}")
    try:
        made = job.whole(has[f"{weapon}_{skill}"], clip)
    except taking.Refused as e:
        notice(f"No take: {weapon}_{skill}", str(e), True)
        sys.exit(f"{time.monotonic() - began:5.1f} s  No take: {e}")
    print(f"{time.monotonic() - began:5.1f} s  {'; '.join(made.names)}: {made.line}")
    tell_done(made)


# Put there and taken away


def running():
    """The icon's process, by its lock; None where there is none."""
    file = HERE / "tray.lock"
    return int(file.read_text()) if taking._held(file) else None


def stop():
    pid = running()
    if taking._held(HERE / "run.lock"):
        sys.exit("A take is being made there now: try again when its notice has come. The icon that runs was left as it is.")
    if not pid:
        return
    os.kill(pid, signal.SIGTERM)
    for _ in range(50):
        if not running():
            return
        time.sleep(0.1)
    sys.exit(f"The tray's icon (process {pid}) does not end.")


def desktop():
    """The environment of his running desktop, from its panel; None where nobody is logged in."""
    for name in ("xfce4-panel", "xfce4-session"):
        found = subprocess.run(["pgrep", "-u", str(os.getuid()), "-x", name], capture_output=True, text=True)
        for pid in found.stdout.split():
            try:
                words = Path(f"/proc/{pid}/environ").read_bytes().decode(errors="surrogateescape").split("\0")
            except OSError:
                continue
            env = dict(w.split("=", 1) for w in words if "=" in w)
            if env.get("DISPLAY"):
                return env
    return None


def install():
    stop()
    START.parent.mkdir(parents=True, exist_ok=True)
    START.write_text(ENTRY)
    env = desktop()
    if not env:
        print(f"In {HERE}. Nobody is logged in to the desktop there: the icon comes with the next login.")
        return
    with open(HERE / "tray.log", "w") as log:
        subprocess.Popen(["/usr/bin/python3", str(HERE / "tray.py")], env=env, cwd=HERE, stdin=subprocess.DEVNULL,
                         stdout=log, stderr=log, start_new_session=True)
    for _ in range(100):
        said = (HERE / "tray.log").read_text()
        if "in the panel: True" in said:
            print(f"The icon is in the panel (process {running()}) and starts with the login. Its folder: {HERE}")
            return
        if "in the panel: False" in said or (said and not running()):
            break
        time.sleep(0.1)
    sys.exit(f"The icon did not come into the panel. {HERE}/tray.log says: {said.strip()[-400:]}")


def remove():
    stop()
    START.unlink(missing_ok=True)
    for name in OURS:
        (HERE / name).unlink(missing_ok=True)
    clips = HERE / "clips"
    if clips.is_dir() and not any(clips.iterdir()):
        clips.rmdir()
    left = [p.name for p in HERE.iterdir()]
    if left:
        print(f"The icon, its start with the login and its files are gone. Left in {HERE}, for they are yours: {' '.join(left)}")
    else:
        HERE.rmdir()
        print("The icon, its start with the login and its folder are gone. The takes and the bench are as they were.")


if __name__ == "__main__":
    match sys.argv[1:]:
        case []:
            show()
        case ["take", weapon, skill, *clip] if len(clip) < 2:
            take_by_hand(weapon, skill, *clip)
        case ["--install"]:
            install()
        case ["--remove"]:
            remove()
        case _:
            sys.exit(__doc__)
