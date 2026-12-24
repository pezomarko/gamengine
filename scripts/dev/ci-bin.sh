#!/usr/bin/env bash
# The release binaries GitHub built, instead of building them here (docs/BUILDING.md,
# "CI's binaries"). The fast lane keeps three artifacts of every push for three days: the
# native client, the servers and tools of a stage, and the browser builds as they are served.
#
#   scripts/dev/ci-bin.sh WHAT DIR [client] [servers] [web]
#       WHAT: a pull request's number, a pushed branch, a pushed commit, or HEAD.
#       DIR: made when there is something to put in it; one commit's binaries and no other's. Best is
#       target/ci-SOMETHING of the checkout whose maps and content are to be played
#       (stage.sh plays DIR/../..'s, and this checkout's when there are none there).
#       client, servers, web: only those (default: all three).
#
#   DIR/gm-client, gm-hub, gm-ingest-worker, gm-server, gm-bot, gm-tools, web/,
#   examples/clipboard (the screens gate runs it) and
#   DIR/BUILT-FROM: `built` the commit they are of, `head` the commit asked for, `run`.
#   A pull request is built merged with the main of that moment: `built` is then that
#   merge and `into` the main in it.
#
#   scripts/dev/stage.sh up|run|journey|web --slot S --bin DIR ...
#
# Exit: 0 all there; 1 refused or failed; 2 usage; 3 not built yet (ask again); 4 GitHub
# has none (expired, the job failed, or the run is older than the artifacts).
set -euo pipefail
R="$(cd "$(dirname "$0")/../.." && pwd)"
SERVERS=(gm-hub gm-ingest-worker gm-server gm-bot gm-tools examples/clipboard)

say() { echo "ci-bin: $*"; }
die() { local rc=$1; shift; echo "ci-bin: $*" >&2; exit "$rc"; }
[[ $# -ge 2 ]] || { sed -n '2,22p' "$0"; exit 2; }
what="$1"; dir="$2"; shift 2
parts=("$@"); [[ ${#parts[@]} -gt 0 ]] || parts=(client servers web)
for p in "${parts[@]}"; do
  case "$p" in client|servers|web) ;; *) die 2 "$p: not client, servers or web" ;; esac
done
[[ "$what" == HEAD ]] && what="$(git rev-parse HEAD)"
dir="$(realpath -m -- "$dir")"
cd "$R" # gh reads the repository from here

short() { echo "${1:0:9}"; }
field() { if [[ -f "$1" ]]; then sed -n "s/^$2 //p" "$1" | head -1; fi; } # FILE KEY
here() { # PART: whether DIR has all of it
  local b
  case "$1" in
    client) [[ -x "$dir/gm-client" ]] ;;
    web) [[ -s "$dir/web/index.html" ]] ;;
    servers) for b in "${SERVERS[@]}"; do [[ -x "$dir/$b" ]] || return 1; done ;;
  esac
}

# The commit asked for.
if [[ "$what" =~ ^[0-9]{1,6}$ ]]; then
  head="$(gh pr view "$what" --json headRefOid -q .headRefOid)" || die 1 "no pull request $what"
