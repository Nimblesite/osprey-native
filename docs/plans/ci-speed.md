# CI speed: post-mortem and plan [CI-SPEED]

PR #47's last full run took **17 minutes of wall time and about 110 runner-minutes**. The critical path was
Build (2.4 min) → GPUI host on Windows (16.9 min) → Coverage. Each job's slowest phase traces to one cause.
Measurements come from runs 48503009932 (CI) and 48503009804 (Host kits) at `5f9a121c`.

## Where the time went

| Job | Wall | Slowest phase | Cause |
|---|---|---|---|
| GPUI host (windows-latest) | 16.9 min | Probe smoke 650 s: every crate compiled (10m39s) | Cache key blind to MSYS2's Rust [CI-SPEED-MSYS2-KEY] |
| Build host kits + journey (ubuntu) | 14.1 min | kits 491 s: GPUI compiled from nothing (7m41s) | Rust cache never saved [CI-SPEED-KITS-CACHE] |
| SwiftUI host (linked) | 11.1 min | One memory soak test: 288 s + 61 s | 40,000 real dispatches, serial [CI-SPEED-SWIFT-SOAK] |
| SwiftUI host (tally) | 7.2 min | Suites 336 s | Not yet profiled [CI-SPEED-SWIFT-TALLY] |
| GPUI host (macos) | 6.6 min | Self-tests in a real window 183 s | Each app relinks the host [CI-SPEED-GPUI-RELINK] |
| Every job using `released-osprey` | +23–57 s each | `brew install llvm openssl@3`, `apt-get update` | Toolchain installed per job [CI-SPEED-TOOLCHAIN] |
| Release host kits (v0.9.0) | 28.4 min (Windows), 41 min (macOS) | FerroUI C library 846–1404 s, GPUI kit 650–715 s, journeys 17–276 s | Every kit rebuilt and journeys rerun on every tag [CI-SPEED-RELEASE-CARRY] |

### Root causes

- **[CI-SPEED-MSYS2-KEY]** `setup-msys2` has `update: true`, so pacman installs the newest
  `mingw-w64-ucrt-x86_64-rust` on every run; at the time it was cargo 1.100.1.
  - The GPUI cache key hashes only `Cargo.lock` and `rust-toolchain*`. A new rustc therefore still hits the
    cache exactly, rebuilds all 415 crates, and never saves, because saving is skipped on an exact hit.
  - The stale 595 MB cache is restored and thrown away on every run, indefinitely.
- **[CI-SPEED-KITS-CACHE]** `host-kits.yml` ran only on `pull_request`, while its `Swatinem/rust-cache` step
  saves only on `refs/heads/main`. No run ever saved, so every PR logged "No cache found".
- **[CI-SPEED-SWIFT-SOAK]** `testActualApplicationImportDispatchAndCancellationMemoryPlateau` sends 20,000
  progress imports and 20,000 cancellations through the real Workbench app, at about 14 ms per dispatch.
  - Its object and byte checks are exact, so they catch an ARC leak within a few dispatches.
  - Only the `resident + 16 MB` check needs the volume.
- **[CI-SPEED-GPUI-RELINK]** The Flock and Painting window runs each rebuild `osprey-gpui` with a different
  statically linked `libOspreyApp.a`, about 43 s per app per OS. Kit mode already loads the app's library at
  launch.
- **[CI-SPEED-TOOLCHAIN]** The `released-osprey` action installs llvm, openssl and pkg-config through brew or
  apt in every job, around 10 jobs per run.
- **[CI-SPEED-CACHE-BLOAT]** Main holds two FerroUI studio caches (`-v2` 350 MB, old 663 MB) and four msys2
  package caches (361–432 MB each), all inside the 10 GB quota that evicts the useful ones.
