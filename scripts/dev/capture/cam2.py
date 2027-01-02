"""The second camera (an IP camera that sends its film over RTSP): does it answer, its film kept in
pieces while he films with the phone, and the piece of a clip found again. take.sh cam2 runs this on
the dev box, with Python's own library and ffmpeg alone; what the two films saw is compared in the
reader's image (sync.py).

THE LOGIN never leaves this process but by a pipe: ffmpeg gets the address as a list on its standard
input, so no process list shows it, and what ffmpeg says is cleaned before it goes anywhere.
"""
import calendar
import fcntl
import json
import os
import re
import select
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time
import tomllib
import urllib.parse
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HOME_OF = Path(os.environ.get("GM_CAPTURE_DIR", "/mnt/nvme/gm-build/campaign"))
KEPT = HOME_OF / "cam2"
LOGIN = Path(os.environ.get("GM_CAM2_LOGIN", Path.home() / ".config/gamengine/cam2.env"))
STREAM = "/cam/realmonitor?channel=1&subtype=0"  # Dahua's main stream
CAP = float(os.environ.get("GM_CAM2_GB", 6))  # of film kept, at most
PIECE = float(os.environ.get("GM_CAM2_PIECE", 120))  # seconds a piece
LEFT = 1e9 * float(os.environ.get("GM_CAM2_LEFT_GB", 5))  # bytes of the disk that stay free, whatever the cap allows
SILENT = 10  # seconds without a picture: the connection is dead, whatever it says
CLOCKS = 6.0  # seconds the phone's clock and this machine's may differ by, when nobody compared them
LATE = 0.8  # seconds a picture is under way from the camera to here, at most


class No(Exception):
    """A refusal, in words for the man who films."""


class WrongLogin(No):
    """Not to be tried again by itself: the camera locks itself after a few."""


def clock(t, day=False):
    return time.strftime("%-d %b %H:%M:%S" if day else "%H:%M:%S", time.localtime(t))


def long(s):
    return f"{s:.0f} s" if s < 100 else f"{s / 60:.0f} min" if s < 5400 else f"{s / 3600:.1f} h"


# The login and the way to the camera


class Login:
    def __init__(self):
        how = f"It is a file with three lines, HOST=, USER= and PASS=, that only you can read (chmod 600 {LOGIN})."
        if not LOGIN.is_file():
            raise No(f"There is no login for the second camera. It goes into {LOGIN}. {how}")
        if LOGIN.stat().st_mode & 0o077:
            raise No(f"Others on this machine can read the camera's login. Do this first: chmod 600 {LOGIN}")
        has = {}
        for line in LOGIN.read_text().splitlines():
            key, eq, value = line.strip().partition("=")
            if eq and not key.startswith("#"):
                value = value.strip()
                if len(value) > 1 and value[0] == value[-1] and value[0] in "\"'":
                    value = value[1:-1]
                has[key.removeprefix("export ").strip()] = value
        lacks = [k for k in ("HOST", "USER", "PASS") if not has.get(k)]
        if lacks:
            raise No(f"The camera's login has nothing for {' and '.join(lacks)} ({LOGIN}). {how}")
        if not re.fullmatch(r"[A-Za-z0-9.-]+(:\d{1,5})?", has["HOST"]):
            raise No(f"HOST in {LOGIN} is the camera's address alone, like 192.168.1.108.")
        self.host, _, port = has["HOST"].partition(":")
        self.port = int(port or 554)
        self.secrets = [has["PASS"], urllib.parse.quote(has["PASS"], safe=""), has["USER"]]
        who = ":".join(urllib.parse.quote(has[k], safe="") for k in ("USER", "PASS"))
        self.list = (
            "ffconcat version 1.0\n"
            f"file 'rtsp://{who}@{self.host}:{self.port}{has.get('STREAM', STREAM)}'\n"
            "option rtsp_transport tcp\noption timeout 6000000\n"
        ).encode()

    def clean(self, said):
        said = re.sub(r"rtsp://[^\s']*", "rtsp://(the camera)", said)
        for s in self.secrets[:2]:
            said = said.replace(s, "(the password)")
        return said


FROM = ["-f", "concat", "-safe", "0", "-protocol_whitelist", "pipe,file,rtsp,rtp,tcp,udp,crypto", "-i", "pipe:0"]


