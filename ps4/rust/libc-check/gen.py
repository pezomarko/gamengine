"""Generates the two sides of the libc check from spec.py, and compares their outputs.

  python3 gen.py gen OUT_DIR LIBC_VERSION LIBC_PATH   writes OUT_DIR/layout.c, OUT_DIR/names.txt
                                                     and the crate OUT_DIR/rs (static GM_LAYOUT_RS)
  python3 gen.py compare OUT_DIR                     reads OUT_DIR/c.txt and OUT_DIR/rs.txt (one
                                                     value per line, the order of names.txt), writes
                                                     OUT_DIR/report.txt; exit 1 on a difference
                                                     that spec.KNOWN does not explain
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import spec  # noqa: E402

MISSING = -0x7FFFFFFFFFFFFFFF

HEADERS = """#include <stddef.h>
#include <stdint.h>
#include <errno.h>
#include <fcntl.h>
#include <unistd.h>
#include <dirent.h>
#include <time.h>
#include <signal.h>
#include <poll.h>
#include <pthread.h>
#include <pwd.h>
#include <netdb.h>
#include <sys/types.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <sys/uio.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <orbis/_types/kernel.h>
/* musl spells the field d_ino and maps d_fileno onto it; the struct has d_fileno. */
#undef d_fileno
"""


def items():
    """(label, c_expr or None, rust_expr, who) in a fixed order."""
    out = []
    for c, rs, who, fields in spec.STRUCTS:
        out.append((f"size {c}", f"sizeof({c})", f"size_of::<libc::{rs}>()", who))
        out.append((f"align {c}", f"_Alignof({c})", f"align_of::<libc::{rs}>()", who))
        for cf, rf in fields:
            out.append((f"offset {c}.{cf}", f"offsetof({c}, {cf})",
                        f"offset_of!(libc::{rs}, {rf})", who))
    for c, rs, who in spec.TYPES:
        out.append((f"size {c}", f"sizeof({c})", f"size_of::<libc::{rs}>()", who))
        out.append((f"align {c}", f"_Alignof({c})", f"align_of::<libc::{rs}>()", who))
    for who, names in spec.CONSTANTS:
        for n in names:
            c, rs = (n, n) if isinstance(n, str) else n
            out.append((f"const {c}", c, f"libc::{rs}", who))
    return out


def gen(out_dir, libc_version, libc_path):
    its = items()
    os.makedirs(os.path.join(out_dir, "rs", "src"), exist_ok=True)
    with open(os.path.join(out_dir, "names.txt"), "w") as f:
        for label, _, _, who in its:
            f.write(f"{who}\t{label}\n")
    lines = [HEADERS, f"#define GM_MISSING ({MISSING}LL)",
             "const long long gm_layout_c[] = {"]
    for label, cexpr, _, _ in its:
        if label.startswith("const "):
            name = label[6:]
            lines.append(f"#ifdef {name}\n  (long long)({cexpr}),\n#else\n  GM_MISSING,\n#endif")
        else:
            lines.append(f"  (long long)({cexpr}),")
    lines.append("};")
    lines.append(f"const long long gm_layout_c_count = {len(its)};")
    with open(os.path.join(out_dir, "layout.c"), "w") as f:
        f.write("\n".join(lines) + "\n")

    rs = ["#![no_std]", "#![allow(deprecated, unused_imports)]",
          "use core::mem::{align_of, offset_of, size_of};",
          f"pub const GM_LAYOUT_LEN: usize = {len(its)};",
          "#[unsafe(no_mangle)]",
          "pub static GM_LAYOUT_RS: [i64; GM_LAYOUT_LEN] = ["]
    for _, _, rexpr, _ in its:
        rs.append(f"    {rexpr} as i64,")
    rs.append("];")
    with open(os.path.join(out_dir, "rs", "src", "lib.rs"), "w") as f:
        f.write("\n".join(rs) + "\n")
    with open(os.path.join(out_dir, "rs", "Cargo.toml"), "w") as f:
        f.write(f"""[package]
name = "gm-libc-layout"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["rlib"]

[dependencies]
libc = {{ version = "={libc_version}", default-features = false }}

[patch.crates-io]
libc = {{ path = "{libc_path}" }}

[workspace]
""")
    print(f"gen.py: {len(its)} items")


def compare(out_dir):
    names = [l.rstrip("\n").split("\t", 1) for l in open(os.path.join(out_dir, "names.txt"))]
    cv = [int(x) for x in open(os.path.join(out_dir, "c.txt")).read().split()]
    rv = [int(x) for x in open(os.path.join(out_dir, "rs.txt")).read().split()]
    assert len(cv) == len(rv) == len(names), (len(cv), len(rv), len(names))
    same = missing = known = 0
    bad = []
    rows = []
    for (who, label), c, r in zip(names, cv, rv):
        cs = "missing" if c == MISSING else str(c)
        if c == r:
            same += 1
            continue
        reason = spec.KNOWN.get(label)
        if reason:
            known += 1
            rows.append(f"KNOWN    {label}: C {cs}, Rust {r} ({who}) -- {reason}")
        elif c == MISSING:
            missing += 1
            rows.append(f"NO-C     {label}: not in the headers, Rust {r} ({who})")
        else:
            bad.append(label)
            rows.append(f"DIFFERS  {label}: C {cs}, Rust {r} ({who})")
    head = (f"libc check: {len(names)} items, {same} equal, {known} known differences, "
            f"{missing} not in the C headers, {len(bad)} unexplained differences")
    with open(os.path.join(out_dir, "report.txt"), "w") as f:
        f.write(head + "\n" + "\n".join(rows) + "\n")
    print(head)
    for r in rows:
        print(r)
    return 1 if bad else 0


if __name__ == "__main__":
    if sys.argv[1] == "gen":
        gen(sys.argv[2], sys.argv[3], sys.argv[4])
    elif sys.argv[1] == "compare":
        sys.exit(compare(sys.argv[2]))
    else:
        sys.exit("gen.py: gen or compare")
