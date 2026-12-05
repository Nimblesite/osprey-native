# Plan: phone hosts [NATIVE-HOSTS-MOBILE]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md). Index: [plans](README.md).

- [ ] Phone layout for `split` and `aside`: Storage's three panes are wider than a phone on both hosts; collapse a split to one pane with navigation on a compact width, in the SwiftUI and Android hosts.
- [x] iOS device builds bundle the application's `assets` in the `.app` and sign with an `Apple Development` identity (`OSPREY_IOS_SIGN_IDENTITY` or auto-discovered from the keychain, with optional `OSPREY_IOS_PROVISIONING_PROFILE`).
- [x] Map every remaining node (39/39), symbol (33/33 SF Symbols) and active capability (23/25, adding `reveal` and `host-call`) in `src/toolchain/hosts/swift` and run the conformance set (`ConformanceFixtureTests.swift`).
