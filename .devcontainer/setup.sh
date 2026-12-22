#!/usr/bin/env bash
# [CI-LINUX-CLOUD] Installs what this repository's Linux checks need and runs none of them. The Claude cloud
# environment (CLOUD-SETUP.md) and the SessionStart hook in .claude/settings.json run it on Ubuntu 24.04. Finished
# work is skipped, so it is safe to run again. The dev container's image already holds the tools.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
export DEBIAN_FRONTEND=noninteractive

as_root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo --preserve-env=DEBIAN_FRONTEND,HTTPS_PROXY,HTTP_PROXY,https_proxy,http_proxy "$@"; fi; }
fetch() { curl -fsSL --retry 3 --connect-timeout 20 "$@"; }
# A variable for the rest of this script and, through CLAUDE_ENV_FILE, for the cloud session.
session_env() {
  export "$1=$2"
  [ -z "${CLAUDE_ENV_FILE:-}" ] || printf 'export %s=%q\n' "$1" "$2" >> "$CLAUDE_ENV_FILE"
}
session_path() {
  export PATH="$1:$PATH"
  [ -z "${CLAUDE_ENV_FILE:-}" ] || printf 'export PATH=%q:"$PATH"\n' "$1" >> "$CLAUDE_ENV_FILE"
}

apt_packages() {
  local package missing=()
  for package in "$@"; do dpkg -s "$package" >/dev/null 2>&1 || missing+=("$package"); done
  [ "${#missing[@]}" -gt 0 ] || return 0
  as_root apt-get update -qq
  as_root apt-get install -y -qq --no-install-recommends "${missing[@]}" >/dev/null
}

# CI's Node major. The cloud machine keeps it beside its default one.
node_24() {
  local home=/opt/node24 base=https://nodejs.org/dist/latest-v24.x scratch archive
  [ "$(node --version 2>/dev/null | cut -d. -f1)" != v24 ] || return 0
  if [ ! -x "$home/bin/node" ]; then
    scratch=$(mktemp -d)
    fetch -o "$scratch/sums" "$base/SHASUMS256.txt"
    archive=$(sed -n 's/^[0-9a-f]*  \(node-.*-linux-x64\.tar\.xz\)$/\1/p' "$scratch/sums")
    fetch -o "$scratch/$archive" "$base/$archive"
    (cd "$scratch" && grep " $archive\$" sums | sha256sum --check --quiet)
    as_root mkdir -p "$home"
    as_root tar -xJf "$scratch/$archive" -C "$home" --strip-components=1 --no-same-owner
    rm -rf "$scratch"
  fi
  session_path "$home/bin"
}

# The one Rust rust-toolchain.toml names.
rust() {
  local version init
  version=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
  if ! command -v rustup >/dev/null && [ ! -x "${CARGO_HOME:-$HOME/.cargo}/bin/rustup" ]; then
    # The installer reads its own file name.
    init=$(mktemp -d)/rustup-init
    fetch -o "$init" https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init
    chmod +x "$init"
    "$init" -y --no-modify-path --profile minimal --default-toolchain none
    rm -rf "$(dirname "$init")"
  fi
  command -v rustup >/dev/null || session_path "${CARGO_HOME:-$HOME/.cargo}/bin"
  grep -q "^$version-" <<< "$(rustup toolchain list)" ||
    rustup toolchain install "$version" --profile minimal --component rustfmt,clippy,llvm-tools-preview --no-self-update
  # Goals run outside this folder too, where cargo reads no toolchain file.
  rustup default "$version"
}

wasi_sysroot() {
  local version=25 sysroot=/opt/wasi-sdk/share/wasi-sysroot scratch
  [ ! -d "$sysroot/lib/wasm32-wasip1" ] || return 0
  scratch=$(mktemp)
  fetch -o "$scratch" "https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-$version/wasi-sysroot-$version.0.tar.gz"
  echo "d09c62c18efcddffe4b2fdd8c5830109cc8e36130cdbc9acdc0bd1b204c942bb  $scratch" | sha256sum --check --quiet
  as_root mkdir -p "$sysroot"
  as_root tar -xzf "$scratch" -C "$sysroot" --strip-components=1 --no-same-owner
  rm -f "$scratch"
}

lean() {
  local pin
  pin=$(cat src/osprey/packages/design/proofs/lean-toolchain)
  grep -qF "${pin#*:}" <<< "$(elan toolchain list)" || elan toolchain install "$pin"
}
web_host() { [ src/toolchain/hosts/web/node_modules/.package-lock.json -nt src/toolchain/hosts/web/package-lock.json ] || npm ci --prefix src/toolchain/hosts/web --no-audit --no-fund; }
# The Osprey workspace every goal runs in, with the released compiler where its recipes look. The cloud's
# stand-in token is no credential for another repository, and ospreylang is public.
workspace() {
  local workspace
  workspace=$(env -u GH_TOKEN scripts/workspace.sh)
  (cd "$workspace" && bash "$OLDPWD/scripts/released-osprey.sh")
  bash "$workspace/scripts/ci/install-cargo-llvm-cov.sh"
}

# A cloud machine's edited configuration files stay as they are: a package that would ask about one stops the setup.
printf 'force-confdef\nforce-confold\n' | as_root tee /etc/dpkg/dpkg.cfg.d/keep-configuration >/dev/null

apt_packages sudo sdkmanager clang llvm libssl-dev libsqlite3-dev pkg-config git-lfs zstd lld wabt binaryen xvfb libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libvulkan-dev libx11-dev libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev libasound2-dev libzstd-dev
command -v elan >/dev/null || apt_packages elan
node_24
rust
# The Android SDK itself needs its licence accepted by a person: CLOUD-SETUP.md has the command.
session_env ANDROID_HOME "$HOME/android-sdk"
session_env OSPREY_WASI_SYSROOT /opt/wasi-sdk/share/wasi-sysroot

# The rest is independent: run it side by side, and fail when any part fails.
pids=()
wasi_sysroot & pids+=($!)
lean & pids+=($!)
web_host & pids+=($!)
workspace & pids+=($!)
for pid in "${pids[@]}"; do wait "$pid"; done
