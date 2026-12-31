#!/usr/bin/env bash
# Makes the PS4's sources from pristine ones and the patch series (ps4/rust/README.md):
#   OUT/library          the nightly's rust-src library/ with patches/std/*.patch
#   OUT/crates/NAME-VER  each crate of patches/crates/NAME-VER.patch, from crates.io (checksum in
#                        patches/crates/SHA256SUMS), with that patch
# Runs in the image (ps4/rust/run.sh), which has the pinned nightly's rust-src. The result is
# built from, never edited: change a patch and run this again. OUT is replaced whole.
#   ps4/rust/patches/apply.sh [OUT]       OUT default /work/src
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-/work/src}"
dl=/work/dl
sysroot="$(rustc --print sysroot)"
new="$out.new"
rm -rf "$new"
mkdir -p "$new/crates" "$dl"

cp -r "$sysroot/lib/rustlib/src/rust/library" "$new/library"
# Every file is changed by one patch only (the patches are diffs against the pristine tree).
dup="$(grep -h '^+++ b/' "$here"/std/*.patch | sort | uniq -d)"
[[ -z "$dup" ]] || { echo "apply.sh: files in more than one patch: $dup" >&2; exit 1; }
for p in "$here"/std/*.patch; do
  patch -d "$new/library" -p1 -s -N --batch --no-backup-if-mismatch < "$p" || { echo "apply.sh: $p does not apply" >&2; exit 1; }
  echo "apply.sh: std: $(basename "$p")"
done

for p in "$here"/crates/*.patch; do
  crate="$(basename "$p" .patch)"            # e.g. libc-0.2.185
  name="${crate%-*}" version="${crate##*-}"
  file="$dl/$crate.crate"
  want="$(awk -v f="$crate.crate" '$2 == f { print $1 }' "$here/crates/SHA256SUMS")"
  [[ -n "$want" ]] || { echo "apply.sh: no checksum for $crate in SHA256SUMS" >&2; exit 1; }
  if [[ ! -f "$file" ]]; then
    curl -fsSL --retry 3 -o "$file.part" "https://static.crates.io/crates/$name/$name-$version.crate"
    mv "$file.part" "$file"
  fi
  got="$(sha256sum "$file" | cut -d' ' -f1)"
  [[ "$got" == "$want" ]] || { echo "apply.sh: $file has sha256 $got, want $want" >&2; exit 1; }
  tar -xzf "$file" -C "$new/crates"
  patch -d "$new/crates/$crate" -p1 -s -N --batch --no-backup-if-mismatch < "$p" || { echo "apply.sh: $p does not apply" >&2; exit 1; }
  echo "apply.sh: crate: $crate"
done

rm -rf "$out"
mv "$new" "$out"
echo "apply.sh: sources in $out"
