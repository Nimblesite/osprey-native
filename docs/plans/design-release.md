# Plan: gallery, starter and release [DESIGN-SYSTEM-TEMPLATE-START] [DESIGN-NATIVE-WEB-ACCEPT] [DESIGN-NATIVE-MOBILE-ACCEPT]

Contracts: [design systems](../specs/design/README.md), [DesignNative](../specs/design/DesignNative.md). Starts after [design-components](design-components.md). Questions: [review](../reports/design-system-review.md). Index: [plans](README.md).

**Not started (16 December 2026).** Nothing of the design system has been released yet.

- [ ] Build the gallery from one source tree. Check: every item of [DESIGN-NATIVE-WEB-ACCEPT] and [DESIGN-NATIVE-MOBILE-ACCEPT] passes; the physical-device check needs the user's devices and signing identity.
- [ ] Wire the gallery into CI within the budget decided in [Q-CI-COST](../reports/design-system-review.md#q-ci-cost). Check: CI builds, serves and tests the web gallery, and runs the phone goldens.
- [ ] Publish `@osprey/design-native`, then release the kit, adapter and shadcn packages together. Check: a new Osprey Native app adds the dependency and runs on desktop, web, iOS and Android.
- [ ] Ship the starter package, `templates/design-system`. Check: a fresh copy compiles and runs the conformance suite.
- [ ] Write a short guide to making a design system. Check: following it from an empty folder gives a passing conformance run.
