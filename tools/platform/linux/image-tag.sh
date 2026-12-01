# shellcheck shell=bash
#
# The Docker build image's tag, its Rust version and its build volume, derived from what they are
# built from. As KaraokeMachine's tools/platform/linux/image-tag.sh.
#
#   . tools/platform/linux/image-tag.sh     # from the repository root
#
# Sets IMAGE, RUST_VERSION, IMAGE_BUILD_ARGS (to splice into `docker build`) and VOLUME. Sourced by
# deb.sh, tarball.sh and portable.sh; no `set -euo pipefail`, as a sourced file.
#
# **The tag is a hash of the image's three inputs** (the Dockerfile, the apt-deps.sh it copies and
# rust-toolchain.toml), so two checkouts with different inputs cannot overwrite each other's image,
# and identical inputs share one.
#
# **The build volume is named after the checkout**, because every checkout mounts at /src: in one
# shared volume, cargo could take another checkout's build of a crate as fresh and package it.

RUST_VERSION="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' rust-toolchain.toml)"
IMAGE_BUILD_ARGS=(--build-arg "RUST_VERSION=$RUST_VERSION")

_pm_sha() { if command -v sha256sum >/dev/null 2>&1; then sha256sum; else shasum -a 256; fi; }

IMAGE="pianomachine-build:$(
  cat tools/platform/linux/Dockerfile tools/platform/linux/apt-deps.sh rust-toolchain.toml | _pm_sha | cut -c1-12
)"
VOLUME="pianomachine-build-$(printf '%s' "$PWD" | _pm_sha | cut -c1-12)"

# Builds the image when it is not here yet, quietly unless -v. <docker build args...>
image_ensure() {
  if [ "${1:-}" = --rebuild ] || ! docker image inspect "$IMAGE" >/dev/null 2>&1; then
    dist_step "image (building $IMAGE)"
    local started=$SECONDS args=()
    [ "${1:-}" = --rebuild ] && args=(--no-cache --pull)
    dist_run "docker build" docker build "${IMAGE_BUILD_ARGS[@]}" "${args[@]+"${args[@]}"}" \
      -t "$IMAGE" tools/platform/linux
    printf '   built in %s\n' "$(dist_elapsed "$started")"
  else
    dist_step "image $IMAGE (cached)"
  fi
}

# Refuses early, with the fix, when there is no Docker to talk to.
docker_require() {
  if ! docker version >/dev/null 2>&1; then
    echo "${DIST_SCRIPT:-linux}: cannot reach the Docker daemon." >&2
    echo "         On Windows and macOS, start Docker Desktop and wait for it to say it is running." >&2
    exit 1
  fi
}

# Runs <command...> in the build image, with the checkout at /src and the build volume at /build.
in_image() {
  # Git Bash rewrites anything that looks like a POSIX path before Docker sees it.
  MSYS2_ARG_CONV_EXCL='*' docker run --rm -i \
    -e "DIST_VERBOSE=$DIST_VERBOSE" \
    -v "$(host_path "$PWD")":/src \
    -v "$VOLUME":/build \
    "$IMAGE" "$@"
}
