#!/usr/bin/env bash
# Writes a patch of the series: the differences of FILE... between a pristine tree and a working
# copy, with a/ and b/ paths, after a header of the patch's reason (the text on stdin). Used while
# writing patches; the build only applies them (apply.sh).
#   ps4/rust/patches/diff.sh PRISTINE WORKING OUT.patch FILE... < reason.txt
set -euo pipefail
pristine="$1" working="$2" out="$3"
shift 3
{
  cat
  echo
  for f in "$@"; do
    diff -u --label "a/$f" --label "b/$f" "$pristine/$f" "$working/$f" || [[ $? == 1 ]]
  done
} > "$out"
echo "diff.sh: $out ($(grep -c '^@@' "$out") hunks)"