def asked(login, args, late):
    """A program that reads the camera -> its output; its failure in words."""
    try:
        p = subprocess.run(args, input=login.list, capture_output=True, timeout=late)
    except subprocess.TimeoutExpired:
        raise No(f"The camera at {login.host} took the connection and then sent nothing for {late} s.") from None
    if p.returncode:
        raise why_not(login, p.stderr.decode(errors="replace"))
    return p.stdout


def why_not(login, said):
    if re.search(r"\b401\b|Unauthorized|\b403\b|Forbidden", said):
        return WrongLogin(
            f"The camera refuses the login. Look at USER and PASS in {LOGIN}: they are the ones of its own web page. "
            "Do not try many times: such cameras lock themselves for a while after a few wrong ones."
        )
    if re.search(r"\b404\b|Not Found|\b45\d\b", said):
        return No(f"The camera answers and takes the login, but it has no stream under that name ({STREAM}).")
    last = [x for x in login.clean(said).splitlines() if x.strip()]
    return No(f"The camera at {login.host} answers, but its film cannot be read: {last[-1] if last else 'no reason given'}")


def way(login):
    """Refuses with the cause where the camera cannot be reached at all."""
    dev, through = "", False
    try:
        ip = socket.gethostbyname(login.host)
        said = subprocess.run(["ip", "-j", "route", "get", ip], capture_output=True, text=True, timeout=5)
        route = json.loads(said.stdout or "[{}]")[0]
        dev, through = route.get("dev", ""), "gateway" in route
    except (OSError, ValueError, subprocess.SubprocessError):
        pass
    if not dev:
        raise No(f"This machine knows no way to {login.host}: is the camera's network adapter plugged in, and is HOST right?")
    try:
        wire = Path(f"/sys/class/net/{dev}/carrier").read_text().strip() == "1"
    except OSError:  # (a device that is switched off says nothing)
        wire = False
    if not wire:
        raise No(f"No wire: the network adapter for the camera ({dev}) is there, but nothing is at its other end. Is the cable in at both ends, has the switch power?")
    try:
        socket.create_connection((login.host, login.port), 4).close()
    except ConnectionRefusedError:
        raise No(f"{login.host} is there, but it gives no film (port {login.port} is shut). Is it the camera's address? Is RTSP switched on in its settings?") from None
    except OSError:
        more = ""
        if through:
            more = " This machine looks for it through the house's router, not on the camera's own wire: the wire's adapter has no address of the camera's network."
        raise No(f"No answer from {login.host} ({dev}). Does the camera's light burn, does the switch give it power (PoE), is HOST its address?{more}") from None


def sends(login):
    """What the camera sends -> (words, has a sound)."""
    out = asked(login, ["ffprobe", "-v", "error", "-show_streams", "-of", "json", *FROM], 20)
    streams = json.loads(out).get("streams", [])
    film = next((s for s in streams if s["codec_type"] == "video"), None)
    if film is None:
        raise No("The camera answers, but there is no picture in what it sends.")
    sound = next((s for s in streams if s["codec_type"] == "audio"), None)
    return film, sound


def check():
    login = Login()
    way(login)
    film, sound = sends(login)
    KEPT.mkdir(parents=True, exist_ok=True)
    still, part = KEPT / "still.jpg", KEPT / "still.part.jpg"
    out = asked(
        login,
        ["ffmpeg", "-v", "error", "-y", *FROM, "-t", "4", "-map", "0:v:0", "-c", "copy", "-f", "framecrc", "pipe:1",
         "-map", "0:v:0", "-frames:v", "1", "-q:v", "2", str(part)], 30,
    ).decode()
    if not part.is_file():
        raise No("The camera answers, but no whole picture came in 4 s.")
    part.replace(still)
    times = [t for t, _ in packets(out.splitlines())]
    fps = (len(times) - 1) / (times[-1] - times[0]) if len(times) > 10 else 0
    codec = {"hevc": "H.265", "h264": "H.264"}.get(film["codec_name"], film["codec_name"])
    print(f"The second camera answers ({login.host}).")
    print(f"It sends {film['width']} by {film['height']}, {fps:.1f} pictures a second (counted here), {codec}, "
          + (f"with sound ({sound['codec_name']}, {int(sound['sample_rate']) // 1000} kHz)." if sound else "without sound: only the movement can put it in time with the phone."))
    if fps < 24:
        print(f"That is few for a blow: set it to 25 or 30 pictures a second on the camera's web page ({fps:.1f} now).")
    print(f"A still to look at: {still}. Are you in it from head to foot where you stand, and the raised weapon too?")


