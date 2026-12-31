# The build image of the PS4 standard-library work (ps4/rust/README.md): clang, lld and llvm as in
# the hello game's image (OpenOrbis' samples are built with them), PkgTool's OpenSSL 1.1, and
# rustup with the one pinned nightly of ps4/rust/NIGHTLY plus rust-src (-Z build-std builds the
# standard library from it). The OpenOrbis toolchain is not in the image: ps4/rust/run.sh mounts
# it read-only at /opt/openorbis. Built by ps4/rust/image.sh, which passes the nightly.
#
# Pinned: both base images by digest, rustup-init by version and SHA-256, the nightly by date.

# PkgTool.Core is an old .NET Core program that only works with OpenSSL 1.1, which Ubuntu 24.04
# no longer ships, so the two libraries come from 20.04.
FROM ubuntu:20.04@sha256:8feb4d8ca5354def3d8fce243717141ce31e2c428701f6682bd2fafe15388214 AS ssl
RUN apt-get update -q && apt-get install -y -q --no-install-recommends libssl1.1 \
    && rm -rf /var/lib/apt/lists/*

FROM ubuntu:24.04@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391
ENV DEBIAN_FRONTEND=noninteractive LANG=C.UTF-8
RUN apt-get update -q && apt-get install -y -q --no-install-recommends \
        clang lld llvm make libicu74 ca-certificates curl patch python3 file xz-utils \
    && rm -rf /var/lib/apt/lists/*
COPY --from=ssl /usr/lib/x86_64-linux-gnu/libssl.so.1.1 /usr/lib/x86_64-linux-gnu/libcrypto.so.1.1 /usr/lib/x86_64-linux-gnu/

ARG RUSTUP_VERSION=1.29.4
ARG RUSTUP_SHA256=dd881cd289f588cae10e098b675fe77e2dc66cba7246a2ef2381f33a0f363c13
ARG NIGHTLY
ENV RUSTUP_HOME=/opt/rustup RUSTUP_TOOLCHAIN=${NIGHTLY} PATH=/opt/cargo/bin:$PATH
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

# Run as the caller's uid (run.sh): cargo's caches go to the mounted /work/cargo-home.
ENV OO_PS4_TOOLCHAIN=/opt/openorbis DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1 \
    CARGO_HOME=/work/cargo-home CARGO_BUILD_JOBS=8 HOME=/tmp
WORKDIR /work
