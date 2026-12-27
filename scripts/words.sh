# shellcheck shell=bash
# Sourced by a gate whose step is about WORDS: a sentence a person reads is the table's
# (assets/words/en.toml, docs/WORDS.md), and a gate that looks for one asks for it by its key.
# Typed again in the script it is a second copy, and the day somebody rewords the first the gate
# says that a zone is silent which had only been given better words (the people gate, main
# ef725694, 2026-12-25).
#
#   words_of KEY [NAME=VALUE...]   the sentence of a key (`said.trials_for_one.text`), its
#                                  {NAME}s filled. Nothing, a line on stderr and status 1 for a
#                                  key the table does not have or a {NAME} nobody filled.
words_of() {
  local key="$1" section field text pair; shift
  section="${key%.*}"; field="${key##*.}"
  # (A row is `field = "text"`, with its remark behind it; a quote inside is escaped.)
  text="$(awk -v section="[$section]" -v field="$field" '
    /^\[/ { here = ($1 == section); next }
    here && $1 == field && $2 == "=" {
      sub(/^[^"]*"/, "")
      if (match($0, /^([^"\\]|\\.)*"/)) { $0 = substr($0, 1, RLENGTH - 1); gsub(/\\"/, "\""); print; exit }
    }' "${WORDS:-assets/words/en.toml}")"
  for pair in "$@"; do text="${text//"{${pair%%=*}}"/${pair#*=}}"; done
  if [[ -z "$text" || "$text" == *"{"*"}"* ]]; then
    echo "words_of: the words table says nothing for $key${text:+ (still to fill: $text)}" >&2
    return 1
  fi
  printf '%s\n' "$text"
}