# The recorder


def packets(lines):
    """ffmpeg's framecrc -> (seconds, size) of each packet, as they come."""
    tb = 1.0
    for line in lines:
        if line.startswith("#tb 0:"):
            a, b = line.split(":")[1].split("/")
            tb = int(a) / int(b)
        elif not line.startswith("#") and line.count(",") >= 4:
            f = line.split(",")
            yield int(f[2]) * tb, int(f[4])


def pieces(run=""):
    return sorted(KEPT.glob(f"{run or '20*'}-[0-9][0-9][0-9][0-9].mkv"))


def run_of(piece):
    return piece.name[:-9]


def let_go(say):
    """The oldest pieces go while the film is over the cap or the disk is nearly full; the one that is
    being written never."""
    have = [(p, p.stat().st_size) for p in pieces()]
    total = sum(s for _, s in have)
    room = max((s for _, s in have), default=0)
    while len(have) > 1 and (total + 2 * room > CAP * 1e9 or shutil.disk_usage(KEPT).free < LEFT):
        old, size = have.pop(0)
        old.unlink()
        total -= size
        say(f"let go: {old.name} ({size / 1e6:.0f} MB), to stay under {CAP:g} GB")
        if not pieces(run_of(old)):
            (KEPT / f"{run_of(old)}.times").unlink(missing_ok=True)
    if len(have) <= 1 and shutil.disk_usage(KEPT).free < LEFT / 2:
        raise No("The disk is full: the recording stopped.")


class Recorder:
    """Runs by itself until it is stopped: one ffmpeg after another, a new one for each connection."""

    def __init__(self, login, lock):
        self.login, self.lock, self.child, self.ends, self.since = login, lock, None, False, None
        self.log = open(KEPT / "recorder.log", "a", buffering=1)

    def say(self, words):
        self.log.write(f"{clock(time.time(), True)} {self.login.clean(words)}\n")

    def stop(self, *_):
        self.ends = True

    def tell(self, since=None):
        """Tells the other commands who records, and since when there are pictures."""
        self.since = self.since or since
        self.lock.seek(0)
        self.lock.truncate()
        self.lock.write(json.dumps({"pid": os.getpid(), "since": self.since}))
        self.lock.flush()

    def connect(self):
        """One connection, to its end."""
        name = time.strftime("%Y%m%d-%H%M%S")
        out, into = os.pipe()
        # The film as it came, in pieces; and a line a packet, at once, by which its time here is known.
        args = ["ffmpeg", "-v", "error", "-y", *FROM,
                "-map", "0:v:0", "-map", "0:a:0?", "-c", "copy", "-f", "segment", "-segment_time", f"{PIECE:g}",
                "-segment_format", "matroska", "-segment_format_options", "cluster_time_limit=1000:flush_packets=1",
                str(KEPT / f"{name}-%04d.mkv"),
                "-map", "0:v:0", "-c", "copy", "-flush_packets", "1", "-f", "framecrc", f"pipe:{into}"]
        said = tempfile.TemporaryFile()  # (it has no name: what ffmpeg says may hold the address)
        self.child = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=said, pass_fds=[into])
        os.close(into)
        self.child.stdin.write(self.login.list)
        self.child.stdin.close()
        try:
            seen = self.listen(out, KEPT / f"{name}.times")
        finally:
            os.close(out)
            if self.child.poll() is None:
                self.child.send_signal(signal.SIGINT)
                try:
                    self.child.wait(8)
                except subprocess.TimeoutExpired:
                    self.child.kill()
                    self.child.wait()
        said.seek(0)
        words = said.read().decode(errors="replace")
        said.close()
        why = why_not(self.login, words)
        if isinstance(why, WrongLogin):
            raise why
        if not self.ends:
            self.say(f"the connection ended after {seen} pictures" + (f": {why}" if words.strip() else ""))
        return seen

    def listen(self, out, times):
        """Notes, a line a second: the film's second, and this machine's clock when that picture came
        (the one of that second that was least late). -> how many pictures came."""
        os.set_blocking(out, False)
        rest, tb, seen, last, looked = b"", [], 0, time.time(), 0.0
        note = best = end = None
        while not self.ends and time.time() - last < SILENT:
            if time.time() - looked > 2:
                let_go(self.say)
                looked = time.time()
            if not select.select([out], [], [], 0.3)[0]:
                continue
            got = os.read(out, 65536)
            now = time.time()
            if not got:
                break
            *lines, rest = (rest + got).split(b"\n")
            lines = [x.decode() for x in lines]
            tb += [x for x in lines if x.startswith("#tb")]
            for t, _ in packets(tb + lines):
                seen, last, end = seen + 1, now, (t, now)
                if note is None:
                    note = open(times, "a", buffering=1)
                    note.write(f"{t:.4f} {now:.3f}\n")
                    self.tell(now)
                if best and int(t) != int(best[0]):
                    note.write(f"{best[0]:.4f} {best[1]:.3f}\n")
                    best = None
                if best is None or now - t < best[1] - best[0]:
                    best = (t, now)
        if note:
            note.write(f"{end[0]:.4f} {end[1]:.3f}\n")
            note.close()
        return seen

    def run(self):
        signal.signal(signal.SIGTERM, self.stop)
        signal.signal(signal.SIGINT, self.stop)
        self.tell()
        self.say("started")
        wait = 0.5
        try:
            while not self.ends:
                wait = 0.5 if self.connect() else min(10, wait * 1.6)
                until = time.time() + wait
                while not self.ends and time.time() < until:
                    time.sleep(0.2)
            self.say("stopped")
        except No as no:
            self.say(f"ended: {no}")
            (KEPT / "ended.txt").write_text(f"{no}\n")


