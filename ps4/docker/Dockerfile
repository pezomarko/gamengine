# The PS4 build image `ps4kit` (docs/PS4.md 2): clang/lld/llvm 21, CMake, Ninja, glslang and
# meson for ps4-kit's scripts, and the OpenOrbis PS4 toolchain from PacBrew at the path the kit
# expects (/opt/pacbrew/ps4/openorbis). Nothing of the kit itself is in the image: its checkout and
# everything built from it live in the mounted kit folder (ps4/kit.sh). Built by ps4/image.sh.
#
# Every version is pinned: the base image by digest, LLVM by its apt.llvm.org build, PacBrew's
# packages by the SHA-256 their repository database names, meson and its modules by version.
# Later stages add layers at the end (a pinned nightly Rust with rust-src); the layers above them
# stay cached.

FROM ubuntu:24.04@sha256:168a88cc61bdd95c8f871e3903d4e0a525e340c2b28a70dadd6d1503ecc7c391 AS base
ENV DEBIAN_FRONTEND=noninteractive LANG=C.UTF-8
# Host tools of the kit's scripts and of Mesa's build (python3 for meson and the kit's helpers,
# bison/flex for Mesa's generators, libxml2 for PacBrew's ld.lld 12, libssl3 for PkgTool's .NET).
RUN apt-get update -q && apt-get install -y -q --no-install-recommends \
        ca-certificates curl git python3 python3-venv cmake ninja-build glslang-tools pkg-config \
        make xz-utils zstd file bison flex libxml2 libssl3t64 libicu74 netcat-openbsd \
    && rm -rf /var/lib/apt/lists/*

# --- LLVM 21 from apt.llvm.org ------------------------------------------------------------------
# The branch is final at 21.1.8 (2025-12-21); the build is named exactly, so a different one is an
# error, not a silent change. Key: 6084F3CF814B57C1CF12EFD515CF4D18AF4F7421 (Sylvestre Ledru).
ARG LLVM_DEB=1:21.1.8~++20251221032922+2078da43e25a-1~exp1~20251221153059.70
COPY llvm-snapshot.gpg.key /usr/share/keyrings/llvm-snapshot.asc
RUN echo "deb [signed-by=/usr/share/keyrings/llvm-snapshot.asc] https://apt.llvm.org/noble/ llvm-toolchain-noble-21 main" \
        > /etc/apt/sources.list.d/llvm-21.list \
    && apt-get update -q && apt-get install -y -q --no-install-recommends \
        clang-21=$LLVM_DEB lld-21=$LLVM_DEB llvm-21=$LLVM_DEB \
    && rm -rf /var/lib/apt/lists/* \
    && clang-21 --version | sed -n 1p && ld.lld-21 --version

# --- OpenOrbis from PacBrew -----------------------------------------------------------------------
# The kit's toolchain file includes PacBrew's cmake/ps4.cmake and links with its ld.lld, archives
# with its llvm-ar, signs with its create-fself and packages with its PkgTool (.NET 6, self
# contained), all at /opt/pacbrew/ps4/openorbis: the "ps4-openorbis" group of 2024-11-16 plus the
# zlib port library (Mesa's shader cache), from https://pacman.mydedibox.fr/pacbrew/packages.
# Unpacked as pacman would, without pacman (none of them has an install script).
FROM base AS openorbis
# The packages come from the build context "pacbrew-pkgs" (ps4/image.sh downloads them into the kit
# folder and checks them first: the server drops long transfers); checked again here.
COPY pacbrew.sha256 /tmp/pacbrew.sha256
COPY --from=pacbrew-pkgs . /tmp/pkgs/
RUN cd /tmp/pkgs && sha256sum -c /tmp/pacbrew.sha256 \
    && mkdir /out && while read -r sum file; do \
        tar -xJf "$file" -C /out --exclude=.PKGINFO --exclude=.MTREE --exclude=.BUILDINFO --exclude=.INSTALL; \
    done < /tmp/pacbrew.sha256 \
    && ls /out/opt/pacbrew/ps4/openorbis

FROM base
COPY --from=openorbis /out/opt/pacbrew /opt/pacbrew
COPY --from=openorbis /tmp/pacbrew.sha256 /opt/pacbrew/ps4/pacbrew.sha256

# Meson and its modules for Mesa's build. gpu/build-mesa.sh would pip-install the newest into a venv
# of the build tree; ps4/kit.sh points that venv here instead.
RUN python3 -m venv /opt/mesa-venv \
    && /opt/mesa-venv/bin/pip install -q --no-cache-dir meson==1.9.1 mako==1.3.10 PyYAML==6.0.3 packaging==25.0 \
    && /opt/mesa-venv/bin/meson --version

# The layout the kit's scripts assume, for whichever uid runs the container (ps4/run.sh): the
# kit's checkout at ~/ps4-kit and its build tree at ~/ps4kit-build, both in the mounted /kit.
ENV HOME=/home/ps4 OPENORBIS=/opt/pacbrew/ps4/openorbis DOTNET_SYSTEM_GLOBALIZATION_INVARIANT=1
RUN mkdir -p /home/ps4 && chmod 1777 /home/ps4 \
    && ln -s /kit/ps4-kit /home/ps4/ps4-kit && ln -s /kit/build /home/ps4/ps4kit-build \
    && touch /.ps4kit-image
WORKDIR /home/ps4
