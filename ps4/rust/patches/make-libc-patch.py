"""Makes the PS4 changes in a pristine libc crate tree, in place. Used once per libc version to
write patches/crates/libc-<version>.patch (diff of the pristine tree against the result); the
build applies the patch file, not this script. Kept so that a new libc version gets the same
changes: run it on the new tree, read the diff, write the patch.

  python3 make-libc-patch.py LIBC_TREE

Every change is for `target_vendor = "sony"` only (the PS4 target, ps4/rust/target); other
targets compile exactly as before. The reasons:

1. build.rs: the console's kernel is FreeBSD 9 based, before FreeBSD 12's 64-bit inode change,
   so libc's `freebsd11` layouts (32-bit ino_t, 16-bit nlink_t, the old stat, dirent and kevent)
   are the console's. libc picks FreeBSD 12 unless told otherwise.
2. No symbol versions: on FreeBSD 11, libc links stat, fstat, lstat, readdir, kevent, ... as
   `name@FBSD_1.0`. The console's libkernel and OpenOrbis' libc.a have plain names only.
3. addrinfo: OpenOrbis' getaddrinfo is musl's, which puts ai_addr before ai_canonname (Linux
   order); FreeBSD has them the other way round. Read with FreeBSD's order, std would take the
   canonical-name pointer (null) for the address and crash on every name lookup.
4. passwd: getpwuid_r is musl's too, whose struct has no pw_change, pw_class, pw_expire and
   pw_fields.
5. The constants of getaddrinfo and getnameinfo (AI_*, EAI_*, NI_*) are musl's values (Linux's:
   negative EAI_* codes, AI_ADDRCONFIG 0x20, ...), because musl's code reads and returns them.
   Found by the libc check (ps4/rust/libc-check): with FreeBSD's values std would not know
   EAI_SYSTEM when it comes.
"""
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
changes = 0


def edit(rel, old, new, count=None):
    global changes
    p = root / rel
    text = p.read_text()
    n = text.count(old)
    if n == 0 or (count is not None and n != count):
        sys.exit(f"make-libc-patch: {rel}: expected {count or 'some'} of {old!r}, found {n}")
    p.write_text(text.replace(old, new))
    changes += n


# 1. The FreeBSD version.
p = root / "build.rs"
text = p.read_text()
m = re.search(r"\n(\s*)let which_freebsd = if let Ok\(version\) = env::var\(\"(\w+)\"\)", text)
if not m:
    sys.exit("make-libc-patch: build.rs: which_freebsd not found")
indent, var = m.group(1), m.group(2)
text = text.replace(
    m.group(0),
    f"\n{indent}// The PS4 (target_vendor sony, ps4/rust): a FreeBSD 9 based kernel, the FreeBSD 11 ABI.\n"
    f"{indent}let ps4 = target_os == \"freebsd\"\n"
    f"{indent}    && env::var(\"CARGO_CFG_TARGET_VENDOR\").unwrap_or_default() == \"sony\";\n"
    f"{indent}let which_freebsd = if ps4 {{\n{indent}    11\n{indent}}} else if let Ok(version) = env::var(\"{var}\")",
    1,
)
if "let target_os = env::var(\"CARGO_CFG_TARGET_OS\")" not in text.split("let ps4 =")[0]:
    sys.exit("make-libc-patch: build.rs: target_os is not read before which_freebsd")
p.write_text(text)
changes += 1

# 2. Symbol versions off. Each `link_name = "x@FBSD_1.n"` is under a cfg_attr whose condition
# gets `not(target_vendor = "sony")`, or gets one if it has none.
pat_attr = re.compile(r"#\[cfg_attr\(\s*(all\(target_os = \"freebsd\",[^]]*?\)),\s*link_name = \"([\w]+@FBSD_1\.\d)\"\s*,?\s*\)\]", re.S)
pat_plain = re.compile(r"#\[link_name = \"([\w]+@FBSD_1\.\d)\"\]")
for p in sorted((root / "src").rglob("*.rs")):
    text = p.read_text()
    if "@FBSD_1." not in text:
        continue
    def fix(m):
        cond = m.group(1)
        assert cond.endswith(")")
        return f"#[cfg_attr(\n        {cond[:-1]}, not(target_vendor = \"sony\")),\n        link_name = \"{m.group(2)}\"\n    )]"
    text, n1 = pat_attr.subn(fix, text)
    text, n2 = pat_plain.subn(lambda m: f"#[cfg_attr(not(target_vendor = \"sony\"), link_name = \"{m.group(1)}\")]", text)
    left = text.count("@FBSD_1.") - n1 - n2
    if left:
        sys.exit(f"make-libc-patch: {p}: {left} versioned names not changed")
    p.write_text(text)
    changes += n1 + n2