def times_of(run):
    """[(the film's second, this machine's clock)] of one connection."""
    try:
        rows = [line.split() for line in (KEPT / f"{run}.times").read_text().splitlines()]
    except OSError:
        return []
    return [(float(r[0]), float(r[1])) for r in rows if len(r) == 2]


def lag(times, a=0.0, b=1e18):
    """This machine's clock less the film's second, from `a` to `b` of this machine's time. A picture
    comes here a little late, and now and then much later: the least late ones count."""
    return min((w - t for t, w in times if a <= w <= b), default=min(w - t for t, w in times))


def kept_of(times):
    """From when to when a connection's film is, by this machine's clock."""
    return times[0][0] + lag(times[:60]), times[-1][0] + lag(times[-60:])


def runs():
    """{connection: its times}, the kept ones, the oldest first."""
    found = {}
    for p in pieces():
        if run_of(p) in found:
            continue
        times = times_of(run_of(p))
        if times and not p.name.endswith("-0000.mkv"):  # (its first pieces were let go)
            times = [x for x in times if x[0] >= begins_at(p)]
        found[run_of(p)] = times
    return {r: t for r, t in found.items() if t}


def begins_at(piece):
    return float(probe(piece, "-show_entries", "format=start_time")["format"].get("start_time") or 0)


def running():
    """{"pid", "since"} of the recorder that runs, or None. (It holds the lock as long as it lives.)"""
    try:
        with open(KEPT / "recorder.lock") as f:
            try:
                fcntl.flock(f, fcntl.LOCK_SH | fcntl.LOCK_NB)
                return None
            except BlockingIOError:
                return json.loads(f.read() or "{}")
    except (OSError, ValueError):
        return None


def missing(since, until):
    """The stretches from `since` to `until` that no connection kept, in this machine's time."""
    at, holes = since, []
    for first, last in map(kept_of, runs().values()):
        if last < since:
            continue
        if first - at > 1.5:
            holes.append((at, first))
        at = max(at, last)
    if until - at > 2.5:
        holes.append((at, until))
    return holes


def report(since, until):
    mine = [p for r, t in runs().items() if kept_of(t)[1] >= since for p in pieces(r)]
    size = sum(p.stat().st_size for p in mine) / 1e6
    holes = missing(since, until)
    lost = sum(b - a for a, b in holes)
    print(f"Kept: {long(until - since - lost)} of film in {len(mine)} pieces, {size:.0f} MB, in {KEPT}.")
    if holes:
        some = ", ".join(f"{clock(a)} to {clock(b)}" for a, b in holes[:6]) + (" and more" if len(holes) > 6 else "")
        print(f"MISSING, the camera did not answer then: {some} ({long(lost)} together). A clip you filmed in that time has no second film.")
    else:
        print("Nothing is missing in it.")
    try:
        gone = [x for x in (KEPT / "recorder.log").read_text().split(" started\n")[-1].splitlines() if "let go: " in x]
    except OSError:
        gone = []
    if gone:
        print(f"{len(gone)} of the oldest pieces were let go to stay under {CAP:g} GB.")


