#!/usr/bin/env bash
# The play stack (scripts/dev/play.sh) on a Hetzner Cloud server, for friends over the
# internet, the browser first (docs/BUILDING.md "The public instance"): the page is served
# over https at a real name (Caddy, a Let's Encrypt certificate), and the hub's and the
# zones' WebTransport endpoints use the same certificate under the same name (WEB.md 2.2),
# so nothing expires in thirteen days. The server runs `play.sh run --public NAME` as the
# user gm from /home/gm/gamengine, with a private Postgres, under a systemd unit that
# starts it at boot and again when a process of it dies; timers copy Caddy's certificate
# when it is renewed and dump the database every night; a Cloud Firewall lets in the web,
# the game's ports and ssh (keys only).
#
#   scripts/dev/cloud.sh up                 create the server (cx23 in nbg1, Debian 13), point the name at it, wait for ssh
#   scripts/dev/cloud.sh deploy [--no-build] the static binaries, the browser build, the assets and play.sh to the server;
#                                           a dump of the database, then the units, the firewall and the restart (the database is kept)
#   scripts/dev/cloud.sh status             the server and its firewall at Hetzner; the units, the certificate, the last
#                                           backup, play.sh status and the accounts on it; the page from here
#   scripts/dev/cloud.sh logs [NAME]        tail a log of the stack (hub, town, arena, dungeon, http, run, keeper ...)
#   scripts/dev/cloud.sh ssh [CMD...]       a shell on the server (root)
#   scripts/dev/cloud.sh play ARGS...       play.sh on the server as gm (give NAME, gm EMAIL, revive, spar)
#   scripts/dev/cloud.sh restart            stop the stack in order and start it again (systemctl restart gamengine-play)
#   scripts/dev/cloud.sh backup [DIR]       dump the database now and copy the dump here (default ~/.local/share/gamengine/cloud-backups)
#   scripts/dev/cloud.sh firewall           make the Cloud Firewall or set its rules, and put the server behind it
#   scripts/dev/cloud.sh down               copy a dump here, then delete the server with everything on it (the name, the
#                                           firewall and the tokens stay; Hetzner bills a stopped server in full)
#
# Tokens (never committed): the Cloud project's in $GM_HCLOUD_TOKEN_FILE (default
# ~/.config/gamengine/hcloud-token), the DNS zone's in $GM_DNS_TOKEN_FILE (default
# ~/.config/gamengine/dns-token); HCLOUD_TOKEN and GM_DNS_TOKEN in the environment win.
# The server is NAME ($GM_CLOUD_HOST, default game.nimbus-development.hr) in the zone
# $GM_CLOUD_ZONE (its name); SSH as root with the key named $GM_CLOUD_SSH_KEY at Hetzner.
set -u
R="$(cd "$(dirname "$0")/../.." && pwd)"
HOST="${GM_CLOUD_HOST:-game.nimbus-development.hr}"
ZONE="${GM_CLOUD_ZONE:-nimbus-development.hr}"
SERVER="${GM_CLOUD_SERVER:-gamengine-play}"
TYPE="${GM_CLOUD_TYPE:-cx23}"       # the cheapest: 2 vCPU, 4 GB, 40 GB, about 7 EUR a month, billed by the hour
LOCATION="${GM_CLOUD_LOCATION:-nbg1}"
IMAGE="${GM_CLOUD_IMAGE:-debian-13}"
SSH_KEY="${GM_CLOUD_SSH_KEY:-pezo@archlinux}"
FIREWALL="${GM_CLOUD_FIREWALL:-gamengine-play}"
PORT=24500                          # play.sh's first port on the server (its default): the hub's two and the zones' six follow
GD=/home/gm/.local/share/gamengine/play   # play.sh's directory there
BACKUPS=/home/gm/backups            # nightly/, deploy/ and manual/ dumps there
API=https://api.hetzner.cloud/v1
S="${GM_CLOUD_SCRATCH:-${TMPDIR:-/tmp}/gamengine-cloud}"; mkdir -p "$S"

