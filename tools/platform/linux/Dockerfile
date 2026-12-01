# The build environment for PianoMachine's Linux carriers: the .deb, the tarball and the portable
# copy. As KaraokeMachine's tools/platform/linux/Dockerfile.
#
# Built and driven by tools/platform/linux/deb.sh, tarball.sh and portable.sh, which name the image
# after its inputs (image-tag.sh).
#
# **The base image is the compatibility floor**, stated in one line: a binary linked against a newer
# glibc refuses to start on an older one, so the carriers are built on Debian 13 (glibc 2.41) and run
# there and on anything newer. Change this tag to change what the carriers target.
FROM debian:13-slim

# What any Rust build needs, and what packaging needs: dpkg-dev for dpkg-shlibdeps, which turns the
# binaries' links into the package's Depends; file for the checks. Stable, so high in the file.
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates curl build-essential pkg-config cmake ninja-build \
      dpkg-dev fakeroot file \
 && rm -rf /var/lib/apt/lists/*

# SDL3's CMake build still declares an old minimum; newer CMake refuses it without this.
ENV CMAKE_POLICY_VERSION_MINIMUM=3.5

# Debian's own rustc is not used: rust-toolchain.toml pins an exact version. The scripts parse the
# pin and pass it here, and hash the file into the image tag, so a bump cannot reuse an image built
# on the old compiler. The components rust-toolchain.toml names are installed here too, or every
# container would download them again before its first cargo command.
ARG RUST_VERSION
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN test -n "$RUST_VERSION" \
      || { echo "RUST_VERSION is required; image-tag.sh reads it from rust-toolchain.toml" >&2; exit 1; } \
 && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$RUST_VERSION" \
           --component rustfmt --component clippy

# This workspace's C dependencies, from the same script the workflow runs, last so that editing the
# list rebuilds this layer and nothing above it.
COPY apt-deps.sh /tmp/apt-deps.sh
RUN bash /tmp/apt-deps.sh \
 && rm -rf /var/lib/apt/lists/* /tmp/apt-deps.sh

# Where the build writes: a named volume, off the mounted source tree, so a Linux build never
# touches a Windows target/ in the same checkout. Nothing here is built twice, so no incremental.
ENV CARGO_TARGET_DIR=/build/target
ENV CARGO_INCREMENTAL=0

WORKDIR /src