def record(what):
    if what == "start":
        on = running()
        if on:
            print(f"It is recording already, since {clock(on['since'] or time.time())}.")
            return
        login = Login()
        way(login)
        sends(login)
        KEPT.mkdir(parents=True, exist_ok=True)
        (KEPT / "ended.txt").unlink(missing_ok=True)
        none = subprocess.DEVNULL
        began = time.time()
        subprocess.Popen([sys.executable, "-B", __file__, "record", "run"], stdin=none, stdout=none, stderr=none, start_new_session=True)
        while time.time() - began < 20:
            time.sleep(0.3)
            if (running() or {}).get("since"):
                print(f"The second camera is being recorded since {clock(running()['since'])}, in {KEPT} (at most {CAP:g} GB, the oldest goes first).")
                print("Film with the phone now: half a second still, one clap in sight of both, then the blow.")
                return
        on = running()
        if on:
            os.kill(on["pid"], signal.SIGTERM)
        raise No(f"Not recording: no film came in 20 s.{ended()} What the recorder saw: {KEPT / 'recorder.log'}")
    elif what == "run":
        with open(KEPT / "recorder.lock", "a+") as lock:
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                return
            lock.truncate(0)
            Recorder(Login(), lock).run()
    elif what == "stop":
        on = running()
        if not on:
            raise No("It is not recording." + ended())
        now = time.time()
        os.kill(on["pid"], signal.SIGTERM)
        while running() and time.time() - now < 15:
            time.sleep(0.1)
        if running():
            raise No(f"The recorder does not stop (process {on['pid']}).")
        print(f"Stopped. It recorded from {clock(on['since'] or now)} to {clock(now)}.")
        report(on["since"] or now, now)
    else:
        raise No("take.sh cam2 record start, or: record stop")


def ended():
    try:
        return f" It ended by itself: {(KEPT / 'ended.txt').read_text().strip()}"
    except OSError:
        return ""


def status():
    on = running()
    if on:
        now = time.time()
        print(f"It is recording, since {clock(on['since'] or now, True)}.")
        report(on["since"] or now, now)
    else:
        print("It is not recording." + ended())
    kept = [kept_of(t) for t in runs().values()]
    size = sum(p.stat().st_size for p in pieces()) / 1e9
    if kept:
        print(f"In all {size:.1f} of at most {CAP:g} GB are kept, from {clock(kept[0][0], True)} on.")
    elif not on:
        print("No film of the second camera is kept.")


# The piece of a clip


def probe(path, *what):
    out = subprocess.run(["ffprobe", "-v", "error", *what, "-of", "json", str(path)], capture_output=True, text=True)
    if out.returncode:
        raise No(f"This file is no video I can read: {path}")
    return json.loads(out.stdout)


def film_packets(path):
    """[(second, size, a whole picture)] of a film's pictures, and the second the file begins at."""
    got = probe(path, "-select_streams", "v:0", "-show_entries", "packet=pts_time,size,flags:format=start_time")
    rows = [(float(p["pts_time"]), int(p["size"]), "K" in p["flags"]) for p in got["packets"] if "pts_time" in p]
    return rows, float(got["format"].get("start_time") or 0)


FINE = ["-enc_time_base", "1:90000"]  # (else ffmpeg rounds a picture's time to whole pictures)


def ffmpeg(*args, quick=True):
    """`quick`: decoded on the graphics chip where there is one."""
    ways = [["-hwaccel", "vaapi"]] if quick and os.path.exists("/dev/dri/renderD128") and not os.environ.get("GM_CAPTURE_SOFT") else []
    for way_ in [*ways, []]:
        p = subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-y", *way_, *map(str, args)], capture_output=True, text=True)
        if p.returncode == 0:
            return p.stdout
    raise No(f"ffmpeg could not read the film: {(p.stderr.strip().splitlines() or ['no reason given'])[-1]}")


def phone_ahead():
    """Seconds the phone's clock is ahead of this machine's, where the phone is at hand; else None."""
    if not shutil.which("adb"):
        return None
    try:
        before = time.time()
        p = subprocess.run(["adb", "shell", "date +%s.%N"], stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=5)
        after = time.time()
        return float(p.stdout) - (before + after) / 2 if p.returncode == 0 and after - before < 1 else None
    except (OSError, ValueError, subprocess.SubprocessError):
        return None


