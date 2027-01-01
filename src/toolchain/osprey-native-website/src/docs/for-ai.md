---
layout: layouts/docs.njk
title: "For AI Agents"
lead: "What an agent needs to build, test and debug an Osprey Native app, and to embed or replace a host."
section: "Architecture & Quality"
prevUrl: /docs/testing-and-accessibility/
prevTitle: "Accessibility & Testing"
nextUrl: /docs/hosts/
nextTitle: "Hosts Overview"
permalink: /docs/for-ai/
---

Give your agent [llms.txt](/llms.txt), which lists every page here with one line on what it covers. The Osprey language has [its own page for agents](https://www.ospreylang.dev/docs/for-ai/).

## Directives

- **Name every control.** An empty or repeated label leaves a person using a screen reader, and an agent, unable to tell controls apart.
- **Find controls by label**, in tests and scripts. Never by position or pixel.
- **Keep the store in the app.** A host passes events in and draws the frame that comes back.
- **Handle every failure.** Osprey code returns `Result` or handles an effect. It has no exceptions.
- **Test with no window first**, with `@osprey/uitest`. Then play the app's `self-test.json` on a real host.

## Commands

Install the launcher first: see [Install](/docs/install/).

```sh
osprey-native new my-app        # create an app
osprey-native run               # build it and open it on this machine's host
osprey-native doctor            # what is missing on this machine
osprey . --check                # analyse the project without running it
osprey test test                # the suite in test/, with no window
osprey test test --memory=arc   # the same under ARC
```

In a clone of [Nimblesite/osprey-native](https://github.com/Nimblesite/osprey-native):

```sh
make help           # every target
make test           # the @osprey/native suite
make _ferroui-host-test    # the FerroUI host: lint, suite and every app's self-test
```

## Where things are

| To do this | Read |
| --- | --- |
| Write a view | [Views](/docs/views/), [Canvas and Scenes](/docs/canvas-and-scenes/) |
| Change state | [State and Update](/docs/state-and-update/) |
| Read files, run processes, use the network | [Capabilities](/docs/capabilities/) |
| Test by label | [Accessibility and Testing](/docs/testing-and-accessibility/) |
| Script a real window, compare pictures | [Self-tests and Goldens](/docs/self-tests-and-goldens/) |
| Choose or get a host | [Hosts Overview](/docs/hosts/), [Get a Host](/docs/host-kits/) |

## Use the FerroUI host from another project

The crate is `ferroui-osprey-native`, in [`src/toolchain/hosts/ferroui`](https://github.com/Nimblesite/osprey-native/tree/main/src/toolchain/hosts/ferroui). It targets macOS, Linux and Windows. It has no iOS target: use the [SwiftUI host](/docs/host-swiftui/) there.

An app library exports three C functions: `osprey_app_argument`, `osprey_app_open` and `osprey_app_event`. Each call writes one frame, which the host leases, checks and reads in place. [The Shared-Memory Bridge](/docs/bridge/) describes the rows. The host compiles in the layout fingerprint of `native_abi.h`, and the runtime refuses a host built for any other layout.

The build reads these variables:

| Variable | Holds |
| --- | --- |
| `FERROUI_CAPI_PREFIX` | The folder holding FerroUI's C library in `lib/` and `ferroui.h` in `include/` |
| `OSPREY_NATIVE_ABI` | The path of `native_abi.h` |
| `OSPREY_NATIVE_APP_DIR` | The folder holding `libOspreyApp.a`, the compiled app |
| `OSPREY_RUNTIME_DIR` | The folder holding the Osprey runtime archive |
| `OSPREY_HOST_KIT` | `1` builds a host that loads the app's shared library when it starts, as Windows always does. It then needs neither `OSPREY_NATIVE_APP_DIR` nor `OSPREY_RUNTIME_DIR` |
| `OSPREY_NATIVE_LINK_SEARCH`, `OSPREY_NATIVE_LINK_LIBS` | Extra folders and libraries the app links |

Osprey pins the FerroUI revision, in [`scripts/ferroui-capi-version`](https://github.com/Nimblesite/osprey/blob/main/scripts/ferroui-capi-version). Its `scripts/fetch-ferroui-capi.sh` builds that revision once, keeps it, and prints the prefix. `FERROUI_CAPI_REV` builds another revision.

### Draw your own display list

You do not need `@osprey/native`, or a copy of this host, to draw with FerroUI. Call its C library, `ferroui.h`, from Osprey through the [`@osprey/ferroui`](https://github.com/Nimblesite/osprey/tree/main/src/osprey/packages/ferroui) package, or from any language that calls C. This host does the same: it registers its canvas with `ferro_class_register` and draws with the `ferro_draw_*` functions, in [`surface_draw.rs`](https://github.com/Nimblesite/osprey-native/blob/main/src/toolchain/hosts/ferroui/surface_draw.rs).

The stable surface is an app's three exports and `ferroui.h`. The host's Rust modules are not an API and change without notice.

## Report a failure

Search the open issues, then file one with the version, the smallest app that shows the problem, and what you expected.

| Where it breaks | Repository |
| --- | --- |
| A view, a host, a kit or this site | [Nimblesite/osprey-native](https://github.com/Nimblesite/osprey-native/issues) |
| The compiler, the runtime or `@osprey/ferroui` | [Nimblesite/osprey](https://github.com/Nimblesite/osprey/issues) |
| FerroUI itself | [wieslawsoltes/FerroUI](https://github.com/wieslawsoltes/FerroUI/issues) |
