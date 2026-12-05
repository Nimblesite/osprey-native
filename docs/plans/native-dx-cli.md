# Plan: the `osprey native` commands and template [NATIVE-DX-CLI] [NATIVE-DX-TEMPLATE]

Part of [NATIVE-DX]. Host kits, loading and version pinning are in [native-dx-host-kits](native-dx-host-kits.md). The launcher is `osprey-native`, a command of this repository; where this plan writes `osprey native <x>`, the command today is `osprey-native <x>`. Index: [plans](README.md).

## Goal

A developer with only the `osprey` CLI installed gets a running native app in three commands, with no clone of this
repository and no Rust, Swift, .NET or Gradle toolchain.

```sh
brew install nimblesite/tap/osprey      # or: scoop install osprey
osprey new myapp --template native
cd myapp && osprey native run
```

`osprey native run` draws the app in the default host for the machine. Any host it needs is downloaded on first use.

## Commands [NATIVE-DX-CLI]

| Command | What it does |
|---------|--------------|
| `osprey new <name> --template native` | Writes the project, adds `@osprey/native`, fetches packages, fetches the default host kit |
| `osprey native run [--host <h>]` | Builds the app, fetches the kit if missing, launches the host |
| `osprey native build --host <h> [-o <out>]` | Produces a distributable: `.app`, `.msix`, a Linux bundle, a static web folder, `.apk` or `.ipa` |
| `osprey native hosts [add\|remove\|list] [<h>]` | Manages installed kits |
| `osprey native doctor` | Reports each host: installed, missing, or blocked by a missing platform tool |

Defaults that keep the common path flag-free:

- Default host: SwiftUI on macOS, WinUI on Windows, GPUI on Linux.
- `osprey native run` in a project with no kit installed downloads it, printing one line with the size.
- `--offline` fails with the exact `osprey native hosts add` command to run later.
- `[native] hosts = ["swift", "web"]` in `osprey.toml` lists the hosts a project ships to. `osprey fetch` installs
  those kits, so a fresh clone works after one command.

## The template [NATIVE-DX-TEMPLATE]

`osprey new myapp --template native` writes:

```text
myapp/
  osprey.toml        # [dependencies] "@osprey/native", [native] hosts
  src/main.osp       # a counter: one view, one message, one capability
  tests/main.osp     # one use-case test of the counter
  .gitignore
```

The template source lives in this repository beside the package, and is compiled and run by `make ci`, so it can
never drift from the package.

## Work

### osprey-native (this repository)

- [ ] `run.sh`, `app.ps1` and the `OSPREY_*_APP` variables deleted once `osprey native run` replaces them
- [x] Website page "Get a Host" (`/docs/host-kits/`) documents the model; the "first release pending" callout is removed now that `osprey-native` is published
- [x] Install guide leads with the three `osprey-native` commands and marks the repo scripts for contributors only

### ospreylang (not editable from here)

- [ ] `osprey new --template <name>` [NATIVE-DX-CLI]
- [ ] `osprey native run | build | hosts | doctor` [NATIVE-DX-CLI]
- [ ] Toolchain spec clause for host kits, and the `[native]` table in `osprey.toml` [NATIVE-DX-HOSTKIT]

### osprey-packages

- [x] `@osprey/native`, `@osprey/graphics` and `@osprey/json` published to the registry
- [ ] `osprey fetch` installs the kits named in `[native] hosts` [NATIVE-DX-CLI]

## Order

1. Verify shared-library output, then move GPUI to loading the app. This proves the model on one host.
2. Release the GPUI and web kits, with a throwaway shell script standing in for `osprey native run`.
3. Land the CLI commands in ospreylang against those two kits.
4. Move SwiftUI and Android, release their kits and the WinUI kit.
5. Template, install guide, clean-machine test. Delete the scripts.