def filmed_at(clip):
    """A clip -> (its first moment by the phone's clock, give or take, its length). Its name is the
    second it began, its creation_time the second it ended."""
    got = probe(clip, "-show_entries", "format=duration:format_tags=creation_time")["format"]
    length = float(got["duration"])
    made = re.match(r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)", got.get("tags", {}).get("creation_time", ""))
    end = calendar.timegm(time.strptime(made[1], "%Y-%m-%dT%H:%M:%S")) if made else None
    name = re.search(r"(20\d{6})[_-](\d{6})", clip.name)
    if name:
        local = time.strptime(name[1] + name[2], "%Y%m%d%H%M%S")
        if end is None:
            return time.mktime(local) + 0.5, 0.5, length
        # (The name is in the phone's own zone; which one that is, the end in world time tells.)
        t = calendar.timegm(local)
        t -= round((t - (end - length)) / 900) * 900
        if abs(t - (end - length)) < 3:
            return t + 0.5, 0.5, length
    if end is None:
        raise No(f"{clip.name} says nowhere when it was filmed: neither its name nor the file. It must be the phone's own file.")
    return end - length + 0.5, 1.5, length


def whose(start, length):
    """The connection that was recording then, and its pieces."""
    kept = runs()
    if not kept:
        raise No("Nothing of the second camera is kept. Before you film: take.sh cam2 record start")
    when = {r: kept_of(t) for r, t in kept.items()}
    shared = {r: min(b, start + length) - max(a, start) for r, (a, b) in when.items()}
    best = max(shared, key=shared.get)
    if shared[best] < min(1.0, length / 2):
        when = ", ".join(f"{clock(a, True)} to {clock(b)}" for a, b in list(when.values())[-4:])
        raise No(
            f"The second camera was not recording when this clip was filmed ({clock(start, True)} to {clock(start + length)}). "
            f"Kept is: {when}. Before you film: take.sh cam2 record start"
        )
    return best, kept[best]


def cut(sources, low, high, out):
    """The film of `sources` (pieces that follow each other) from the last whole picture at or before
    `low` up to `high`, as it came -> the second of `sources` that is second 0 of `out`."""
    rows, begins = [], []
    for p in sources:
        more, start = film_packets(p)
        rows += more
        begins.append(start)
    keys = [i for i, row in enumerate(rows) if row[2]]
    if not keys:
        raise No("The second camera's film has no whole picture in those seconds.")
    from_ = max((rows[i][0] for i in keys if rows[i][0] <= low), default=rows[keys[0]][0])
    source, listed = ["-i", str(sources[0])], None
    if len(sources) > 1:
        listed = Path(f"{out}.list")
        lines = ["ffconcat version 1.0"]
        for p, a, b in zip(sources, begins, [*begins[1:], None]):
            lines.append("file '" + str(p).replace("'", "'\\''") + "'")
            if b is not None:
                lines.append(f"duration {b - a:.6f}")
        listed.write_text("\n".join(lines) + "\n")
        source = ["-f", "concat", "-safe", "0", "-i", str(listed)]
    ffmpeg("-ss", f"{max(0, from_ - begins[0] + 0.002):.4f}", *source, "-t", f"{high - from_:.3f}", "-map", "0:v:0", "-map", "0:a:0?",
           "-c", "copy", "-f", "matroska", out, quick=False)
    if listed:
        listed.unlink()
    got, start = film_packets(out)
    if not got:
        raise No("The second camera's film has no picture in those seconds.")
    # Which of the whole pictures it begins with is read from the sizes of those after it, not
    # believed. (Its own size may change: ffmpeg puts the film's heading before it.)
    after = [size for _, size, _ in got[1:9]]
    same = [rows[i][0] for i in keys if [size for _, size, _ in rows[i + 1 : i + 1 + len(after)]] == after]
    if not after or not same:
        raise No("The second camera's piece could not be cut out whole.")
    return min(same, key=lambda t: abs(t - from_)) - (got[0][0] - start)