token() {
  local f="${GM_HCLOUD_TOKEN_FILE:-$HOME/.config/gamengine/hcloud-token}"
  [[ -n "${HCLOUD_TOKEN:-}" ]] && { echo "$HCLOUD_TOKEN"; return; }
  [[ -s "$f" ]] && { tr -d '\n' <"$f"; return; }
  echo "no Hetzner token: HCLOUD_TOKEN or $f" >&2; exit 1
}
dns_token() {
  local f="${GM_DNS_TOKEN_FILE:-$HOME/.config/gamengine/dns-token}"
  [[ -n "${GM_DNS_TOKEN:-}" ]] && { echo "$GM_DNS_TOKEN"; return; }
  [[ -s "$f" ]] && { tr -d '\n' <"$f"; return; }
  echo "no DNS token: GM_DNS_TOKEN or $f" >&2; exit 1
}
# api METHOD PATH [JSON]: the Cloud API with the project's token; dns_api the same with the zone's.
# (The token goes to curl in a file of headers that is a pipe, not on its command line.)
api() { local t; t="$(token)" || exit 1; curl -sS -X "$1" -H @<(printf 'Authorization: Bearer %s\n' "$t") -H "Content-Type: application/json" ${3:+-d "$3"} "$API$2"; }
dns_api() { local t; t="$(dns_token)" || exit 1; curl -sS -X "$1" -H @<(printf 'Authorization: Bearer %s\n' "$t") -H "Content-Type: application/json" ${3:+-d "$3"} "$API$2"; }
j() { python3 -c "import json,sys; d=json.load(sys.stdin); print($1)"; }
# jq-less picks: a server's record by name, its address.
server_json() { api GET "/servers?name=$SERVER" | j 'json.dumps(d["servers"][0]) if d["servers"] else ""'; }
server_ip() { api GET "/servers?name=$SERVER" | j '(d["servers"][0]["public_net"]["ipv4"] or {}).get("ip","") if d["servers"] else ""'; }
ssh_root() { ssh -o StrictHostKeyChecking=accept-new -o ConnectTimeout=10 "root@$HOST" "$@"; }
# A script run on the server as root with arguments, from a file there (so that no command
# of it reads the rest of it as its input).
remote() {
  local script=$1; shift
  ssh_root "f=\$(mktemp) && cat >\"\$f\" && bash \"\$f\" $* </dev/null; rc=\$?; rm -f \"\$f\"; exit \$rc" <<<"$script"
}
# play.sh on the server, as gm.
as_gm() { ssh_root "runuser -u gm -- env PATH=/usr/lib/postgresql/17/bin:\$PATH /home/gm/gamengine/scripts/dev/play.sh $*"; }

# The Cloud Firewall (free): the web (80 and 443, and 443/udp for HTTP/3), the game (the
# hub's QUIC and WebTransport ports and the three zones' two each, all UDP: the page's own
# server is behind Caddy and Postgres listens on a socket), ssh from anywhere (the
# director's address is not fixed; sshd takes keys only) and ping. Made once, its rules set
# again at every call, the server put behind it.
firewall() {
  local id fid rules out
  id="$(server_json | j 'd["id"]')"; [[ -n "$id" ]] || { echo "no server $SERVER"; exit 1; }
  rules="$(python3 -c '
import json,sys
port=int(sys.argv[1]); everyone=["0.0.0.0/0","::/0"]
rule=lambda proto,ports,what: dict({"direction":"in","protocol":proto,"source_ips":everyone,"description":what}, **({"port":ports} if ports else {}))
print(json.dumps([rule("tcp","22","ssh (keys only)"), rule("tcp","80","http: the redirect and the certificate"),
  rule("tcp","443","https: the page"), rule("udp","443","https over QUIC"),
  rule("udp","%d-%d" % (port, port+7),"the game: hub and zones, QUIC and WebTransport"), rule("icmp",None,"ping")]))' "$PORT")"
  fid="$(api GET "/firewalls?name=$FIREWALL" | j 'd["firewalls"][0]["id"] if d.get("firewalls") else ""')"
  if [[ -z "$fid" ]]; then
    out="$(api POST /firewalls "{\"name\":\"$FIREWALL\",\"labels\":{\"app\":\"gamengine\"},\"rules\":$rules,\"apply_to\":[{\"type\":\"server\",\"server\":{\"id\":$id}}]}")"
    echo "$out" | /usr/bin/grep -q '"firewall"' || { echo "$out"; exit 1; }
    echo "firewall $FIREWALL made, $SERVER behind it"
  else
    out="$(api POST "/firewalls/$fid/actions/set_rules" "{\"rules\":$rules}")"
    echo "$out" | /usr/bin/grep -q '"actions"' || { echo "$out"; exit 1; }
    if ! api GET "/firewalls/$fid" | j 'any(a.get("server",{}).get("id") == '"$id"' for a in d["firewall"]["applied_to"])' | /usr/bin/grep -q True; then
      out="$(api POST "/firewalls/$fid/actions/apply_to_resources" "{\"apply_to\":[{\"type\":\"server\",\"server\":{\"id\":$id}}]}")"
      echo "$out" | /usr/bin/grep -q '"actions"' || { echo "$out"; exit 1; }
    fi
    echo "firewall $FIREWALL: rules set, $SERVER behind it"
  fi
}

