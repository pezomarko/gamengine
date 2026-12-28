#!/usr/bin/env python3
"""The takes' tray icon on his PC: shoot, press, look, shoot again (docs/BUILDING.md, "filmed takes").

  tray.py              the icon (one at a time)
  tray.py take N       the N-th row of blows.txt taken from here, its steps printed; no bench opened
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
OURS = ("tray.py", "taking.py", "idle.svg", "working.svg", "refused.svg", "where.json", "blows.txt",
        "last.txt", "tray.lock", "run.lock", "tray.log")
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


def rows(bench):
    try:
        text = (HERE / "blows.txt").read_text()
    except OSError as e:
        return [], [f"blows.txt cannot be read ({e.strerror})"]
    return taking.kinds(text, taking._known(bench))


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
        """Made anew each time: blows.txt may have changed."""
        menu = self.Gtk.Menu()

        def add(words, does=None):
            item = self.Gtk.MenuItem.new_with_label(words)
            item.set_sensitive(does is not None)
            if does:
                item.connect("activate", lambda _: does())
            menu.append(item)

        def line():
            menu.append(self.Gtk.SeparatorMenuItem())

        add("Open the pose bench", self.open_bench)
        line()
        # No grey heading over the rows: a grey line reads as "this cannot be done". Each row says
        # the whole deed, and is grey only while a take is being made (the line above says so).
        good, wrong = rows(self.bench)
        if self.job:
            add(f"A take is being made: {self.busy_words()}")
        for row in good:
            add(f"Take the phone's newest clip as: {row[0]}", None if self.job else lambda row=row: self.take(row))
        for words in wrong:
            add(f"Not understood in blows.txt: {words}")
        add("Change this list of blows (blows.txt)", lambda: self.look_at(HERE / "blows.txt"))
        line()
        add("What the last take said", self.last)
        add("The takes folder", lambda: self.look_at(self.bench / "takes"))
        line()
        add("Quit" if not self.job else "Quit (the take that is being made is dropped)", self.quit)
        menu.show_all()
        return menu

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

    def take(self, row):
        if self.job:
            return
        self.job = taking.Taking(says=lambda step: self.GLib.idle_add(self.at_step, step))
        self.since = time.monotonic()
        self.at_step("Beginning")
        self.icon.set_from_file(str(HERE / "working.svg"))
        self.GLib.timeout_add(1000, self.tick)
        threading.Thread(target=self.work, args=(row,), daemon=True).start()

    def at_step(self, step):
        self.step = step
        self.tick()
        return False

    def tick(self):
        if self.job:
            self.icon.set_tooltip_text(self.busy_words())
        return bool(self.job)

    def work(self, row):
        """Beside the window's own thread."""
        try:
            names, line = self.job.whole(*row)
            self.GLib.idle_add(self.done, names, line)
        except taking.Refused as e:
            self.GLib.idle_add(self.refused, row[0], str(e))
        except Exception as e:  # whatever else: said, never a dead icon that looks busy
            self.GLib.idle_add(self.refused, row[0], f"The tray itself failed: {type(e).__name__}: {e}")

    def done(self, names, line):
        self.job = None
        self.icon.set_from_file(str(HERE / "idle.svg"))
        self.icon.set_tooltip_text(f"The last take: {names[-1]}")
        try:
            taking.open_bench(self.bench)
        except taking.Refused as e:
            line = f"{line} {e}"
        tell_done(names, line)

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


def tell_done(names, line):
    # (The bench reads the takes each time its list is opened: an open one needs no new start.)
    head = f"New take: {names[0]}" if len(names) == 1 else f"{len(names)} new takes: {'; '.join(names)}"
    notice(head, f"{line}\nIn the pose bench press “Filmed takes”: it is in the list.")


def take_by_hand(n):
    began = time.monotonic()
    job = taking.Taking(says=lambda step: print(f"{time.monotonic() - began:5.1f} s  {step}", flush=True))
    good, wrong = rows(job.bench)
    print(*wrong, sep="\n", end="\n" if wrong else "")
    if not 1 <= n <= len(good):
        sys.exit(f"blows.txt has {len(good)} good rows.")
    try:
        names, line = job.whole(*good[n - 1])
    except taking.Refused as e:
        notice(f"No take: {good[n - 1][0]}", str(e), True)
        sys.exit(f"{time.monotonic() - began:5.1f} s  No take: {e}")
    print(f"{time.monotonic() - began:5.1f} s  {'; '.join(names)}: {line}")
    tell_done(names, line)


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
        print(f"The icon, its start with the login and its files are gone. Left in {HERE}, not the tray's: {' '.join(left)}")
    else:
        HERE.rmdir()
        print("The icon, its start with the login and its folder are gone. The takes and the bench are as they were.")


if __name__ == "__main__":
    match sys.argv[1:]:
        case []:
            show()
        case ["take", n] if n.isdigit():
            take_by_hand(int(n))
        case ["--install"]:
            install()
        case ["--remove"]:
            remove()
        case _:
            sys.exit(__doc__)