def small(path, size, out, rate=8000):
    """A film's pictures, small and grey, their seconds, and its sound -> has it one."""
    times = ffmpeg("-i", path, "-filter_complex", f"[0:v:0]scale={size[0]}:{size[1]}:flags=area,format=gray,split[a][b]",
                   "-map", "[a]", "-fps_mode", "passthrough", "-f", "rawvideo", f"{out}.raw",
                   "-map", "[b]", "-fps_mode", "passthrough", *FINE, "-f", "framecrc", "-")
    Path(f"{out}.times").write_text("\n".join(f"{t:.5f}" for t, _ in packets(times.splitlines())))
    if not probe(path, "-select_streams", "a:0", "-show_entries", "stream=codec_name")["streams"]:
        return False
    ffmpeg("-i", path, "-map", "0:a:0", "-af", f"aresample={rate}:async=1:first_pts=0", "-ac", "1", "-f", "s16le", f"{out}.pcm", quick=False)
    return True


def shape(path):
    """A film's size as it is to be looked at, its longer side 320."""
    s = probe(path, "-select_streams", "v:0", "-show_entries", "stream=width,height:stream_side_data=rotation")["streams"][0]
    w, h = s["width"], s["height"]
    if any(abs(int(d.get("rotation", 0))) in (90, 270) for d in s.get("side_data_list", [])):
        w, h = h, w
    return tuple(max(2, round(320 * v / max(w, h) / 2) * 2) for v in (w, h))


def find(clip, work):
    """Everything sync.py reads, into `work`: the clip and the second camera's film of its seconds."""
    clip, work = Path(clip), Path(work)
    start, give, length = filmed_at(clip)
    ahead = phone_ahead()
    if ahead is not None:
        start -= ahead
    window = give + (0.3 if ahead is not None else CLOCKS)
    run, times = whose(start, length)
    expect = start - lag(times, start - 60, start + length + 60)  # the film's second of the clip's first moment
    low, high = expect - window - 0.5, expect + length + window + LATE + 0.5
    mine = pieces(run)
    begins = [begins_at(p) for p in mine]
    need = [p for p, a, b in zip(mine, begins, [*begins[1:], 1e18]) if b > low and a < high]
    if not need:
        raise No(f"The second camera's piece for {clock(start, True)} was let go already, to stay under {CAP:g} GB.")
    zero = cut(need, low, high, work / "film.mkv")
    sizes = {"clip": shape(clip), "film": shape(work / "film.mkv")}
    with ThreadPoolExecutor(2) as both:
        sound = list(both.map(small, (clip, work / "film.mkv"), (sizes["clip"], sizes["film"]), (work / "clip", work / "film")))
    ask = {"clip": clip.name, "sizes": sizes, "sound": sound, "length": length, "compared": ahead is not None,
           "low": expect - zero - window, "high": expect - zero + window + LATE, "window": window}
    (work / "ask.json").write_text(json.dumps(ask))


# What is laid into the take