else
  ref="${what#origin/}"
  head="$(gh api "repos/{owner}/{repo}/commits/${ref//\//%2F}" -q .sha 2>/dev/null)" \
    || die 1 "GitHub knows no commit or branch '$what' (pushed?)"
fi

# One directory, one commit.
mixed() { die 1 "$dir holds the binaries of $1, not of $2: give another directory"; }
if [[ -e "$dir/BUILT-FROM" ]]; then
  was="$(field "$dir/BUILT-FROM" head)"
  [[ "$was" == "$head" ]] || mixed "$(short "$was")" "$(short "$head")"
else
  for b in gm-client "${SERVERS[@]}" web; do
    [[ -e "$dir/$b" ]] && die 1 "$dir has a $b that did not come from here (no BUILT-FROM): give another directory"
  done
fi

# The newest run of the fast lane on that commit that has what is wanted. It need not have
# ended: an artifact is there as soon as its own job is done, minutes before the tests are.
runs="$(gh api "repos/{owner}/{repo}/actions/workflows/ci.yml/runs?head_sha=$head&per_page=20" -q '.workflow_runs[].id')"
[[ -n "$runs" ]] || die 3 "no run of ci on $(short "$head") yet (a push takes a moment; a branch without a pull request gets none)"
run=""
for id in $runs; do
  kept="$(gh api "repos/{owner}/{repo}/actions/runs/$id/artifacts?per_page=100" -q '.artifacts[] | select(.expired | not) | .name')"
  run="$id"
  for p in "${parts[@]}"; do [[ $'\n'"$kept"$'\n' == *$'\n'"$p-$head"$'\n'* ]] || run=""; done
  [[ -n "$run" ]] && break
done

# None has: what became of each missing one in the newest run.
if [[ -z "$run" ]]; then
  id="${runs%%$'\n'*}"; rc=3
  url="$(gh api "repos/{owner}/{repo}/actions/runs/$id" -q .html_url)"
  all="$(gh api "repos/{owner}/{repo}/actions/runs/$id/artifacts?per_page=100" -q '.artifacts[] | [.name, .expired, .expires_at] | @tsv')"
  jobs="$(gh api "repos/{owner}/{repo}/actions/runs/$id/jobs?per_page=100" -q '.jobs[] | [.id, .status, (.conclusion // "-"), .name] | @tsv')"
  [[ "$jobs" == *$'\t'"sizes "* ]] || die 3 "$(short "$head"): its run has only begun: ask again in a minute. $url"
  [[ "$jobs" == *$'\t'"release servers "* ]] \
    || die 4 "$(short "$head"): its run is of a ci.yml older than the artifacts: merge origin/main and push. $url"
  for p in "${parts[@]}"; do
    line="$(awk -F'\t' -v n="$p-$head" '$1 == n' <<<"$all")"
    [[ "$line" == *$'\tfalse\t'* ]] && { say "$p: there"; continue; }
    job="sizes "; [[ "$p" == servers ]] && job="release servers "
    IFS=$'\t' read -r jid status ended _ < <(awk -F'\t' -v n="$job" 'index($4, n) == 1' <<<"$jobs") || status=missing
    if [[ -n "$line" && "$status" == completed ]]; then
      say "$p: expired on ${line##*$'\t'}. Push again, or build it there again: gh run rerun --job $jid"; rc=4
    elif [[ "$status" != completed ]]; then
      say "$p: not built yet, its job is $status: ask again when it is done"
    elif [[ "$ended" == success ]]; then
      say "$p: its job is green and kept nothing (the upload failed): gh run rerun --job $jid"; rc=4
    elif [[ "$ended" == cancelled ]]; then
      say "$p: its job was cancelled (a newer push?): ask for that one, or build it there again: gh run rerun $id"; rc=4
    else
      say "$p: its job ended in $ended: nothing was kept (gh run view --job $jid --log-failed)"; rc=4
    fi
  done
  die $rc "$(short "$head"): not everything asked for is there. $url"
fi

mkdir -p "$dir"
tmp="$(mktemp -d "$dir/.ci-bin.XXXXXX")"
trap 'rm -r -- "$tmp"' EXIT
built=""
for p in "${parts[@]}"; do
  here "$p" && continue
  gh run download "$run" -n "$p-$head" -D "$tmp/$p" || die 1 "the download of $p failed"
  b="$(field "$tmp/$p/BUILT-FROM" built)"
  [[ "$b" =~ ^[0-9a-f]{40}$ && "$(field "$tmp/$p/BUILT-FROM" head)" == "$head" ]] || die 1 "$p does not say it was built from $head"
  # (Two runs on one head are two merges with main when main moved between them.)
  was="$(field "$dir/BUILT-FROM" built)"
  for other in "$built" "$was"; do [[ -z "$other" || "$other" == "$b" ]] || mixed "$(short "$other")" "$(short "$b")"; done
  built="$b"
done
[[ -n "$built" ]] || { built="$(field "$dir/BUILT-FROM" built)"; say "all there already"; }

# The commit itself, to say what main is in it and to hold its maps and content against ours.
into=""; fetched=0
git fetch -q --no-tags origin "$built" 2>/dev/null && fetched=1
[[ "$fetched" == 1 && "$built" != "$head" ]] && into="$(git rev-parse "$built^1")"

# The name first, then the files: a download that is interrupted here is not a nameless one.
if [[ ! -e "$dir/BUILT-FROM" ]]; then
  {
    echo "built $built"; echo "head $head"; [[ -z "$into" ]] || echo "into $into"
    echo "run $(gh api "repos/{owner}/{repo}/actions/runs/$run" -q .html_url)"
  } >"$tmp/BUILT-FROM"
  mv "$tmp/BUILT-FROM" "$dir/BUILT-FROM"
fi
for p in "${parts[@]}"; do
  [[ -d "$tmp/$p" ]] || continue
  if [[ "$p" == web ]]; then mv "$tmp/web" "$dir/web"; continue; fi
  names=(gm-client); [[ "$p" == servers ]] && names=("${SERVERS[@]}")
  for b in "${names[@]}"; do chmod +x "$tmp/$p/$b"; mkdir -p "$(dirname "$dir/$b")"; mv -f "$tmp/$p/$b" "$dir/$b"; done
done
for p in "${parts[@]}"; do here "$p" || die 1 "$p is not whole in $dir"; done

say "${parts[*]} of $(short "$head")$([[ -z "$into" ]] || echo " merged with main $(short "$into")") in $dir ($(du -sh "$dir" | cut -f1))"
assets="$R"; [[ -d "$dir/../../assets/maps" ]] && assets="$(cd "$dir/../.." && pwd)"
if [[ "$fetched" == 0 ]]; then
  say "could not fetch $(short "$built"): whether its maps and content are those of $assets was not checked"
elif ! git -C "$assets" diff --quiet "$built" -- assets; then
  say "NOTE: the maps, content or words these were built with are not those of $assets, which a stage will play:"
  git -C "$assets" diff --stat "$built" -- assets | tail -1
  if [[ -n "$into" ]]; then say "  on the pull request's branch: git merge $(short "$into") makes them the same"
  else say "  check out $(short "$built") there, or put the binaries under a checkout of it"; fi
fi
