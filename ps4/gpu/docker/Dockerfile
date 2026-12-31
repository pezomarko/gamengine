# The build image of stage 2 (ps4/gpu/README.md): the kit's image `ps4kit:1` (clang/lld 21, CMake,
# Ninja, PacBrew's OpenOrbis; ps4/docker/Dockerfile) plus the one pinned nightly Rust of
# ps4/rust/NIGHTLY with rust-src, installed exactly as ps4/rust/docker/Dockerfile installs it (same
# rustup-init version and SHA-256). One image holds both, because a Rust library for the console is
# built with the nightly and linked by the kit's CMake. Neither of the two images is changed.
# Built by ps4/gpu/image.sh, which passes the nightly.
#
# LLVM 21's own directory goes first on PATH, so the stage 1 scripts' unversioned `clang`,
# `ld.lld`, `llvm-readelf` and `llvm-ar` are LLVM 21's (the kit's toolchain file names its tools
# by path and is not affected).
FROM ps4kit:1

ARG RUSTUP_VERSION=1.29.4
ARG RUSTUP_SHA256=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
ARG NIGHTLY
ENV RUSTUP_HOME=/opt/rustup RUSTUP_TOOLCHAIN=${NIGHTLY} PATH=/opt/cargo/bin:/usr/lib/llvm-21/bin:$PATH
RUN test -n "$NIGHTLY" \
    && curl -fsSL --retry 3 -o /tmp/rustup-init \
        "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init" \
    && echo "${RUSTUP_SHA256}  /tmp/rustup-init" | sha256sum -c - \
    && chmod +x /tmp/rustup-init \
    && CARGO_HOME=/opt/cargo /tmp/rustup-init -y --no-modify-path --profile minimal \
        --default-toolchain "${NIGHTLY}" --component rust-src \
    && rm /tmp/rustup-init \
    && chmod -R a+rX /opt/rustup /opt/cargo \
    && rustc -vV && cargo -V

# patch(1) for the patch series of ps4/rust/patches and ps4/gpu/patches, and a host C compiler and
# C library for cargo's build scripts (`cc`), and ALSA's headers for the PC build of the client
# (cpal): the kit's image has none of them.
USER root
RUN apt-get update -q && apt-get install -y -q --no-install-recommends patch gcc libc6-dev libasound2-dev \
    && rm -rf /var/lib/apt/lists/* && patch --version | sed -n 1p && cc --version | sed -n 1p

# Run as the caller's uid (ps4/gpu/run.sh): cargo's caches go to the mounted work folder. The
# official OpenOrbis v0.5.4 is mounted read-only at /opt/openorbis (OO_PS4_TOOLCHAIN) for the
# stage 1 scripts; the kit's PacBrew OpenOrbis stays at /opt/pacbrew/ps4/openorbis (OPENORBIS).
ENV OO_PS4_TOOLCHAIN=/opt/openorbis CARGO_HOME=/work/cargo-home CARGO_BUILD_JOBS=12