def span(take):
    """A take -> (the clip it was made of, the second of it where it begins, its length)."""
    text = (take / "take.toml").read_text()
    has = tomllib.loads(text)
    if "film" in has:
        return has["film"]["clip"], float(has["film"]["from"]), has["frames"] / has["fps"]
    # A weapon's path names its clip and where it begins in its remarks. (Before 2027: the clip's second
    # of each key alone, from which the beginning comes out to a picture or two.)
    clip = re.search(r"(20\d{6}_\d{6}\S*?\.mp4)", text)
    first = re.search(r"first picture is second ([\d.]+) of the clip", text)
    if clip and first:
        return clip[1], float(first[1]), has["frames"] / has["fps"]
    begins = []
    for t, s in re.findall(r"\{ t = ([\d.]+),.*# (?:take )?([\d.]+) s", text):
        k = min(int(float(t)), len(has["moments"]) - 2)
        part = float(t) - k
        a, b = has["moments"][k : k + 2]
        begins.append(float(s) - (a + part * (b - a)) / has["fps"])
    if not clip or not begins:
        raise No(f"{take.name} does not say which clip it was made of.")
    begins.sort()
    return clip[1], max(0.0, begins[len(begins) // 2]), has["frames"] / has["fps"]


def takes_of(clip):
    """The takes made of a clip."""
    found = []
    for t in sorted((HOME_OF / "takes").glob("[!.]*/take.toml")):
        try:
            if span(t.parent)[0] == clip:
                found.append(t.parent)
        except (No, ValueError, KeyError):
            continue
    return found


def what(name):
    """A clip's or a take's path -> prints the clip, then the folders the answer goes into."""
    path = Path(name)
    if path.is_dir():
        path = path.resolve()
        if not (path / "take.toml").is_file():
            raise No(f"There is no take in {path} (no take.toml).")
        clip = HOME_OF / "clips" / span(path)[0]
        if not clip.is_file():
            raise No(f"The clip this take was made of is not there any more: {clip}")
        into = [path]
    else:
        if not path.is_file() and (HOME_OF / "clips" / name).is_file():
            path = HOME_OF / "clips" / name
        if not path.is_file():
            raise No(f"There is no such clip or take: {name}")
        clip = path.resolve()
        into = takes_of(clip.name)
        if not into:
            into = [KEPT / clip.stem]
    print("\n".join(map(str, [clip, *into])))


WORDS = """# The second camera's film of this take, put in time with the phone's by scripts/dev/capture/take.sh cam2
# sync. A moment of the take is second `start` + t of cam2.mkv, t counted from the take's first picture.
# Not measured here: the rows of a picture are not taken at one moment. Each camera reads its picture
# from the top to the bottom in some milliseconds, so the top and the bottom of it are not quite one time.
"""


def lay(into, clip, work):
    """Into a take's folder: cam2.mkv, sync.toml, and into `work` the pictures both films are shown by."""
    into, work = Path(into), Path(work)
    got = json.loads((work / "answer.json").read_text())
    into.mkdir(parents=True, exist_ok=True)
    if (into / "take.toml").is_file():
        _, from_, length = span(into)
    else:
        from_, length = 0.0, json.loads((work / "ask.json").read_text())["length"]
    begin = from_ + got["shift"]
    zero = cut([work / "film.mkv"], begin - 0.05, begin + length + 0.1, into / ".cam2.part")
    (into / ".cam2.part").rename(into / "cam2.mkv")
    sound = got["sound"]
    lines = [
        f"clip = {json.dumps(Path(clip).name)}",
        f"clip_from = {from_:.4f}  # the second of the clip that is the take's first picture",
        'film = "cam2.mkv"',
        f"start = {begin - zero:.4f}  # the second of cam2.mkv that is the same moment",
        f"sure = {got['sure']:.4f}  # seconds, 95 of 100 times nearer than this",
        f"by = {json.dumps(got['by'])}  # what it was found by",
        f"like = {got['like']:.3f}  # how alike the two movements are, 1: the same",
    ]
    if sound:
        lines.append(f"sound_says = {sound['shift'] - got['shift']:+.4f}  # seconds the clap in the sound is off from that")
    d = got["drift"]
    if d and d["seen"]:
        lines.append(f"drift = {d['ms'] / 1000:+.4f}  # seconds the two clocks part over {d['over']:.1f} s of the clip, give or take {d['sure'] / 1000:.4f}")
    elif d:
        lines.append(f"drift = 0.0  # none seen over {d['over']:.1f} s of the clip; {max(abs(d['ms']), d['sure']) / 1000:.4f} s or less would not be")
    (into / "sync.toml").write_text(WORDS + "\n".join(lines) + "\n")
    for old in work.glob("show-*"):
        old.unlink()
    for name, path, a in (("clip", clip, from_), ("film", into / "cam2.mkv", begin - zero)):
        early = max(0.0, a - 0.06)
        said = ffmpeg("-ss", f"{early:.4f}", "-i", path, "-t", f"{length + 0.12:.3f}", "-filter_complex",
                      "[0:v:0]scale=-2:720:flags=area,split[a][b]", "-map", "[a]", "-fps_mode", "passthrough", "-q:v", "3",
                      work / f"show-{name}-%05d.jpg", "-map", "[b]", "-fps_mode", "passthrough", *FINE, "-f", "framecrc", "-")
        # (-> seconds of the take)
        (work / f"show-{name}.times").write_text("\n".join(f"{t + early - a:.5f}" for t, _ in packets(said.splitlines())))
    about = {"from": from_, "shift": got["shift"], "sure": got["sure"], "length": length}
    (work / "show.json").write_text(json.dumps(about))


def main(args):
    do = {"check": check, "record": record, "status": status, "what": what, "find": find, "lay": lay}
    try:
        if not args or args[0] not in do:
            raise No("take.sh cam2 check | record start | record stop | status | sync CLIP-or-TAKE")
        do[args[0]](*args[1:])
    except TypeError as e:
        if "argument" not in str(e):
            raise
        print("take.sh cam2 check | record start | record stop | status | sync CLIP-or-TAKE", file=sys.stderr)
        sys.exit(1)
    except No as no:
        print(no, file=sys.stderr)
        sys.exit(3)


if __name__ == "__main__":
    main(sys.argv[1:])
