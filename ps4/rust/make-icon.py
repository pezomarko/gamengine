"""Writes a plain 512x512 RGB PNG for a package's icon0.png: a dark field with a band whose
colour comes from the title, so two packages look different on the home screen.
  python3 make-icon.py OUT.png TITLE
"""
import struct
import sys
import zlib

out, title = sys.argv[1], sys.argv[2]
h = zlib.crc32(title.encode())
band = ((h >> 16) & 0xFF | 0x40, (h >> 8) & 0xFF | 0x40, h & 0xFF | 0x40)
rows = []
for y in range(512):
    color = band if 200 <= y < 312 else (16, 20, 44)
    rows.append(b"\x00" + bytes(color) * 512)
raw = b"".join(rows)


def chunk(kind, data):
    c = kind + data
    return struct.pack(">I", len(data)) + c + struct.pack(">I", zlib.crc32(c) & 0xFFFFFFFF)


png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 512, 512, 8, 2, 0, 0, 0))
png += chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
open(out, "wb").write(png)
