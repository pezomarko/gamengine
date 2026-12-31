"""Which functions of OpenOrbis' libc.a a PS4 program linked, of those that are only musl stubs
returning ENOSYS (a body of a few instructions that stores 78 in errno). Such a function links
fine and fails at run time, so every one a program pulls in is listed for a verdict (an unused
path, or a definition in compat/ps4_compat.c).

  python3 stubs.py list LIBC_A OUT               writes the stub names of LIBC_A, one per line
  python3 stubs.py check STUBS WHY_EXTRACT ELF   prints the stubs the link took from libc.a that
                                                 the program's code refers to
"""
import re
import subprocess
import sys


def list_stubs(libc_a, out):
    dis = subprocess.run(["llvm-objdump", "-d", "--no-show-raw-insn", libc_a],
                         capture_output=True, text=True, check=True).stdout
    names = []
    for f in re.split(r"\n(?=[0-9a-f]{16} <)", dis):
        m = re.match(r"[0-9a-f]{16} <([^>]+)>:", f)
        if not m:
            continue
        insns = [l for l in f.split("\n")[1:] if re.match(r"\s+[0-9a-f]+:\s", l)]
        if len(insns) <= 8 and any("$0x4e, (%rax)" in l or "$0x4e,(%rax)" in l for l in insns):
            names.append(m.group(1))
    with open(out, "w") as fh:
        fh.write("\n".join(sorted(set(names))) + "\n")


def check(stubs, why, elf):
    known = set(open(stubs).read().split())
    # Kept and reached: some instruction of the program refers to it (a call, a jump, an
    # address taken). musl's objects have no function sections, so a pulled-in stub can stay
    # in the program after --gc-sections without anything calling it.
    dis = subprocess.run(["llvm-objdump", "-d", "--no-show-raw-insn", elf],
                         capture_output=True, text=True, check=True).stdout
    kept = set()
    for line in dis.splitlines():
        if re.match(r"\s+[0-9a-f]+:\s", line):
            for m in re.finditer(r"<([^>+]+)(?:\+0x[0-9a-f]+)?>", line):
                kept.add(m.group(1))
    used = set()
    for line in open(why):
        parts = line.rstrip("\n").split("\t")
        if len(parts) == 3 and "libc.a(" in parts[1] and parts[2] in known and parts[2] in kept:
            used.add(parts[2])
    for name in sorted(used):
        print(name)


if __name__ == "__main__":
    if sys.argv[1] == "list":
        list_stubs(sys.argv[2], sys.argv[3])
    else:
        check(sys.argv[2], sys.argv[3], sys.argv[4])