# 3. addrinfo in musl's order.
edit("src/unix/bsd/freebsdlike/mod.rs",
     "        pub ai_addrlen: crate::socklen_t,\n        pub ai_canonname: *mut c_char,\n        pub ai_addr: *mut crate::sockaddr,\n",
     "        pub ai_addrlen: crate::socklen_t,\n"
     "        // The PS4's getaddrinfo is musl's (OpenOrbis libc.a): ai_addr comes first.\n"
     "        #[cfg(target_vendor = \"sony\")]\n        pub ai_addr: *mut crate::sockaddr,\n"
     "        pub ai_canonname: *mut c_char,\n"
     "        #[cfg(not(target_vendor = \"sony\"))]\n        pub ai_addr: *mut crate::sockaddr,\n",
     count=1)

# 4. passwd in musl's shape.
for field in ("pw_change: crate::time_t", "pw_class: *mut c_char", "pw_expire: crate::time_t"):
    edit("src/unix/bsd/mod.rs", f"        pub {field},\n",
         f"        #[cfg(not(target_vendor = \"sony\"))] // musl's passwd (PS4)\n        pub {field},\n",
         count=1)
edit("src/unix/bsd/mod.rs",
     "            target_os = \"netbsd\",\n            target_os = \"openbsd\"\n        )))]\n        pub pw_fields: c_int,",
     "            target_os = \"netbsd\",\n            target_os = \"openbsd\",\n            target_vendor = \"sony\"\n        )))]\n        pub pw_fields: c_int,",
     count=1)

# 5. getaddrinfo's constants as musl has them (OpenOrbis include/netdb.h).
MUSL_GAI = {
    "AI_PASSIVE": "0x01", "AI_CANONNAME": "0x02", "AI_NUMERICHOST": "0x04", "AI_V4MAPPED": "0x08",
    "AI_ALL": "0x10", "AI_ADDRCONFIG": "0x20", "AI_NUMERICSERV": "0x400",
    "EAI_BADFLAGS": "-1", "EAI_NONAME": "-2", "EAI_AGAIN": "-3", "EAI_FAIL": "-4",
    "EAI_FAMILY": "-6", "EAI_SOCKTYPE": "-7", "EAI_SERVICE": "-8", "EAI_MEMORY": "-10",
    "EAI_SYSTEM": "-11", "EAI_OVERFLOW": "-12",
    "NI_NUMERICHOST": "0x01", "NI_NUMERICSERV": "0x02", "NI_NOFQDN": "0x04", "NI_NAMEREQD": "0x08",
    "NI_DGRAM": "0x10", "NI_NUMERICSCOPE": "0x100", "NI_MAXHOST": "255",
}
for rel in ("src/unix/bsd/freebsdlike/mod.rs", "src/unix/bsd/freebsdlike/freebsd/mod.rs"):
    p = root / rel
    text = p.read_text()
    for name, value in MUSL_GAI.items():
        m = re.search(rf"^pub const {name}: ([\w:]+) = [^;]+;$", text, re.M)
        if not m:
            continue
        text = text.replace(
            m.group(0),
            f"#[cfg(not(target_vendor = \"sony\"))]\n{m.group(0)}\n"
            f"#[cfg(target_vendor = \"sony\")] // musl's getaddrinfo (PS4)\npub const {name}: {m.group(1)} = {value};",
            1,
        )
        MUSL_GAI[name] = None
        changes += 1
    p.write_text(text)
left = [k for k, v in MUSL_GAI.items() if v is not None]
if left:
    sys.exit(f"make-libc-patch: getaddrinfo constants not found: {left}")

print(f"make-libc-patch: {changes} changes in {root}")
