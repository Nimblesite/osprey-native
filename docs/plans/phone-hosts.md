# Plan: phone hosts [NATIVE-HOSTS-MOBILE]

Contract: [spec 0047](../specs/applications/0047-OspreyNativeHosts.md). Index: [plans](README.md).

- [ ] Phone layout for `split` and `aside`: Storage's three panes are wider than a phone on both hosts; collapse a split to one pane with navigation on a compact width, in the SwiftUI and Android hosts.
- [ ] iOS device builds are unsigned and read media from `--resources`; bundle an application's `assets` in the `.app` and sign with a development identity.
- [ ] Map every remaining node, symbol (SF Symbols) and capability in `src/toolchain/hosts/swift` and run the conformance set there. Check: Storage runs on `src/toolchain/hosts/swift` with no diagnostics.
