# Plan index [PLAN-INDEX]

What to work on, in order. [`/choose-work-item`](../../.agents/skills/choose-work-item/SKILL.md) and [`/factory`](../../.agents/skills/factory/SKILL.md) read this first.

- **[Plans](#plans-plan-index-plans)** are the backlog. Work one until it is finished.
- **[The bug mesh](#the-bug-mesh-plan-mesh)** groups every open issue by the cause it shares. Fix the cause once. ❌ One bug at a time.

## Plans [PLAN-INDEX-PLANS]

Most important first. Ten or fewer plans, each about 35 to 55 lines. Delete an item when it is done and tested, and a plan, with its row, when its last item goes: git keeps the history. A new item joins the plan it fits; ❌ a new file for a small one.

| # | Plan | Why here |
| --- | --- | --- |
| 1 | Ship `main`: [the release mesh](#1-nothing-ships-plan-mesh-release) | Nothing below reaches anyone until this is done |
| 2 | [Every host the same](host-contract.md) | Two meshes share its missing matrix rows, goldens catch hosts that draw differently, and slow CI slows everything |
| 3 | [One desktop host](ferroui.md) | GPUI is deleted; the Rust host goes next: fewer hosts in every mesh |
| 4 | [Storage](storage.md) | Read-only first |
| 5 | [shadcn](shadcn.md) | Publish the packages, then the whole gallery. Before other design work |
| 6 | [Developer tools](developer-tools.md) | The first steps of every new user, then markup and its designer |
| 7 | [Shared memory](shared-memory.md) | The deep fix for stale frames and events wired by hand |
| 8 | [WinUI, web and the folder view](platform-hosts.md) | What those hosts still lack |
| 9 | [The apps](apps.md) | The workbench, Inbox, Windows, and Casting on phones |
| 10 | [Design systems on every host](design-native.md) | After the gallery |

## The bug mesh [PLAN-MESH]

Worst first. Arrows: fixing one helps or unblocks the next.

```mermaid
flowchart LR
  R["1 Nothing ships<br/>#159 #153 #154"]
  I["2 Hosts miss input<br/>#158 #40 #147"]
  N["3 Controls nobody can name<br/>#84"]
  L["4 Hosts draw differently<br/>#86"]
  G["5 Goldens that don't look<br/>#73"]
  H["6 FerroUI's gaps<br/>#152 #44"]
  S["7 Stale frames<br/>#107 #85"]
  B["8 Gallery<br/>#92"]
  W["9 Workbench<br/>#56 #75"]
  M(["Coverage matrix has no<br/>events, styles or shapes"])
  C(["osprey#877"])
  P(["Perception Studio<br/>keys, scrolling, zoom"])
  M ==> I & L
  R --> I & L & S
  G --> L
  C --> N
  N --> B
  L -- "#61" --> B
  N -. "#146 ids" .- S
  H -. "#160 shows #147" .- I
  I ==> P
  H --> P
```

| Priority | Means |
| --- | --- |
| showstopper | Stops people getting or using Osprey Native |
| critical | Unsafe, inaccessible, or a control does nothing |
| high | Hampers everyday use, or slows other work |
| normal | Everything else |

| State | Means |
| --- | --- |
| 🔧 | To do |
| 📦 | Fixed on `main` or the release branch, in no release yet |
| 🔍 | Released. Left: a check, or the test named |
| ⏳ | Waits for someone else |

### 1. Nothing ships [PLAN-MESH-RELEASE]

**Cause:** Fixes are finished on `main` and nobody can install them. v0.15.0 is older than the fixes marked 📦 below.

**Fix:** Commit 83072c7d moved to Osprey 0.52.1 (updated to 0.52.2 on PR 161) and fixed [#153](https://github.com/Nimblesite/osprey-native/issues/153) and [#154](https://github.com/Nimblesite/osprey-native/issues/154). Next: green CI, then release. Plans: [host kits](developer-tools.md#1-host-kits-native-dx-hostkit), [CI speed](host-contract.md#5-ci-speed-ci-speed).

| Issue | Priority | State | Linked to |
| --- | --- | --- | --- |
| [#159](https://github.com/Nimblesite/osprey-native/issues/159) No kit serves Osprey 0.52.1 | showstopper | 📦 On the branch. Needs a green CI | Waits for [#154](https://github.com/Nimblesite/osprey-native/issues/154). Releases every 📦 |
| [#153](https://github.com/Nimblesite/osprey-native/issues/153) Linux kits don't start on Ubuntu 24.04 | showstopper | 📦 On the branch: kits built on `ubuntu-24.04` | Stopped the Linux checks of [#61](https://github.com/Nimblesite/osprey-native/issues/61), [#107](https://github.com/Nimblesite/osprey-native/issues/107), [#135](https://github.com/Nimblesite/osprey-native/issues/135), [#137](https://github.com/Nimblesite/osprey-native/issues/137) |
| [#154](https://github.com/Nimblesite/osprey-native/issues/154) Android kit and runtimes need two changes after 0.51.2 | critical | 📦 On the branch | Blocks [#159](https://github.com/Nimblesite/osprey-native/issues/159) |
| [#105](https://github.com/Nimblesite/osprey-native/issues/105) CI takes longer than 20 minutes | high | 🔧 In progress. 15.2 minutes on PR 161 with warm caches and every job green, from 36.8; [what is left](host-contract.md#5-ci-speed-ci-speed) | Slows every row here. [#89](https://github.com/Nimblesite/osprey-native/issues/89) and the GPUI jobs go together |
| [#41](https://github.com/Nimblesite/osprey-native/issues/41) Studio's event budget fails on a busy runner | normal | 🔍 Check the release: 20 passes in a row on `main` | [#105](https://github.com/Nimblesite/osprey-native/issues/105) |
| [#16](https://github.com/Nimblesite/osprey-native/issues/16) No linux-arm64 launcher or kits | normal | ⏳ Waits for another repository | [osprey#487](https://github.com/Nimblesite/osprey/issues/487) → [packages#125](https://github.com/Nimblesite/osprey-packages/issues/125) → this |
| [#162](https://github.com/Nimblesite/osprey-native/issues/162) Notarize a Mac app with one command, and document it | normal | 🔧 To do | [developer tools](developer-tools.md) |

### 2. Hosts miss input [PLAN-MESH-INPUT]

**Cause:** Each host wires every input event by hand. The [coverage matrix](../../src/osprey/packages/native/COVERAGE.md) lists nodes and capabilities but no events, so a host that misses one stays green.

**Fix:** Put every event kind in the matrix, fed by a real input on each host ([item](host-contract.md#1-coverage-matrix-native-hosts-coverage)). Then [#144](https://github.com/Nimblesite/osprey-native/issues/144), and design [#157](https://github.com/Nimblesite/osprey-native/issues/157) and [#158](https://github.com/Nimblesite/osprey-native/issues/158) once for all hosts.

| Issue | Priority | State | Linked to |
| --- | --- | --- | --- |
| [#158](https://github.com/Nimblesite/osprey-native/issues/158) Space presses the last clicked control; the app never hears it | critical | 🔧 To do | Blocks [perception#88](https://github.com/Nimblesite/perception/issues/88) (critical) |
| [#40](https://github.com/Nimblesite/osprey-native/issues/40) Scenes hear no wheel or trackpad | critical | 📦 On `main` for FerroUI | Root of [#143](https://github.com/Nimblesite/osprey-native/issues/143), [#144](https://github.com/Nimblesite/osprey-native/issues/144), [#145](https://github.com/Nimblesite/osprey-native/issues/145), [osprey#887](https://github.com/Nimblesite/osprey/issues/887). Blocks [perception#81](https://github.com/Nimblesite/perception/issues/81), [perception#14](https://github.com/Nimblesite/perception/issues/14) |
| [#147](https://github.com/Nimblesite/osprey-native/issues/147) WinUI never sends typed text | critical | 📦 On `main` | [#150](https://github.com/Nimblesite/osprey-native/issues/150) proves it. Same gap: [osprey#801](https://github.com/Nimblesite/osprey/issues/801). See [perception#93](https://github.com/Nimblesite/perception/issues/93) |
| [#144](https://github.com/Nimblesite/osprey-native/issues/144) SwiftUI delivers no scrolls | high | 🔧 To do: the last native host | [#40](https://github.com/Nimblesite/osprey-native/issues/40) |
| [#143](https://github.com/Nimblesite/osprey-native/issues/143) WinUI delivers no scrolls | high | 📦 On `main` | [#40](https://github.com/Nimblesite/osprey-native/issues/40) |
| [#145](https://github.com/Nimblesite/osprey-native/issues/145) Android delivers no scrolls | high | 📦 On `main` | [#40](https://github.com/Nimblesite/osprey-native/issues/40) |
| [#157](https://github.com/Nimblesite/osprey-native/issues/157) No pinch, and no Cmd or Ctrl with a scroll | high | 🔧 To do | Extends [#40](https://github.com/Nimblesite/osprey-native/issues/40). Blocks [perception#65](https://github.com/Nimblesite/perception/issues/65) |
| [#150](https://github.com/Nimblesite/osprey-native/issues/150) No real key is typed in WinUI's tests | normal | 🔧 To do | [#147](https://github.com/Nimblesite/osprey-native/issues/147) |

### 3. Controls nobody can name [PLAN-MESH-NAMES]

**Cause:** The framework accepts a control without a clear name, so each app and host has to remember. AGENTS.md calls that a framework bug.

**Fix:** Refuse the label at compile time ([#84](https://github.com/Nimblesite/osprey-native/issues/84)). The compiler has to allow it first: [osprey#877](https://github.com/Nimblesite/osprey/issues/877). Until then `Views::unclear` checks it in the suites. Plan: [accessibility](shared-memory.md).

| Issue | Priority | State | Linked to |
| --- | --- | --- | --- |
| [#84](https://github.com/Nimblesite/osprey-native/issues/84) Empty and repeated labels compile | critical | ⏳ Waits for osprey#877 | Root of [#99](https://github.com/Nimblesite/osprey-native/issues/99) |
| [#99](https://github.com/Nimblesite/osprey-native/issues/99) Icon buttons are called "button in …" | high | 🔧 To do for Combobox, the last one seen (0.13.1) | [#84](https://github.com/Nimblesite/osprey-native/issues/84), [#92](https://github.com/Nimblesite/osprey-native/issues/92) |
| [#146](https://github.com/Nimblesite/osprey-native/issues/146) Android: silent elements, unstable ids, no menu key | high | 🔧 To do. Part is on `main` | Its ids belong with [#85](https://github.com/Nimblesite/osprey-native/issues/85). [osprey#627](https://github.com/Nimblesite/osprey/issues/627) is the browser's half |

### 4. Hosts draw the same thing differently [PLAN-MESH-LOOK]

**Cause:** A host may drop or reinterpret a style without an error. The matrix ticks `framed` as a whole, so it said ✓ while FerroUI ignored every colour ([#86](https://github.com/Nimblesite/osprey-native/issues/86)).

**Fix:** Put every frame style field and scene shape in the matrix: drawn, or refused aloud. Plan: [host contract](host-contract.md#1-coverage-matrix-native-hosts-coverage). Goldens (next) keep it true.

| Issue | Priority | State | Linked to |
| --- | --- | --- | --- |
| [#86](https://github.com/Nimblesite/osprey-native/issues/86) FerroUI drops frame styles | high | 📦 On `main` for type, controls and symbols. `mathScale`, `fadeBackdrop` and `selectionGroup` are left | Same silence as [osprey#634](https://github.com/Nimblesite/osprey/issues/634) |
| [#136](https://github.com/Nimblesite/osprey-native/issues/136) Dark select text misses WCAG AA | high | 🔍 Check the release, all states | Same theme fix as [#135](https://github.com/Nimblesite/osprey-native/issues/135) |
| [#135](https://github.com/Nimblesite/osprey-native/issues/135) C ABI host: unchecked checkbox may be invisible | high | 🔍 Check the release. Needs a pixel test | [#136](https://github.com/Nimblesite/osprey-native/issues/136), [#153](https://github.com/Nimblesite/osprey-native/issues/153) |
| [#61](https://github.com/Nimblesite/osprey-native/issues/61) FerroUI draws pictures as flat rectangles | high | 🔍 Check the release | Photos in [#92](https://github.com/Nimblesite/osprey-native/issues/92). [#153](https://github.com/Nimblesite/osprey-native/issues/153) |
| [#137](https://github.com/Nimblesite/osprey-native/issues/137) Android shapes off centre; picture opacity differs | normal | 🔍 Check the release. WinUI needs a pixel test | [#61](https://github.com/Nimblesite/osprey-native/issues/61), [#153](https://github.com/Nimblesite/osprey-native/issues/153) |

### 5. Goldens that don't look [PLAN-MESH-GOLDENS]

**Cause:** The pictures that should catch wrong drawing are missing, or nobody compares them.

**Fix:** One environment key for every host's goldens, then compare all of them in CI. 🎉 No longer blocked: [FerroUI#2256](https://github.com/wieslawsoltes/FerroUI/issues/2256) and [FerroUI#2257](https://github.com/wieslawsoltes/FerroUI/issues/2257) are closed. Plan: [goldens](host-contract.md).

| Issue | Priority | State | Linked to |
| --- | --- | --- | --- |
| [#73](https://github.com/Nimblesite/osprey-native/issues/73) Key goldens by environment | high | 🔧 To do, unblocked | Root of [#53](https://github.com/Nimblesite/osprey-native/issues/53). Comes before [#74](https://github.com/Nimblesite/osprey-native/issues/74) |
| [#74](https://github.com/Nimblesite/osprey-native/issues/74) No goldens of windows drawn by the GPU | normal | 🔧 To do, unblocked | [#73](https://github.com/Nimblesite/osprey-native/issues/73) |
| [#149](https://github.com/Nimblesite/osprey-native/issues/149) Markup preview's goldens are stale and never compared | normal | 🔧 To do | [#73](https://github.com/Nimblesite/osprey-native/issues/73) |
| [#53](https://github.com/Nimblesite/osprey-native/issues/53) One golden set for every system | normal | Shots and comparing shipped. The rest can't hold: text differs by system | Close with [#73](https://github.com/Nimblesite/osprey-native/issues/73) |

### 6. FerroUI can't do what other hosts do [PLAN-MESH-HOSTS]

**Cause:** Apps work around gaps in the main desktop host, Perception most of all.

**Fix:** Serve the process calls in the Rust host ([#152](https://github.com/Nimblesite/osprey-native/issues/152) with [#44](https://github.com/Nimblesite/osprey-native/issues/44)), then let the app take errors ([#160](https://github.com/Nimblesite/osprey-native/issues/160)). Plan: [one desktop host](ferroui.md).

| Issue | Priority | State | Linked to |
| --- | --- | --- | --- |
| [#152](https://github.com/Nimblesite/osprey-native/issues/152) No long-lived child processes | high | 🔧 To do. SwiftUI and WinUI have them | Same code as [#44](https://github.com/Nimblesite/osprey-native/issues/44). Perception passes text through files |
| [#44](https://github.com/Nimblesite/osprey-native/issues/44) Audio priority and error output of child processes | high | 🔍 Check the release. Windows and Linux priority unproven | [#152](https://github.com/Nimblesite/osprey-native/issues/152) |
| [#52](https://github.com/Nimblesite/osprey-native/issues/52) The C ABI host lacks what Studio needs | high | 🔧 To do. The build failure is fixed | [The plan](ferroui.md#2-finish-the-c-abi-host) |
| [#160](https://github.com/Nimblesite/osprey-native/issues/160) Host errors are drawn over the app | normal | 🔧 To do | Shows [#147](https://github.com/Nimblesite/osprey-native/issues/147)'s error in [perception#93](https://github.com/Nimblesite/perception/issues/93). [perception#92](https://github.com/Nimblesite/perception/issues/92) wants them |
| [#163](https://github.com/Nimblesite/osprey-native/issues/163) Embed FerroUI view in a parent window for VST3 | normal | 🔧 To do | [one desktop host](ferroui.md) |
| [#89](https://github.com/Nimblesite/osprey-native/issues/89) GPUI host uses an unmaintained crate | normal | 🔧 In progress: the GPUI host is deleted, its apps run on FerroUI. Left: its dead launch scripts and Casting on phones | [The plan](ferroui.md#1-delete-the-gpui-host), [#105](https://github.com/Nimblesite/osprey-native/issues/105) |

### 7. Answers that outlive their frame [PLAN-MESH-STALE]

**Cause:** An event refers to a place in a frame, or to borrowed memory, after the next frame replaced it.

**Fix:** Stable ids and checked leases. Plan: [lifetime](shared-memory.md).

| Issue | Priority | State | Linked to |
| --- | --- | --- | --- |
| [#107](https://github.com/Nimblesite/osprey-native/issues/107) Event text is read after FerroUI frees it | critical | 🔍 Check the release | Memory safety. [#153](https://github.com/Nimblesite/osprey-native/issues/153) |
| [#85](https://github.com/Nimblesite/osprey-native/issues/85) A size event reaches the wrong control | normal | 🔍 Check the release. The failing journey was never identified | [#146](https://github.com/Nimblesite/osprey-native/issues/146)'s ids |

### 8. The component gallery [PLAN-MESH-GALLERY]

**Cause:** Mostly unbuilt work, not one fault. The browser host's gaps hold it up.

**Fix:** Plan: [gallery](shadcn.md). The upstream five first: they unblock whole groups of previews.

| Issue | Priority | State | Linked to |
| --- | --- | --- | --- |
| [#92](https://github.com/Nimblesite/osprey-native/issues/92) The shadcn gallery isn't fully ported | high | 🔧 To do. 411 of 507 previews live, 156 match (0.13.1) | Waits for [osprey#627](https://github.com/Nimblesite/osprey/issues/627), [osprey#628](https://github.com/Nimblesite/osprey/issues/628), [osprey#629](https://github.com/Nimblesite/osprey/issues/629), [osprey#646](https://github.com/Nimblesite/osprey/issues/646), [osprey#695](https://github.com/Nimblesite/osprey/issues/695). Also [#61](https://github.com/Nimblesite/osprey-native/issues/61), [#99](https://github.com/Nimblesite/osprey-native/issues/99), [osprey#630](https://github.com/Nimblesite/osprey/issues/630), [osprey#642](https://github.com/Nimblesite/osprey/issues/642) |

### 9. The proof workbench [PLAN-MESH-WORKBENCH]

**Cause:** Its main use doesn't work, and its package can't be installed.

**Fix:** Publish first, then [#75](https://github.com/Nimblesite/osprey-native/issues/75). Plan: [remaining apps](apps.md).

| Issue | Priority | State | Linked to |
| --- | --- | --- | --- |
| [#56](https://github.com/Nimblesite/osprey-native/issues/56) The registry doesn't serve the workbench | high | Fixed; 404 on 1 January. ⏳ The user's registry grant and approval | Blocks the workbench in VS Code |
| [#75](https://github.com/Nimblesite/osprey-native/issues/75) A `.lean` file opens as raw text | high | 🔧 To do | After [#56](https://github.com/Nimblesite/osprey-native/issues/56), to reach users |

## Keeping it right [PLAN-INDEX-CHECK]

`make _plan-index` fails until every open issue has one row here with its GitHub priority label (no label means normal). Change the label and the row together, and put a new issue in the mesh whose cause it shares. Set "blocked by" on GitHub too. Only [`/verify-release`](../../.agents/skills/verify-release/SKILL.md) closes an issue and removes its row.
