# shellcheck shell=bash disable=SC2034
# Shared by the PS4 scripts on the host (docs/PS4.md): the image's name and the kit folder.
# Sourced, not run.
PS4_IMAGE="${PS4_IMAGE:-ps4kit:1}"
PS4_KIT_DIR="${PS4_KIT_DIR:-$HOME/ps4dev/gm-port/kit}"
PS4_JOBS="${PS4_JOBS:-12}"
PS4_FTP_PORT="${PS4_FTP_PORT:-2121}"
PS4_PORT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
