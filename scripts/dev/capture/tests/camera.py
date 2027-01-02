"""A stand-in for the second camera: sends a film for ever over RTSP (RTP inside the connection, digest
login), as such a camera does, and can be told to drop everybody. Python's own library, and ffmpeg
for the packets; nothing else, and nothing of anybody's.
    camera.py FILM PORT      its input: the user, the password, then lines "drop SECONDS", which cut
                             all connections; it ends with its input
"""
import hashlib
import re
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path


class Camera:
    def __init__(self, film, port, user, password, stream="/cam/realmonitor"):
        self.user, self.password, self.stream = user, password, stream
        self.refused = 0  # wrong logins so far
        self.playing, self.away, self.shut = [], 0.0, False
        self.sockets = [*self._udp(), *self._udp()]  # (the film's packets and its clock, the sound's and its clock)
        self.sdp = Path(tempfile.mkdtemp()) / "film.sdp"
        ports = [s.getsockname()[1] for s in self.sockets[::2]]
        self.ffmpeg = subprocess.Popen(
            ["ffmpeg", "-nostdin", "-v", "error", "-re", "-stream_loop", "-1", "-i", str(film),
             "-map", "0:v", "-c", "copy", "-f", "rtp", f"rtp://127.0.0.1:{ports[0]}?pkt_size=1400",
             "-map", "0:a", "-c", "copy", "-f", "rtp", f"rtp://127.0.0.1:{ports[1]}?pkt_size=1400",
             "-sdp_file", str(self.sdp)])
        for k, s in enumerate(self.sockets):
            threading.Thread(target=self._send_on, args=(s, k), daemon=True).start()
        self.door = socket.create_server(("127.0.0.1", port))
        threading.Thread(target=self._let_in, daemon=True).start()

    @staticmethod
    def _udp():
        """Two sockets at neighbouring ports, the first one even, as RTP has them."""
        while True:
            pair = [socket.socket(socket.AF_INET, socket.SOCK_DGRAM) for _ in range(2)]
            try:
                pair[0].bind(("127.0.0.1", 0))
                port = pair[0].getsockname()[1]
                pair[1].bind(("127.0.0.1", port + 1))
                if port % 2 == 0:
                    for s in pair:
                        s.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 1 << 22)
                    return pair
            except OSError:
                pass
            for s in pair:
                s.close()

    def _send_on(self, s, channel):
        while not self.shut:
            packet = s.recv(65536)
            for c in list(self.playing):
                try:
                    c.sendall(struct.pack("!cBH", b"$", channel, len(packet)) + packet)
                except OSError:
                    if c in self.playing:
                        self.playing.remove(c)

    def _let_in(self):
        while not self.shut:
            c, _ = self.door.accept()
            if time.time() < self.away:
                c.close()
            else:
                threading.Thread(target=self._talk, args=(c,), daemon=True).start()

    def drop(self, seconds):
        """Everybody's connection is cut, and nobody gets in for so long."""
        self.away = time.time() + seconds
        for c in list(self.playing):
            self.playing.remove(c)
            c.shutdown(socket.SHUT_RDWR)

    def _may(self, method, said):
        md5 = lambda x: hashlib.md5(x.encode()).hexdigest()
        has = dict(re.findall(r'(\w+)="([^"]*)"', said))
        if not has:
            return False
        want = md5(f"{md5(f'{self.user}:cam:{self.password}')}:n0nce:{md5(f'{method}:' + has.get('uri', ''))}")
        if has.get("response") == want and has.get("username") == self.user:
            return True
        self.refused += 1
        return False

    def _talk(self, c):
        f = c.makefile("rb")
        try:
            while True:
                first = f.readline()
                if not first:
                    return
                if first[:1] == b"$":  # (the other side's own reports: as long as their second half says)
                    head = (first + f.read(max(0, 4 - len(first))))[:4]
                    f.read(max(0, struct.unpack("!H", head[2:4])[0] - max(0, len(first) - 4)))
                    continue
                method, url = first.decode(errors="replace").split()[:2] if len(first.split()) > 2 else ("", "")
                head = {}
                while (line := f.readline().decode(errors="replace").strip()):
                    k, _, v = line.partition(":")
                    head[k.lower()] = v.strip()
                if method:
                    self._answer(c, method, url, head)
        except OSError:
            pass

    def _answer(self, c, method, url, head):
        code, more, body = "200 OK", "", ""
        if method == "OPTIONS":
            more = "Public: OPTIONS, DESCRIBE, SETUP, PLAY, TEARDOWN\r\n"
        elif not self._may(method, head.get("authorization", "")):
            code, more = "401 Unauthorized", 'WWW-Authenticate: Digest realm="cam", nonce="n0nce"\r\n'
        elif self.stream not in url:
            code = "404 Not Found"
        elif method == "DESCRIBE":
            k = iter(range(9))
            kept = [x for x in self.sdp.read_text().splitlines() if x.startswith(("v=", "m=", "a=rtpmap", "a=fmtp"))]
            body = "".join(re.sub(r"^(m=\w+) \d+", r"\1 0", x) + "\r\n" + (f"a=control:track{next(k)}\r\n" if x[0] == "m" else "") for x in kept)
            body = body.replace("v=0\r\n", "v=0\r\no=- 0 0 IN IP4 127.0.0.1\r\ns=x\r\nc=IN IP4 0.0.0.0\r\nt=0 0\r\n")
            more = f"Content-Base: {url}/\r\nContent-Type: application/sdp\r\n"
        elif method == "SETUP":
            more = f"Transport: {head['transport']}\r\nSession: 1\r\n"
        elif method == "PLAY":
            more = "Session: 1\r\n"
        c.sendall(f"RTSP/1.0 {code}\r\nCSeq: {head.get('cseq', 0)}\r\n{more}Content-Length: {len(body)}\r\n\r\n{body}".encode())
        if method == "PLAY" and code[:3] == "200":
            self.playing.append(c)

    def close(self):
        self.shut = True
        self.ffmpeg.terminate()
        self.ffmpeg.wait()
        self.sdp.unlink()
        self.sdp.parent.rmdir()


if __name__ == "__main__":
    camera = Camera(sys.argv[1], int(sys.argv[2]), input(), input())
    for line in sys.stdin:
        if line.startswith("drop"):
            camera.drop(float(line.split()[1]))
    camera.close()
