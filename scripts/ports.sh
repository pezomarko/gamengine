# Sourced by every script here that listens on ports of its own: the one place that draws
# them. Until 2026-12-26 each gate took `20000 + RANDOM % 20000` and asked nobody. From 32768
# up the ports are the system's, lent to every outgoing connection (36 of 100 draws fell
# there), and below it a play stack or another gate may stand: a hub that met one ended with
# "Address already in use" and its gate was red. scripts/check-scripts.sh holds the scripts
# to this file, and its self-test draws here beside ports that are held.

PORTS_FROM=20000; PORTS_TO=32000 # the first and the last that are ever handed out
PORTS_DRAWN=" "                  # what this run has taken: it may not listen there yet

# draw_ports NAME [N]: sets NAME to the first of N ports in a row (1 when left out) on which
# nobody listens, over TCP or UDP and at any address. Not to be called in `$(...)`: what was
# drawn would be forgotten. Without such ports, or without `ss` to ask, the run ends here.
draw_ports() { # NAME [N]
  local _n="${2:-1}" _held _first _try _p
  _held="$(ss -Hltun)" || { echo "FAIL: draw_ports: \`ss\` (iproute2) does not say which ports are held"; exit 1; }
  _held=" $(awk '{ sub(/.*:/, "", $5); print $5 }' <<<"$_held" | tr '\n' ' ')$PORTS_DRAWN"
  for ((_try = 1; _try <= 1000; _try++)); do
    _first=$((PORTS_FROM + RANDOM % (PORTS_TO - PORTS_FROM + 2 - _n)))
    for ((_p = _first; _p < _first + _n; _p++)); do
      [[ "$_held" != *" $_p "* ]] || continue 2
    done
    for ((_p = _first; _p < _first + _n; _p++)); do PORTS_DRAWN+="$_p "; done
    printf -v "$1" %s "$_first"
    return 0
  done
  echo "FAIL: draw_ports: no $_n free ports in a row between $PORTS_FROM and $PORTS_TO in 1000 draws"
  exit 1
}