- **[CI-SPEED-PERCEPTION-NOISE]** The Studio fader budget measures thread CPU time on a shared macOS VM:
  - the same commit measured a worst of 37.95 ms and then 16.73 ms;
  - the real cost is Perception saving synchronously on release (Nimblesite/perception#23).

## Checklist

- [x] [CI-SPEED-MSYS2-KEY] Key the Windows GPUI cache on `/ucrt64/bin/rustc -V` (`RUSTC_ID`). A Rust update
      now rebuilds once and saves; expected Windows GPUI time is 16.9 → about 6 min
- [x] [CI-SPEED-KITS-CACHE] Run `host-kits.yml` on main pushes to kit paths, so main saves the cache PRs
      restore; expected 14.1 → about 6 min
- [x] [CI-SPEED-SWIFT-SOAK] Run the Workbench soak tests in their own parallel job, with every iteration and
      threshold unchanged; the Swift jobs become Tally + Painting (about 8.7 min) and Workbench (about 8 min), down from 11.1 min
- [x] [CI-SPEED-SWIFT-TALLY] Profile the tally suites' 336 s per test (same method: `Test Case … passed (n
      seconds)`) and fix the slowest without dropping assertions: tally 328 tests cut 336 s → 93 s
      (`NodeGalleryTests` direct RGBA scan, `SelectionJourneyTests` 52.3 s → 5.2 s, `LinkedPaintingTests` 58.4 s → 7.6 s,
      `SelfTestPicture.difference` unsafe buffer, `TestResources.settle` 0.2 → 0.03 s, `RegionStore` unchanged-frame fast path
      cutting Workbench soak 243 s → 170 s and extra soak 49.8 s → 34.8 s)
- [ ] [CI-SPEED-GPUI-RELINK] Build `osprey-gpui` once in kit mode for the window self-tests and load each app's
      library, as the shipped kit does; saves about 1.5 min per OS
- [x] [CI-SPEED-TOOLCHAIN] Skip `apt-get update`/install and `brew install` for packages already on the runner
      image (`released-osprey/action.yml`: `dpkg -s`, `brew list --versions`, `HOMEBREW_NO_AUTO_UPDATE=1`)
- [x] [CI-SPEED-CACHE-BLOAT] Delete the superseded studio and msys2 caches, and give `trim-cargo-cache.sh` a
      size report so bloat shows up in the logs
- [x] [CI-SPEED-RELEASE-CARRY] Every release compiled every kit from nothing (FerroUI 14–23 min, GPUI 10–12 min)
      and ran journeys. Now a release runs on tags only and runs no tests, because CI ran them on that commit. It
      builds only the kits whose inputs changed since the previous published release (`scripts/kits-changed.sh`;
      a tag whose release failed has no kits to carry, as v0.10.2 showed). Every other kit is that release's archive
      with this version stamped in its `kit.json` (`build-kit.sh` `KIT_CARRY_FROM`; a missing archive is refused,
      never built without its setup), and the setup those kits would need (system libraries, FerroUI's C library,
      the MinGW runtime) is skipped. WASI is laid on every release: the workbench always compiles to wasm. FerroUI's C library comes from the cache CI saves on main under the same key.
      All runners are GitHub-hosted on a public repository, so none of this is billed (0 billable ms for v0.9.0)
- [ ] [CI-SPEED-PERCEPTION-NOISE] Pin the Perception checkout to a SHA bumped by PR, so an app change can't
      turn an unrelated PR red, and fix the release-save cost upstream (perception#23)
- [ ] [CI-SPEED-BUDGET] After these land, record each job's wall time on main here, and fail CI when the
      critical path exceeds 10 minutes

## The 25.5-minute run (PR 133) [CI-SPEED-MAC-QUEUE]

GitHub runs five Mac jobs at once and phase 2 has six, so the FerroUI host's Mac waited 6m49s for a runner, then took
12m36s. The browser renderer took 12m50s, though its Cargo cache was restored: a fresh checkout is newer than any cached
build, so Cargo compiled all of FerroUI again.

- [x] The C ABI host's Lean and Z3 proofs run on Linux, beside the other Lean proofs [CI-SPEED-CAPI-PROOFS]
- [x] Its headless suites run side by side under gc and arc; the windowed ones still take turns
- [x] The Mac canary and libshadcn's C ABI suite run side by side
- [x] The pinned FerroUI checkout wears one old date, so the restored build stands [CI-SPEED-PAGE-CACHE]
- [ ] Record the wall time of the first run with a warm browser cache
- [ ] Phase 1 ends with `@osprey/shadcn`'s analysis, 3m50s in one compiler run: report it to Osprey
