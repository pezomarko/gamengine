#!/usr/bin/env bash
# Makes stage 2's patched crates (ps4/gpu/README.md): for each patches/crates/NAME-VER.patch, the
# crate from crates.io (checksum in patches/crates/SHA256SUMS, the one Cargo.lock records) with
# that patch, in OUT/crates/NAME-VER. Stage 1's own sources (std, libc) are made by
# ps4/rust/patches/apply.sh into /work/src; these go beside them. The result is built from, never
# edited: change a patch and run this again. OUT is replaced whole. Runs in the image
# (ps4/gpu/run.sh).
#   ps4/gpu/patches/apply.sh [OUT]       OUT default /work/gpu-src
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:-/work/gpu-src}"
dl=/work/dl
new="$out.new"
rm -rf "$new"
mkdir -p "$new/crates" "$dl"
for p in "$here"/crates/*.patch; do
  crate="$(basename "$p" .patch)"            # e.g. wgpu-hal-30.0.1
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