# The name's A record: made or moved to the address.
point_name() {
  local ip=$1 zone_id sub="${HOST%.$ZONE}"
  zone_id="$(dns_api GET "/zones?name=$ZONE" | j 'd["zones"][0]["id"] if d["zones"] else ""')"
  [[ -n "$zone_id" ]] || { echo "the zone $ZONE is not in the DNS token's project"; exit 1; }
  local body="{\"name\":\"$sub\",\"type\":\"A\",\"ttl\":120,\"records\":[{\"value\":\"$ip\"}]}"
  if dns_api GET "/zones/$zone_id/rrsets/$sub/A" | j '"records" in d.get("rrset",{})' | /usr/bin/grep -q True; then
    dns_api POST "/zones/$zone_id/rrsets/$sub/A/actions/set_records" "{\"records\":[{\"value\":\"$ip\"}]}" >/dev/null
  else
    dns_api POST "/zones/$zone_id/rrsets" "$body" >/dev/null
  fi
  echo "$HOST -> $ip"
}

# What the server runs at its first boot: a Postgres (its own cluster off: play.sh keeps
# one), Caddy for the page, rsync for deploy, the user gm.
CLOUD_INIT=$(cat <<'EOF'
#cloud-config
package_update: true
packages: [postgresql, caddy, rsync, curl, openssl]
runcmd:
  - systemctl disable --now postgresql
  - useradd -m -s /bin/bash gm || true
  - touch /var/lib/cloud/ready
EOF
)

up() {
  if [[ -n "$(server_ip)" ]]; then echo "the server $SERVER exists: $(server_ip)"; else
    local key_id; key_id="$(api GET "/ssh_keys?name=$(python3 -c "import urllib.parse,sys;print(urllib.parse.quote(sys.argv[1]))" "$SSH_KEY")" | j 'd["ssh_keys"][0]["id"] if d["ssh_keys"] else ""')"
    [[ -n "$key_id" ]] || { echo "no ssh key named $SSH_KEY at Hetzner"; exit 1; }
    local body; body="$(python3 -c '
import json,sys
print(json.dumps({"name":sys.argv[1],"server_type":sys.argv[2],"image":sys.argv[3],"location":sys.argv[4],
  "ssh_keys":[int(sys.argv[5])],"labels":{"app":"gamengine","env":"play"},"user_data":sys.stdin.read(),
  "public_net":{"enable_ipv4":True,"enable_ipv6":True}}))' "$SERVER" "$TYPE" "$IMAGE" "$LOCATION" "$key_id" <<<"$CLOUD_INIT")"
    local out; out="$(api POST /servers "$body")"
    echo "$out" | /usr/bin/grep -q '"server"' || { echo "$out"; exit 1; }
    echo "created $SERVER ($TYPE, $LOCATION, $IMAGE): $(echo "$out" | j 'd["server"]["public_net"]["ipv4"]["ip"]')"
  fi
  local ip; ip="$(server_ip)"
  point_name "$ip"
  ssh-keygen -R "$HOST" >/dev/null 2>&1; ssh-keygen -R "$ip" >/dev/null 2>&1
  echo -n "waiting for ssh and the first boot "
  for _ in $(seq 1 120); do
    ssh -o StrictHostKeyChecking=accept-new -o ConnectTimeout=5 "root@$ip" test -f /var/lib/cloud/ready 2>/dev/null && { echo " ready"; break; }
    echo -n .; sleep 5
  done
  # The name may lag the record: ssh by the address until it resolves.
  for _ in $(seq 1 60); do getent hosts "$HOST" | /usr/bin/grep -q "$ip" && break; sleep 5; done
  firewall
  echo "next:  $0 deploy"
}

