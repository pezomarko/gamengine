"""Records the console's kernel-log stream (GoldHEN, TCP 3232) into a file until a deadline,
reconnecting when the console closes it. The stream serves one reader at a time: while another
reader holds it, a connection is closed at once, and this tries again after a pause. Every
connect and close is written into the file as a `=== klog-record ...` line.

  python3 klog-record.py OUT_FILE SECONDS [ADDRESS]      ADDRESS default 192.168.1.151
"""
import socket
import sys
import time

out, secs = sys.argv[1], float(sys.argv[2])
addr = sys.argv[3] if len(sys.argv) > 3 else "192.168.1.151"
end = time.time() + secs


def mark(f, text):
    f.write(f"\n=== klog-record {time.strftime('%H:%M:%S')} {text}\n".encode())
    f.flush()


with open(out, "ab") as f:
    while time.time() < end:
        try:
            s = socket.create_connection((addr, 3232), 5)
        except OSError as e:
            mark(f, f"cannot connect: {e}")
            time.sleep(15)
            continue
        mark(f, "connected")
        got = 0
        s.settimeout(30)
        while time.time() < end:
            try:
                b = s.recv(65536)
            except socket.timeout:
                continue
            except OSError as e:
                mark(f, f"error after {got} bytes: {e}")
                break
            if not b:
                mark(f, f"closed by the console after {got} bytes")
                break
            got += len(b)
            f.write(b)
            f.flush()
        s.close()
        if time.time() < end:
            time.sleep(15)
    mark(f, "deadline, stopped")
