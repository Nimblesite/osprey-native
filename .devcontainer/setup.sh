#!/usr/bin/env bash
# [CI-LINUX-CLOUD] Installs what this repository's Linux checks need and runs none of them. The Claude cloud
# environment (CLOUD-SETUP.md) and the SessionStart hook in .claude/settings.json run it on Ubuntu 24.04. Finished
# work is skipped, so it is safe to run again. The dev container's image already holds the tools.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
export DEBIAN_FRONTEND=noninteractive

as_root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo --preserve-env=DEBIAN_FRONTEND,HTTPS_PROXY,HTTP_PROXY,https_proxy,http_proxy "$@"; fi; }
fetch() { curl -fsSL --retry 3 --connect-timeout 20 "$@"; }
ENV_PROFILE=/etc/profile.d/osprey-env.sh
init_shell_env() {
  local rc hook="[ -f $ENV_PROFILE ] && . $ENV_PROFILE"
  [ -f "$ENV_PROFILE" ] || printf '#!/usr/bin/env bash\n' | as_root tee "$ENV_PROFILE" >/dev/null
  as_root chmod 0644 "$ENV_PROFILE"
  for rc in "$HOME/.bashrc" "$HOME/.profile"; do
    if [ ! -f "$rc" ]; then
      printf '%s\n' "$hook" > "$rc"
    elif ! grep -Fqx "$hook" "$rc"; then
      { printf '%s\n' "$hook"; cat "$rc"; } > "$rc.tmp" && mv "$rc.tmp" "$rc"
    fi
  done
  grep -Eq '^BASH_ENV=' /etc/environment 2>/dev/null ||
    printf 'BASH_ENV=%s\n' "$ENV_PROFILE" | as_root tee -a /etc/environment >/dev/null
}
# A variable for this script, Claude's cloud (CLAUDE_ENV_FILE), and Antigravity's cloud shells.
session_env() {
  local line
  export "$1=$2"
  [ -z "${CLAUDE_ENV_FILE:-}" ] || printf 'export %s=%q\n' "$1" "$2" >> "$CLAUDE_ENV_FILE"
  init_shell_env
  line=$(printf 'export %s=%q' "$1" "$2")
  grep -Fqx "$line" "$ENV_PROFILE" || printf '%s\n' "$line" | as_root tee -a "$ENV_PROFILE" >/dev/null
  if [ -n "$2" ] && ! grep -Fqx "$1=$2" /etc/environment 2>/dev/null; then
    as_root sed -i "/^$1=/d" /etc/environment 2>/dev/null || true
    printf '%s=%s\n' "$1" "$2" | as_root tee -a /etc/environment >/dev/null
  fi
}
session_path() {
  local dir=$1 line
  export PATH="$dir:$PATH"
  [ -z "${CLAUDE_ENV_FILE:-}" ] || printf 'export PATH=%q:"%s"\n' "$dir" "\$PATH" >> "$CLAUDE_ENV_FILE"
  init_shell_env
  line=$(printf 'export PATH=%q:"%s"' "$dir" "\$PATH")
  grep -Fqx "$line" "$ENV_PROFILE" || printf '%s\n' "$line" | as_root tee -a "$ENV_PROFILE" >/dev/null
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
  [ -x "$home/bin/node" ] || [ "$(node --version 2>/dev/null | cut -d. -f1)" != v24 ] || return 0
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
    fetch -o "$init" https://static.rust-lang.org/rustup/archive/1.29.0/x86_64-unknown-linux-gnu/rustup-init
    echo "4acc9acc76d5079515b46346a485974457b5a79893cfb01112423c89aeb5aa10  $init" | sha256sum --check --quiet
    chmod +x "$init"
    "$init" -y --no-modify-path --profile minimal --default-toolchain none
    rm -rf "$(dirname "$init")"
  fi
  session_env CARGO_HOME "${CARGO_HOME:-$HOME/.cargo}"
  session_env RUSTUP_HOME "${RUSTUP_HOME:-$HOME/.rustup}"
  session_path "${CARGO_HOME:-$HOME/.cargo}/bin"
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

# Ubuntu's own elan looks a release up on a github.com page Claude's cloud refuses; the current one asks Lean's server.
lean() {
  local pin scratch home=${ELAN_HOME:-$HOME/.elan}
  pin=$(cat src/osprey/packages/design/proofs/lean-toolchain)
  if [ ! -x "$home/bin/elan" ]; then
    scratch=$(mktemp -d)
    fetch -o "$scratch/elan.tar.gz" https://github.com/leanprover/elan/releases/download/v4.5.0/elan-x86_64-unknown-linux-gnu.tar.gz
    echo "797beeb1244d07a6887942f85b32b5c03339c5a69adbb24ffa6ca747eb6bd5e4  $scratch/elan.tar.gz" | sha256sum --check --quiet
    tar -xzf "$scratch/elan.tar.gz" -C "$scratch"
    "$scratch/elan-init" -y --no-modify-path --default-toolchain none
    rm -rf "$scratch"
  fi
  "$home/bin/elan" default "$pin"
  "$home/bin/lean" "+$pin" --version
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

apt_packages sudo clang llvm libssl-dev libsqlite3-dev pkg-config git-lfs zstd lld wabt binaryen xvfb libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev \
  libvulkan-dev libx11-dev libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev libasound2-dev libzstd-dev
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
[ ! -d "${ELAN_HOME:-$HOME/.elan}" ] || { session_env ELAN_HOME "${ELAN_HOME:-$HOME/.elan}"; session_path "${ELAN_HOME:-$HOME/.elan}/bin"; }
