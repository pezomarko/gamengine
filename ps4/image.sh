#!/usr/bin/env bash
# Builds the PS4 build image (ps4/docker/Dockerfile, docs/PS4.md 2) and tags it $PS4_IMAGE
# (ps4kit:1). PacBrew's packages are downloaded first into $PS4_KIT_DIR/dl/pacbrew (ps4/fetch.sh:
# in parts, resumed; the server dropped the 255 MB one inside docker build) and checked against
# ps4/docker/pacbrew.sha256; the build takes them from there. Docker's layer cache makes a second
# run quick; arguments go to `docker build` (--no-cache, --progress=plain).
#   ps4/image.sh [DOCKER-BUILD-ARGS...]
set -euo pipefail
# shellcheck source=ps4/env.sh
. "$(dirname "$0")/env.sh"
PKGS="$PS4_KIT_DIR/dl/pacbrew"
SUMS="$PS4_PORT_DIR/docker/pacbrew.sha256"
mkdir -p "$PKGS"
while read -r sum file; do
  for try in 1 2 3; do
    if [[ -f "$PKGS/$file" ]] && sha256sum -c --status <<<"$sum  $PKGS/$file"; then break; fi
    ((try < 3)) || { echo "image.sh: $file: no good copy after 2 downloads" >&2; exit 1; }
    rm -f "$PKGS/$file"
    "$PS4_PORT_DIR/fetch.sh" "https://pacman.mydedibox.fr/pacbrew/packages/$file" "$PKGS/$file" </dev/null ||
      echo "image.sh: $file: download $try failed"
  done
done <"$SUMS"
(cd "$PKGS" && sha256sum -c --quiet "$SUMS")
echo "image.sh: PacBrew's $(wc -l <"$SUMS") packages checked in $PKGS"
docker build -t "$PS4_IMAGE" --build-context pacbrew-pkgs="$PKGS" "$@" "$PS4_PORT_DIR/docker"
docker run --rm "$PS4_IMAGE" sh -c 'clang-21 --version | sed -n 1p; ld.lld-21 --version; cmake --version | sed -n 1p;
  echo "ninja $(ninja --version)"; glslangValidator --version | sed -n 1p; /opt/mesa-venv/bin/meson --version | sed "s/^/meson /";
  python3 --version; ls /opt/pacbrew/ps4/openorbis'
