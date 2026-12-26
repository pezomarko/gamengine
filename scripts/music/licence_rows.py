"""The licence rows of the note bank, ready for assets/content/LICENSES.md, and the
libraries' files in the form of scripts/art/sources.toml: from bank/SOURCES.sha256 and the
files themselves.

    python -I licence_rows.py            # prints the rows; writes bank/sources.toml
"""
from __future__ import annotations
import hashlib, os, sys
from urllib.parse import quote

HERE = os.path.dirname(os.path.abspath(__file__))
BANK = os.path.join(os.path.dirname(HERE), "bank")
# The libraries, in the cache outside the repository (GM_MUSIC_CACHE, as sampler.py reads it).
INST = os.path.join(os.environ.get("GM_MUSIC_CACHE") or os.path.expanduser("~/.cache/gamengine/music"),
                    "instruments")
LIBS = {
    "VSCO-2-CE": dict(key="vsco2-ce", commit="440300901dfe9275fd84e0b7763af1f8443ae62e", repo="sgossner/VSCO-2-CE",
                      name="VS Chamber Orchestra: Community Edition", by="Versilian Studios: Sam Gossner, Simon Dalzell",
                      licence="CC0 1.0", spdx="CC0-1.0"),
    "VCSL": dict(key="vcsl", commit="c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e", repo="sgossner/VCSL",
                 name="Versilian Community Sample Library", by="Versilian Studios", licence="CC0 1.0", spdx="CC0-1.0"),
    "VocalSet": dict(key="vocalset", name="VocalSet: A Singing Voice Dataset 1.1",
                     by="Julia Wilkins, Prem Seetharaman, Alison Wahl, Bryan Pardo, 2018; DOI 10.5281/zenodo.1442513",
                     licence="CC BY 4.0", spdx="CC-BY-4.0"),
}


def main():
    rows = []
    for line in open(os.path.join(BANK, "SOURCES.sha256")):
        digest, rel = line.rstrip("\n").split("  ", 1)
        if rel.startswith("../"):
            continue
        lib = rel.split("/")[0]
        rows.append((lib, rel, os.path.getsize(os.path.join(INST, rel)), digest))
    toml = ["# The libraries' files the music's note bank is cut from (tools/bank.py), in the form of",
            "# scripts/art/sources.toml: one row a file, what it must be. Written by tools/licence_rows.py",
            "# from bank/SOURCES.sha256.", ""]
    print("### The sources (rows for the table \"The sources\")\n")
    print("| Source | Licence | From | File | Bytes | SHA-256 |")
    print("|---|---|---|---|---|---|")
    for lib, info in LIBS.items():
        mine = [r for r in rows if r[0] == lib]
        listing = "".join(f"{d}  {rel}\n" for _l, rel, _b, d in mine)
        total = sum(b for _l, _r, b, _d in mine)
        if lib == "VocalSet":
            where = "https://zenodo.org/records/1442513 (`VocalSet11.zip`, 2,077,243,579 bytes, MD5 `0c09396242f946e7111ad7d8fc649b81`)"
            what = f"{len(mine)} long tones of `FULL/*/long_tones/straight/`"
            extra = "; attribution: \"VocalSet: A Singing Voice Dataset\" by J. Wilkins, P. Seetharaman, A. Wahl and B. Pardo, CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/); changed: cut into held notes, re-pitched, seven voices laid over each other, levelled, looped"
        else:
            where = f"https://github.com/{info['repo']}/tree/{info['commit']}"
            what = f"{len(mine)} files"
            extra = ""
        print(f"| *{info['name']}* ({info['by']}) (`{info['key']}`) | {info['licence']}{extra} | {where} | {what}, each with its hash in `music/SOURCES.sha256` | "
              f"{total:,} | `{hashlib.sha256(listing.encode()).hexdigest()}` (of those lines of the list) |")
        for _l, rel, size, digest in mine:
            path = rel.split("/", 1)[1]
            if lib == "VocalSet":
                singer = os.path.basename(path).split("_")[0]
                sex = "female" if singer.startswith("f") else "male"
                url = "https://zenodo.org/records/1442513/files/VocalSet11.zip"
                member = f"FULL/{sex}{singer[1:]}/long_tones/straight/{os.path.basename(path)}"
                toml += ["[[source]]", f'key = "music-{info["key"]}"', f'name = "{info["name"]}, by {info["by"]}"',
                         f'url = "{url}"', f'hand = "a member of the 2 GB archive: {member} (tools/remotezip.py takes it out by range requests)"',
                         f'file = "{os.path.basename(path)}"', f"bytes = {size}", f'sha256 = "{digest}"',
                         f'licence = "{info["spdx"]}"', 'unpack = ""', ""]
            else:
                url = f"https://raw.githubusercontent.com/{info['repo']}/{info['commit']}/{quote(path)}"
                toml += ["[[source]]", f'key = "music-{info["key"]}"', f'name = "{info["name"]}, by {info["by"]}"',
                         f'url = "{url}"', f'file = "{os.path.basename(path)}"', f"bytes = {size}", f'sha256 = "{digest}"',
                         f'licence = "{info["spdx"]}"', 'unpack = ""', ""]
    open(os.path.join(BANK, "sources.toml"), "w").write("\n".join(toml))
    print(f"\n{len(rows)} files in bank/sources.toml: {sum(r[2] for r in rows):,} bytes")
    by = {}
    for lib, rel, size, _d in rows:
        by.setdefault(lib, []).append(os.path.basename(rel))
    for lib, names in by.items():
        print(f"{lib}: {len(names)}: " + ", ".join(names))


if __name__ == "__main__":
    main()
