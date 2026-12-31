# The client's image (docs/PS4.md 9): stage 2's gm-ps4-gpu image plus clippy for its nightly, so
# that the console's own code (the gm-ps4 crate, the client's cfg(target_vendor = "sony") parts),
# which no desktop or browser lint sees, is linted for the PS4 target. Built by ps4/client/image.sh.
ARG BASE
FROM ${BASE}
ARG NIGHTLY
RUN rustup component add clippy --toolchain "${NIGHTLY}" && cargo clippy --version
