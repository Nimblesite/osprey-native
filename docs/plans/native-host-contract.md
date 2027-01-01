# Plan: the host contract — neutrality, conformance and coverage

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [spec 0053](../specs/applications/0053-NativeSharedViews.md). Index: [plans](README.md).

## Framework neutrality [NATIVE-HOSTS-NEUTRAL]

- [ ] Remove `ReadPropertyLists`, `Fingerprint`, `RunningApplications` and `OpenSettings` from `Capability` and `Requests::members` in `src/osprey/packages/native/src/capability.ospml`, and `Run`'s `plist` field; product requests travel as `HostCall`. Check: none of the four constructors remain, `read-plists`, `fingerprint`, `running-applications` and `open-settings` leave every host's refused list (`src/toolchain/hosts/winui/OspreyHost.Core/Coverage.cs` among them), and `osprey src/osprey/packages/native/tests --run --memory=arc` and `--memory=gc` are green.

## Conformance suite [NATIVE-HOSTS-CONFORMANCE]

- [x] Add `src/osprey/packages/native/conformance/`: the probe's start context, a recorded event sequence and the expected frames, produced once from the three boundary calls and checked in.
- [x] Add a native test that regenerates the frames from the fixtures and diffs them, so a wire change fails there first. Check: it lives under `src/osprey/packages/native/tests`.
- [x] Run the set in each host's smoke: SwiftUI (`ConformanceFixtureTests.swift`), Web (`conformance.test.ts`), FerroUI (`tests/conformance.rs`), WinUI (`ConformanceTests.cs`), and Android (`ConformanceTest.kt`) verify `conformance/probe.json`.

## Coverage matrix [NATIVE-HOSTS-COVERAGE]

- [x] Add a script that reads the constructor names in `src/osprey/packages/native/src/node.ospml` and `capability.ospml` plus each host's mapping table (`src/toolchain/hosts/ferroui/view.rs`, `src/toolchain/hosts/winui/OspreyHost.Core/Coverage.cs`, `src/toolchain/vscode-extension/client/src/osprey-ui/render.ts` + `capabilities.ts`, and the SwiftUI and Android hosts' kind lists) and writes `src/osprey/packages/native/COVERAGE.md`.
- [x] Make CI regenerate `COVERAGE.md` and fail on a diff, so a new constructor cannot land without every host's cell.
- [ ] List every input event kind, `FrameStyle` field and scene shape in `COVERAGE.md` too, read from each host's own code like the nodes. `framed` was ticked for FerroUI while it dropped every colour (#86), and hosts missed scrolls and typed text unnoticed (#40, #147). A host draws or delivers each one, or refuses it aloud. Check: removing one event, one field or one shape from any host changes its cell and fails CI [PLAN-MESH-INPUT] [PLAN-MESH-LOOK].
- [x] Each host README links its column, the iOS and Android hosts' included.

## Overfitting [PROOF-GUARD]

- [ ] Run Overwatch, Osprey's overfitting detector, in CI's Analyze job once a released version catches every case planted in its own tests; it still misses some, so nothing here relies on it ([PROOF-GUARD]). Check: a branch keyed on a test's input, planted in one package, fails the job.
