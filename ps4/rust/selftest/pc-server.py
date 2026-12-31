"""The PC side of the self-test (ps4/rust/README.md): a TCP echo server and a UDP echo server,
each logging every peer and byte count with a time stamp, so the console's results can be
checked against what the PC saw. Run in the build image with the ports published
(ps4/rust/selftest/serve.sh), which also reaches the PC through its firewall.

  python3 pc-server.py [TCP_PORT] [UDP_PORT]      defaults 47101 47102
"""
import socket
import sys
import threading
import time


def log(msg):
    print(time.strftime("%H:%M:%S"), msg, flush=True)


def tcp_conn(c, peer):
    total = 0
    try:
        while True:
            b = c.recv(65536)
            if not b:
                break
            c.sendall(b)
            total += len(b)
    except OSError as e:
        log(f"tcp {peer}: {e}")
    finally:
        c.close()
    log(f"tcp {peer}: closed after {total} bytes echoed")


def tcp(port):
    s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    s.bind(("0.0.0.0", port))
    s.listen(16)
    log(f"tcp echo on {port}")
    while True:
        c, peer = s.accept()
        log(f"tcp {peer}: connected")
        threading.Thread(target=tcp_conn, args=(c, peer), daemon=True).start()


def udp(port):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    s.bind(("0.0.0.0", port))
    log(f"udp echo on {port}")
    while True:
        b, peer = s.recvfrom(65536)
        s.sendto(b, peer)
        log(f"udp {peer}: {len(b)} bytes echoed")


if __name__ == "__main__":
    tp = int(sys.argv[1]) if len(sys.argv) > 1 else 47101
    up = int(sys.argv[2]) if len(sys.argv) > 2 else 47102
    threading.Thread(target=udp, args=(up,), daemon=True).start()
    tcp(tp)
