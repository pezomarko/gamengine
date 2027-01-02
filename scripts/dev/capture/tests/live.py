"""The second camera from end to end, on this machine: a stand-in camera (camera.py) sends a drawn film,
take.sh cam2 looks at it, records it through a cut connection and finds a drawn clip in it again.
take.sh test runs this outside the reader's image, for it needs ffmpeg and a way to the stand-in.
"""
import json
import os
import re
import secrets
import socket
import subprocess
import sys
import tempfile
import time
import tomllib
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
TAKE = HERE.parent / "take.sh"
LATER, CLIP = 4.3217, 8.0  # as in swing.py
PASS = "p@s's:/%" + secrets.token_hex(8)  # (what an address cannot hold as it is)


def film_sizes(path):
    out = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries", "packet=pts_time,size:format=start_time",
                          "-of", "json", str(path)], capture_output=True, text=True, check=True).stdout
    got = json.loads(out)
    return [float(p["pts_time"]) - float(got["format"]["start_time"]) for p in got["packets"]], [int(p["size"]) for p in got["packets"]]


class Live(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory(prefix="gm-live.")
        cls.dir = Path(cls.tmp.name)
        subprocess.run(["docker", "run", "--rm", "--network", "none", "-u", f"{os.getuid()}:{os.getgid()}", "-v", f"{HERE}:/tests:ro",
                        "-v", f"{cls.dir}:/out", "-e", "PYTHONDONTWRITEBYTECODE=1", os.environ["IMAGE"], "python", "/tests/swing.py", "/out"], check=True)
        raw = lambda name, size, fps: ["-f", "rawvideo", "-pix_fmt", "gray", "-s", size, "-r", str(fps), "-i", str(cls.dir / f"{name}.raw")]
        ffmpeg = ["ffmpeg", "-nostdin", "-v", "error", "-y"]
        clap = "aevalsrc='0.01*random(0)+if(gte(t,{0}),0.8*exp(-(t-{0})/0.012)*sin(8800*(t-{0})),0)':s={1}:d=16"
        cls.film = cls.dir / "film.mkv"
        subprocess.run([*ffmpeg, *raw("film", "640x360", 25), "-f", "lavfi", "-i", clap.format(5.5, 8000), "-c:v", "libx264", "-preset", "veryfast",
                        "-pix_fmt", "yuv420p", "-b:v", "1500k", "-g", "25", "-bf", "0", "-c:a", "pcm_alaw", "-shortest", str(cls.film)], check=True)
        cls.clip = cls.dir / "clip.mp4"
        subprocess.run([*ffmpeg, *raw("clip", "180x320", 120), "-f", "lavfi", "-i", clap.format(5.5 - LATER, 48000), "-c:v", "libx264", "-preset", "veryfast",
                        "-pix_fmt", "yuv420p", "-crf", "20", "-c:a", "aac", "-t", str(CLIP), str(cls.clip)], check=True)
        with socket.create_server(("127.0.0.1", 0)) as s:
            cls.port = s.getsockname()[1]
        cls.camera = subprocess.Popen([sys.executable, "-B", str(HERE / "camera.py"), str(cls.film), str(cls.port)], stdin=subprocess.PIPE, text=True)
        cls.began = time.time()
        cls.camera.stdin.write(f"admin\n{PASS}\n")
        cls.camera.stdin.flush()
        time.sleep(1.5)

    @classmethod
    def tearDownClass(cls):
        cls.camera.stdin.close()
        cls.camera.wait(10)
        cls.tmp.cleanup()

    def setUp(self):
        self.home = self.dir / self._testMethodName
        self.home.mkdir()
        self.said = ""
        self.login(PASS)

    def tearDown(self):  # nobody's password stands anywhere, whatever was done
        subprocess.run([str(TAKE), "cam2", "record", "stop"], env=self.env(), capture_output=True)
        texts = [self.said, *(p.read_text(errors="replace") for p in self.home.rglob("*") if p.suffix in (".log", ".txt", ".times", ".toml", ".lock"))]
        for word in (PASS, PASS[8:], "p%40s"):
            self.assertFalse(any(word in t for t in texts))

    def login(self, password, mode=0o600, **more):
        has = {"HOST": f"127.0.0.1:{self.port}", "USER": "admin", "PASS": password, **more}
        file = self.home / "login.env"
        file.write_text("# the stand-in\n" + "".join(f"{k}={v}\n" for k, v in has.items()))
        file.chmod(mode)

    def env(self, **more):
        return {**os.environ, "GM_CAPTURE_DIR": str(self.home), "GM_CAM2_LOGIN": str(self.home / "login.env"), "GM_CAM2_PIECE": "3",
                "GM_CAM2_LEFT_GB": "0", "PATH": f"{self.home}:{os.environ['PATH']}", **more}

    def cam2(self, *args, ok=True, **more):
        p = subprocess.run([str(TAKE), "cam2", *args], env=self.env(**more), stdin=subprocess.DEVNULL, capture_output=True, text=True)
        said = p.stdout + p.stderr
        self.said += said
        self.assertEqual(p.returncode == 0, ok, said)
        self.assertNotIn("Traceback", said)
        return said

    def test_what_it_says_of_the_camera(self):
        said = self.cam2("check")
        self.assertRegex(said, r"640 by 360, 25\.\d pictures a second \(counted here\), H\.264, with sound \(pcm_alaw, 8 kHz\)")
        self.assertTrue((self.home / "cam2/still.jpg").read_bytes().startswith(b"\xff\xd8"))
        self.login("wrong")
        self.assertIn("refuses the login", self.cam2("check", ok=False))
        self.assertIn("refuses the login", self.cam2("record", "start", ok=False))
        self.login(PASS, STREAM="/other")
        self.assertIn("no stream under that name", self.cam2("check", ok=False))
        self.login(PASS, HOST="127.0.0.1:1")
        self.assertIn("gives no film (port 1 is shut)", self.cam2("check", ok=False))
        self.login(PASS, mode=0o644)
        self.assertIn("Others on this machine can read", self.cam2("check", ok=False))
        self.login("")
        self.assertIn("nothing for PASS", self.cam2("check", ok=False))
        (self.home / "login.env").unlink()
        self.assertIn("There is no login for the second camera. It goes into", self.cam2("check", ok=False))

    def test_recorded_through_a_cut_and_found_again(self):
        self.cam2("record", "stop", ok=False)
        self.assertIn("is being recorded since", self.cam2("record", "start"))
        self.assertIn("recording already", self.cam2("record", "start"))
        # The clip begins with the film's next round but LATER seconds.
        rounds = int((time.time() - self.began) / 16) + 1
        start = self.began + 16 * rounds + LATER
        time.sleep(max(0, start + CLIP + 3 - time.time()))
        shown = [p.read_bytes() for p in Path("/proc").glob("[0-9]*/cmdline") if os.access(p, os.R_OK)]
        self.assertTrue(any(b"pipe:0" in c and b"ffconcat" not in c for c in shown))  # (the recorder's ffmpeg is among them)
        self.assertFalse(any(PASS[8:].encode() in c for c in shown))
        self.camera.stdin.write("drop 3\n")
        self.camera.stdin.flush()
        cut = time.time()
        time.sleep(9)
        self.assertIn("It is recording, since", self.cam2("status"))
        said = self.cam2("record", "stop")
        lost = re.search(r"MISSING.*?\((\d+) s together\)", said)
        self.assertTrue(lost and 3 <= int(lost[1]) <= 8, said)
        self.assertIn("It is not recording.", self.cam2("status"))

        end = start + CLIP
        clip = self.home / f"clips/{time.strftime('%Y%m%d_%H%M%S', time.localtime(start))}.mp4"
        clip.parent.mkdir()
        made = time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(end))
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-i", str(self.clip), "-c", "copy", "-metadata", f"creation_time={made}", str(clip)], check=True)
        said = self.cam2("sync", clip.name)
        self.assertRegex(said, r"Second camera: in time to about \d+ ms, by the movement")
        self.assertIn("The clap in the sound agrees", said)
        into = self.home / "cam2" / clip.stem
        for name in ("both.jpg", "both.mp4", "cam2.mkv"):
            self.assertGreater((into / name).stat().st_size, 10000)
        # Which pictures of the film these are, their sizes tell: the time is then known exactly.
        got = tomllib.loads((into / "sync.toml").read_text())
        (_, film), (at, mine) = film_sizes(self.film), film_sizes(into / "cam2.mkv")
        off = [sum(abs(film[(i + k) % len(film)] - s) for k, s in enumerate(mine[1:20], 1)) for i in range(len(film))]
        first = min(range(len(film)), key=off.__getitem__)
        true = at[0] + LATER - first / 25
        print(f"through the recorder: off by {(got['start'] - true) * 1000:+.1f} ms, says {got['sure'] * 1000:.1f}", file=sys.stderr)
        self.assertLess(abs(got["start"] - true), 0.004)

        early = clip.with_name("20200101_120000.mp4")
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-i", str(self.clip), "-c", "copy", str(early)], check=True)
        self.assertIn("was not recording when this clip was filmed (1 Jan 12:00:00", self.cam2("sync", early.name, ok=False))
        gone = time.strftime("%Y%m%d_%H%M%S", time.localtime(cut - 4))
        half = clip.with_name(f"{gone}.mp4")
        subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-i", str(self.clip), "-c", "copy", str(half)], check=True)
        self.assertIn("Not put in time.", self.cam2("sync", half.name, ok=False))

    def test_it_stays_under_its_cap(self):
        few = {"GM_CAM2_GB": "0.0005", "GM_CAM2_PIECE": "1"}
        self.cam2("record", "start", **few)
        most, until = 0, time.time() + 14
        while time.time() < until:
            most = max(most, sum(p.stat().st_size for p in (self.home / "cam2").glob("*.mkv") if p.exists()))
            time.sleep(0.5)
        said = self.cam2("record", "stop", **few)
        self.assertLessEqual(most, 5e5)
        self.assertRegex(said, r"[1-9]\d* of the oldest pieces were let go to stay under 0.0005 GB")


if __name__ == "__main__":
    unittest.main()
