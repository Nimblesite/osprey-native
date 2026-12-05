# Plan: Casting on phones [CAST-MOBILE-GPUI]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md), [mobile.md](../../src/osprey/examples/casting/mobile.md). Runs after [ferroui-retarget](ferroui-retarget.md). Index: [plans](README.md).

The spec ID and `src/osprey/examples/casting/mobile.md` ([CAST-MOBILE-DELIVERY], the item-by-item checklist) still say GPUI; after the FerroUI retarget every run below is against the FerroUI app.

- [ ] iOS: the full native journey passes — `src/osprey/examples/casting/ios/ui-test.sh` (media, gestures, lifecycle, appearance), the canonical canvas/native-picker and real Bonjour discovery/rescan XTests, and a real Bonjour/TLS playback smoke. Check: `make -C src/toolchain/targets/ios/tests casting-headless`.
- [ ] iOS screen readers: the scene's accessibility tree reaches VoiceOver and the journey presses through its action.
- [ ] Recapture `src/osprey/examples/casting/goldens/ios` from the FerroUI app and check each picture by eye [CAST-MOBILE-GOLDENS].
- [ ] Bring up the CoreDevice tunnel, install the signed build on the physical iPhone, launch it and cast to a real receiver.
- [ ] Android: verify `src/osprey/examples/casting/android/build.sh` end to end (the last journey pass predates its `OSPREY_CASTING_SKIN` change), build and run the x86_64 emulator target (only ARM64 has run), and install on a physical device for a real cast with background playback and local-network permission.
- [ ] Wire the host's Rust coverage export into the iOS coverage gate, which stays red until then; collect Android coverage and gate it [CAST-MOBILE-COVERAGE].
- [ ] Skin parity: finish the Poolside run of `src/osprey/examples/casting/skin_parity.py` (Android scored 0.976 on Sherbet and 0.901 on Midnight against desktop) and make it fast and headless enough for CI.
- [ ] Automate real NSD and Bonjour discovery against a published fixture; Android found a real TV by hand, and its journey uses the receiver fixture so it can never reach one.
- [ ] Only when both apps are finished: lift the exclusion test in `scripts/ci/ci-scope.test.mjs` and add PR CI jobs for the iOS simulator and Android emulator journeys against the receiver fixture.
- [ ] Recapture `src/osprey/examples/casting/goldens/windows/150` on a 150% display (only `100` was refreshed after the shared scene changed).
