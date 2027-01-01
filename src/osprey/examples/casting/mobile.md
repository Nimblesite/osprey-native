# Mobile casting through FerroUI [CAST-MOBILE-FERROUI]

The phone apps draw the same player as the desktop, through FerroUI's C ABI, which runs on iOS and Android ([ferroui](../../../../docs/plans/ferroui.md), [apps](../../../../docs/plans/apps.md)). Neither app builds until that host exists. What works today, without an interface:

- The shared library cross-compiles for `ios`, `ios-sim`, `android-arm64` and `android-x64` ([CAST-MOBILE-ABI]).
- The transport passes its checks on both platforms (`casting-mobile-transport`): TLS, discovery deadlines, bounded reads and the IPv4 media route. That proves the boundary, not an app's interface, background playback or accessibility.

## Mandatory checklist [CAST-MOBILE-DELIVERY]

A box is checked only by a passing run against the FerroUI app on the platform named; a historical pass from a retired renderer never ticks a box.

Shared renderer and desktop parity:

- [ ] Draw the casting machine on iOS and Android from the same FerroUI host as desktop, with touch input and safe areas. [CAST-MOBILE-FERROUI]
- [ ] Match each skin's mobile pictures to the desktop's widgets at the same pixel width. [CAST-MOBILE-FERROUI]

File input:

- [ ] Native document selection on both platforms, including cancellation and failed reads; copy scoped files into app storage and play from the imported copy. [CAST-DESIGN-STATE]
- [ ] Recover from unreadable, corrupt and replacement files, with native share/open integration.

Playback controls:

- [ ] Play, pause, resume, seek, volume, speed, stop, replay and track completion, with exactly one Cast command per adjustment and metadata verified by the receiver fixture.

Discovery, TLS and HTTP:

- [ ] Native Bonjour (iOS) and NSD (Android) discovery without injected transcripts; handle permission denial, retries and disappearing receivers. [CAST-MOBILE-NATIVE-DISCOVERY]
- [ ] Native TLS, local HTTP serving and media rendering inside the app, without shelling out to desktop tools; surface unsupported formats and service failures.
- [ ] Keep equal receiver names distinct by endpoint, retain the selection across rescans, and verify an unavailable receiver's error, its retention across a skin change, and recovery on a reachable receiver. [CAST-MOBILE-RECEIVER-IDENTITY]

Skins, persistence and errors:

- [ ] All three skins render and switch during playback without reloading, preserving the session. [CAST-MOBILE-SKINS]
- [ ] Restore the selected skin after process restart; repair unknown, empty and malformed saved values with a native notice and a usable fallback. [CAST-MOBILE-SKIN-PERSISTENCE], [CAST-MOBILE-APPEARANCE-RECOVERY]
- [ ] Reject stale popup choices after an unsolicited receiver update. [CAST-MOBILE-POPUP-FRESHNESS]

Touch, accessibility and layout:

- [ ] 44-point iOS and 48-dp Android touch targets for every control, opening the picker from the enlarged edge; preserve the actual slider touch endpoint.
- [ ] Keyboard navigation and activation, focus indicators, screen-reader announcements for selections and errors, and full accessible track titles.
- [ ] Target separation in crowded layouts, scaled text, high contrast and reduced motion in all skins. [CAST-DESIGN-TOKENS], [CAST-DESIGN-NATIVE], [CAST-DESIGN-SKIN-CONTRACT]

Background and lifecycle:

- [ ] Home-and-return during live playback preserves the session, connection and exact receiver command counts; rotation preserves the connection and restores the system rotation policy.
- [ ] Handle connection loss, interrupted playback, and cleanup of network and file resources on backgrounding and termination.

Real journeys and goldens:

- [ ] iOS simulator journey: discovery, file selection, the full control set, skins, offline and error paths, app restart, and ready/restart screenshot goldens captured from the FerroUI app. [CAST-MOBILE-GOLDENS]
- [ ] The equivalent Android journey on FerroUI, with the same gates.
- [ ] Both journeys verify exact served media bytes over HTTP, including range requests.

Coverage and CI:

- [ ] Wire the Rust coverage export into the iOS gate; collect Android coverage; add the required CI coverage gates. [CAST-MOBILE-COVERAGE]

Physical verification:

- [ ] Physical-device casting to a real receiver on both platforms, including background playback and local-network permissions. A locked-screen install proves nothing.

## Shared boundary [CAST-MOBILE-ABI]

`make -C src/toolchain/targets/tests casting-mobile-build TARGET=ios-sim` builds the ARC runtime and the casting library; the other targets are `ios`, `android-arm64` and `android-x64`, and the output is `build/<target>/libOspreyApp.a`. A native shell implements `native_slice` and `native_shape`, links the Cast networking services and drives the resident start/dispatch boundary. Test builds isolate stale-source mutations from the real compiler archives.

## Provenance [CAST-MOBILE-PROVENANCE]

Each Android build relinks both JNI libraries and writes a SHA-256 receipt over their archive, header, C sources, recipe and output bytes. The installed-package gate checks the receipts of the installed `base.apk` only: split APKs and retired receipts prove nothing, and a missing or empty receipt, a changed input or a stale binary fails the gate.

## Media route [CAST-MOBILE-ROUTE]

The shared HTTP media server binds IPv4, including on dual-stack hostnames, and the iOS shell resolves the address family that listener supports before it hands a receiver the media URL.

## Entry points

`make -C src/toolchain/targets/ios casting` builds, installs and launches the simulator app; `make -C src/toolchain/targets/ios casting-build TARGET=ios-sim|ios` builds the unsigned bundle. `make -C src/toolchain/targets/android casting` builds and opens the current Android package. `make -C src/toolchain/targets/tests casting-mobile-build TARGET=…` cross-compiles the shared library, and `make -C src/toolchain/targets/tests casting-mobile-transport PLATFORM=ios` exercises the native transport sources against a live loopback TLS receiver. `src/osprey/examples/casting/ios/test.sh` and `src/osprey/examples/casting/ios/ui-test.sh` run the journey and coverage gates; the coverage gate is expected to stay red until the Rust export is wired in.