# What deploy writes on the server and runs there (NAME PORT GD BACKUPS): the
# units, the certificate's copier, sshd's keys-only rule and the page's site; the old stack
# stopped in order before the units change, the new one started and waited for.
REMOTE_SETUP=$(cat <<'EOF'
set -eu
NAME=$1 PORT=$2 GD=$3 BACKUPS=$4
PLAY=/home/gm/gamengine/scripts/dev/play.sh
as_gm() { runuser -u gm -- env PATH=/usr/lib/postgresql/17/bin:/usr/local/bin:/usr/bin:/bin "$@"; }
chown -R gm:gm /home/gm/gamengine

# A dump before anything changes (the newest three deploys' are kept), while Postgres runs.
if as_gm pg_ctl -D "$GD/pg" status >/dev/null 2>&1; then
  dump="$(as_gm "$PLAY" backup "$BACKUPS/deploy" 3)" || { echo "$dump"; echo "no dump before the deploy: the stack is left as it runs"; exit 1; }
  echo "before the deploy: $dump"
elif [ -s "$GD/pg/PG_VERSION" ]; then
  echo "before the deploy: Postgres is down, NO dump taken"
fi
# The running stack stops under the unit it started with (its processes save).
systemctl stop gamengine-play 2>/dev/null || true

cat >/etc/systemd/system/gamengine-play.service <<UNIT
[Unit]
Description=gamengine play stack (scripts/dev/play.sh run)
After=network-online.target
Wants=network-online.target
StartLimitIntervalSec=0

[Service]
# play.sh run starts the stack and stays: it exits 1 when a process of the stack died
# (after stopping the rest), and this starts it again; a TERM is its orderly stop.
Type=simple
User=gm
WorkingDirectory=/home/gm/gamengine
Environment=PATH=/usr/lib/postgresql/17/bin:/usr/local/bin:/usr/bin:/bin
ExecStart=$PLAY run --public $NAME
Restart=on-failure
RestartSec=10
RestartSteps=5
RestartMaxDelaySec=300
KillMode=mixed
TimeoutStopSec=120

[Install]
WantedBy=multi-user.target
UNIT

# The certificate: Caddy keeps the name's (and renews it about a month before its end)
# where only caddy reads; the stack runs as gm. Root copies it into the play directory's
# tls/ (the key 0600 gm) and, when it is a new one and the stack runs, restarts the stack:
# the hub and the zones read their certificate at start only.
cat >/usr/local/sbin/gamengine-cert <<'CERT'
#!/bin/sh
# usage: gamengine-cert NAME PLAY_DIR [--no-restart]   (written by scripts/dev/cloud.sh)
set -eu
NAME=$1 TLS=$2/tls
crt=$(ls -t /var/lib/caddy/.local/share/caddy/certificates/*/"$NAME"/"$NAME".crt 2>/dev/null | head -1)
[ -n "$crt" ] || { echo "Caddy holds no certificate for $NAME yet"; exit 1; }
key=${crt%.crt}.key
if cmp -s "$crt" "$TLS/cert.pem" && cmp -s "$key" "$TLS/key.pem"; then echo "the stack has Caddy's certificate"; exit 0; fi
runuser -u gm -- mkdir -p "$TLS"; chmod 700 "$TLS"
install -o gm -g gm -m 600 "$key" "$TLS/key.pem.new"
install -o gm -g gm -m 644 "$crt" "$TLS/cert.pem.new"
mv "$TLS/key.pem.new" "$TLS/key.pem"; mv "$TLS/cert.pem.new" "$TLS/cert.pem"
echo "a new certificate for the stack: $(openssl x509 -in "$TLS/cert.pem" -noout -enddate)"
if [ "${3:-}" != --no-restart ] && systemctl is-active -q gamengine-play; then
  systemctl restart gamengine-play; echo "the stack restarted on it"
fi
CERT
chmod 755 /usr/local/sbin/gamengine-cert
cat >/etc/systemd/system/gamengine-cert.service <<UNIT
[Unit]
Description=gamengine: Caddy's renewed certificate to the play stack (restarts the stack on a new one)
[Service]
Type=oneshot
ExecStart=/usr/local/sbin/gamengine-cert $NAME $GD
UNIT
cat >/etc/systemd/system/gamengine-cert.timer <<UNIT
[Unit]
Description=gamengine: look for a renewed certificate every night
[Timer]
OnCalendar=*-*-* 03:40:00 UTC
Persistent=true
[Install]
WantedBy=timers.target
UNIT

# The nightly dump: seven days of them in $BACKUPS/nightly.
cat >/etc/systemd/system/gamengine-backup.service <<UNIT
[Unit]
Description=gamengine: dump the play database (seven nights kept)
[Service]
Type=oneshot
User=gm
Environment=PATH=/usr/lib/postgresql/17/bin:/usr/local/bin:/usr/bin:/bin
ExecStart=$PLAY backup $BACKUPS/nightly 7
UNIT
cat >/etc/systemd/system/gamengine-backup.timer <<UNIT
[Unit]
Description=gamengine: dump the play database every night
[Timer]
OnCalendar=*-*-* 03:10:00 UTC
Persistent=true
[Install]
WantedBy=timers.target
UNIT

# sshd takes keys only (the firewall lets ssh in from anywhere).
cat >/etc/ssh/sshd_config.d/00-gamengine.conf <<'SSHD'
# Keys only (scripts/dev/cloud.sh).
PasswordAuthentication no
KbdInteractiveAuthentication no
SSHD
sshd -t || { rm -f /etc/ssh/sshd_config.d/00-gamengine.conf; echo "sshd refuses the keys-only rule: taken back"; exit 1; }
systemctl reload ssh

cat >/etc/caddy/Caddyfile <<CADDY
$NAME {
    reverse_proxy 127.0.0.1:$((PORT + 10))
}
CADDY
systemctl reload-or-restart caddy
# (A new server: Caddy asks for the name's certificate now; it takes some seconds.)
for _ in $(seq 1 60); do /usr/local/sbin/gamengine-cert "$NAME" "$GD" --no-restart && break; sleep 3; done

systemctl daemon-reload
systemctl enable -q gamengine-play gamengine-cert.timer gamengine-backup.timer
systemctl restart gamengine-cert.timer gamengine-backup.timer
systemctl reset-failed gamengine-play 2>/dev/null || true
systemctl start gamengine-play
echo -n "waiting for the stack "
up=0
for _ in $(seq 1 150); do
  [ -s "$GD/web.pid" ] && as_gm "$PLAY" status 2>/dev/null | grep '^hub: up' >/dev/null && { up=1; echo " up"; break; }
  systemctl is-failed -q gamengine-play && break
  echo -n .; sleep 2
done
[ $up = 1 ] || { echo " NOT UP"; journalctl -u gamengine-play --no-pager -n 30; exit 1; }
EOF
)

# What status asks the server (NAME GD BACKUPS).
REMOTE_STATUS=$(cat <<'EOF'
NAME=$1 GD=$2 BACKUPS=$3
as_gm() { runuser -u gm -- env PATH=/usr/lib/postgresql/17/bin:/usr/local/bin:/usr/bin:/bin "$@"; }
down=""
for u in gamengine-play.service caddy.service ssh.service gamengine-cert.timer gamengine-backup.timer; do
  s="$(systemctl is-active "$u")"; [ "$s" = active ] || down="$down $u=$s"
done
restarts="$(systemctl show -p NRestarts --value gamengine-play)"
[ -z "$down" ] && echo "units: all five up (the stack since $(systemctl show -p ActiveEnterTimestamp --value gamengine-play), restarted by systemd $restarts times)" || echo "units: NOT UP:$down"
for u in gamengine-cert gamengine-backup; do
  [ "$(systemctl show -p Result --value $u.service)" = success ] || echo "units: the last run of $u FAILED (journalctl -u $u)"
done
sshd -T 2>/dev/null | grep -qi '^passwordauthentication no' && echo "ssh: keys only" || echo "ssh: PASSWORDS ARE TAKEN"
if [ -s "$GD/tls/cert.pem" ]; then
  end="$(openssl x509 -in "$GD/tls/cert.pem" -noout -enddate | cut -d= -f2)"
  days=$(( ($(date -d "$end" +%s) - $(date +%s)) / 86400 ))
  [ "$GD/pids" -nt "$GD/tls/cert.pem" ] && read="the stack started after it" || read="THE STACK STARTED BEFORE IT (restart)"
  echo "certificate: $(openssl x509 -in "$GD/tls/cert.pem" -noout -subject | sed 's/.*CN *= *//') until $end, $days days; $read"
else echo "certificate: NONE in $GD/tls"; fi
last="$(ls -t "$BACKUPS"/nightly/gm_play-*.dump 2>/dev/null | head -1)"
if [ -n "$last" ]; then
  echo "backup: nightly $(( ($(date +%s) - $(stat -c %Y "$last")) / 3600 )) h old, $(stat -c %s "$last") bytes, $(ls "$BACKUPS"/nightly/gm_play-*.dump | wc -l) kept ($last)"
else echo "backup: NO nightly dump yet in $BACKUPS/nightly (03:10 UTC)"; fi
last="$(ls -t "$BACKUPS"/*/*.dump "$BACKUPS"/*.dump 2>/dev/null | head -1)"
[ -n "$last" ] && echo "backup: the newest of any kind $(( ($(date +%s) - $(stat -c %Y "$last")) / 3600 )) h old ($last)"
echo "build: $(cat /home/gm/gamengine/BUILD 2>/dev/null || echo unknown)"
as_gm /home/gm/gamengine/scripts/dev/play.sh status
q() { as_gm psql -h "$GD/pgsock" -p 54330 -U gm -d gm_play -Atc "$1" 2>/dev/null; }
echo "accounts: $(q "select count(*) from accounts") with $(q "select count(*) from characters") characters; not the stack's bots: $(q "select count(*) from accounts where email not like '%@bots.test'") with $(q "select count(*) from characters c join accounts a on a.id = c.account_id where a.email not like '%@bots.test'")"
echo "people: $(pgrep -u gm -c gm-bot) bot processes; disk $(df -h --output=pcent / | tail -1 | tr -d ' ') used, logs $(du -sh "$GD/log" | cut -f1)"
EOF
)

deploy() {
  local build=1; [[ "${1:-}" == --no-build ]] && build=0
  local ip; ip="$(server_ip)"; [[ -n "$ip" ]] || { echo "no server: $0 up first"; exit 1; }
  if [[ $build == 1 ]]; then
    echo "== the static binaries (x86_64-unknown-linux-musl) =="
    CC_x86_64_unknown_linux_musl="${CC_x86_64_unknown_linux_musl:-gcc}" \
      cargo build --release --target x86_64-unknown-linux-musl -p gm-hub -p gm-ingest -p gm-server -p gm-bot || exit 1
    echo "== the browser build =="
    "$R/scripts/build-web.sh" || exit 1
  fi
  local M="$R/target/x86_64-unknown-linux-musl/release"
  for b in gm-hub gm-ingest-worker gm-server gm-bot; do [[ -x "$M/$b" ]] || { echo "missing $M/$b: deploy without --no-build"; exit 1; }; done
  [[ -s "$R/target/web/index.html" ]] || { echo "no browser build: scripts/build-web.sh"; exit 1; }
  echo "== the tree to $HOST =="
  local T="$S/tree"; rm -rf "$T"; mkdir -p "$T/scripts/dev" "$T/target/release" "$T/target/web"
  cp "$R/scripts/dev/play.sh" "$T/scripts/dev/"
  cp "$M"/gm-hub "$M"/gm-ingest-worker "$M"/gm-server "$M"/gm-bot "$T/target/release/"
  cp -r "$R/assets" "$T/assets"; rm -rf "$T/assets/maps/src" "$T"/assets/maps/built/*.prt
  for f in index.html boot.js gm-client-webgpu.js gm-client-webgpu_bg.wasm gm-client-webgl.js gm-client-webgl_bg.wasm; do cp "$R/target/web/$f" "$T/target/web/"; done
  cp -r "$R/target/web/assets" "$T/target/web/assets"
  echo "$(git -C "$R" describe --always --dirty --abbrev=10 2>/dev/null) deployed $(date -u +%FT%TZ)" >"$T/BUILD"
  # The build that runs is kept beside the new one, with its unit (the way back: docs/BUILDING.md).
  ssh_root 'cd /home/gm && { [ ! -d gamengine/target ] || { rsync -a --delete gamengine/ gamengine.prev/ && cp /etc/systemd/system/gamengine-play.service gamengine.prev/; }; }' || { echo "the running build could not be kept: nothing changed"; exit 1; }
  rsync -az --delete -e "ssh -o StrictHostKeyChecking=accept-new" "$T/" "root@$ip:/home/gm/gamengine/" || exit 1
  echo "== the firewall =="
  firewall
  echo "== the dump, the units, the restart =="
  remote "$REMOTE_SETUP" "$HOST" "$PORT" "$GD" "$BACKUPS" || { echo "the deploy did not finish on the server"; exit 1; }
  echo
  status
  echo
  echo "play:  https://$HOST/   (the page's form registers and logs in)"
}

status() {
  local sj; sj="$(server_json)"
  [[ -n "$sj" ]] || { echo "no server $SERVER"; return; }
  # (The API named a server's place under "datacenter" until 2026; "location" now.)
  echo "$sj" | j '"%s: %s %s %s %s" % (d["name"], d["status"], d["server_type"]["name"], (d.get("location") or (d.get("datacenter") or {}).get("location") or {}).get("name", "?"), d["public_net"]["ipv4"]["ip"])'
  local id; id="$(echo "$sj" | j 'd["id"]')"
  api GET "/firewalls?name=$FIREWALL" | python3 -c '
import json, sys
found = json.load(sys.stdin).get("firewalls") or []
if not found:
    print("firewall: NONE (scripts/dev/cloud.sh firewall)"); sys.exit()
f = found[0]
behind = any(a.get("server", {}).get("id") == int(sys.argv[1]) for a in f["applied_to"])
rules = " ".join("%s/%s" % (r.get("port") or "any", r["protocol"]) for r in f["rules"] if r["direction"] == "in")
print("firewall: %s lets in %s; %s" % (f["name"], rules, "the server is behind it" if behind else "THE SERVER IS NOT BEHIND IT"))' "$id"
  remote "$REMOTE_STATUS" "$HOST" "$GD" "$BACKUPS" 2>/dev/null || echo "ssh: the server did not answer"
  curl -sS -o /dev/null -w "page https://$HOST/: HTTP %{http_code}\n" --max-time 10 "https://$HOST/" || true
  # What the hub's WebTransport port serves, asked from here over QUIC (openssl 3.2 and later).
  local end
  end="$(timeout 10 openssl s_client -quic -alpn h3 -connect "$HOST:$((PORT + 1))" -servername "$HOST" </dev/null 2>/dev/null | openssl x509 -noout -enddate 2>/dev/null | cut -d= -f2)"
  if [[ -z "$end" ]]; then echo "hub over WebTransport ($HOST:$((PORT + 1))/udp): NOT ANSWERED from here (or this openssl has no QUIC)"
  elif [[ "$(date -d "$end" +%s)" -lt "$(date +%s)" ]]; then echo "hub over WebTransport ($HOST:$((PORT + 1))/udp): its certificate ENDED $end: no browser gets in"
  else echo "hub over WebTransport ($HOST:$((PORT + 1))/udp): answers with a certificate until $end"; fi
}

logs() { local n=${1:-hub}; ssh_root "tail -n 40 $GD/log/$n.log"; }
play() { as_gm "$@"; }
restart() { ssh_root "systemctl restart gamengine-play && sleep 20 && systemctl --no-pager --lines=0 status gamengine-play | sed -n '1,3p'"; }

# A dump now, and here: the server's nightly dumps die with the server (they are for a bad
# deploy or a bad day), a copy on this machine does not.
backup() {
  local to="${1:-$HOME/.local/share/gamengine/cloud-backups}" line f
  line="$(as_gm backup "$BACKUPS/manual" 7)" || { echo "$line"; exit 1; }
  f="${line%% *}"; [[ "$f" == "$BACKUPS"/manual/*.dump ]] || { echo "$line"; exit 1; }
  mkdir -p "$to"; chmod 700 "$to"
  scp -q -o StrictHostKeyChecking=accept-new "root@$HOST:$f" "$to/" || exit 1
  echo "$to/$(basename "$f") $(stat -c %s "$to/$(basename "$f")") bytes"
}

down() {
  local sj; sj="$(server_json)"; [[ -n "$sj" ]] || { echo "no server $SERVER"; return; }
  local id; id="$(echo "$sj" | j 'd["id"]')"
  # Every account and character is on that disk: no copy here, no delete.
  backup || { echo "no dump could be copied here: the server is NOT deleted"; exit 1; }
  ssh_root "systemctl stop gamengine-play" 2>/dev/null || true
  api DELETE "/servers/$id" | /usr/bin/grep -q '"action"' && echo "deleted $SERVER ($id); the name $HOST still points at its old address"
}

case "${1:-}" in
  up) up ;;
  deploy) shift; deploy "$@" ;;
  status) status ;;
  logs) shift; logs "$@" ;;
  ssh) shift; ssh_root "$@" ;;
  play) shift; play "$@" ;;
  restart) restart ;;
  backup) shift; backup "$@" ;;
  firewall) firewall ;;
  down) down ;;
  *) sed -n '2,30p' "$0"; exit 2 ;;
esac
