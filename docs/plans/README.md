# Plans

Each plan is one deliverable with its own checklist; the specs in [docs/specs](../specs) are the contracts.

## Design systems [DESIGN-SYSTEM]

- [shadcn-gallery](shadcn-gallery.md): **before every other shadcn plan**: shadcn's component gallery, every page, tab and preview, in Osprey [SHADCN-GALLERY]
- [design-shadcn-core](design-shadcn-core.md): **first**: the shadcn Osprey package and its C ABI, then typed names in place of strings [DESIGN-CORE] [SHADCN-PACKAGE] [DESIGN-CORE-CABI] [SHADCN-TYPED]
- [design-native-styled](design-native-styled.md): one styled Button on FerroUI, web, iOS and Android [DESIGN-NATIVE]
- [design-components](design-components.md): the 25 shadcn components on Osprey Native [SHADCN-COMPONENTS]
- [design-release](design-release.md): the gallery, starter package and release [DESIGN-SYSTEM-TEMPLATE-START]
- [shadcn-dashboard](shadcn-dashboard.md): shadcn's standard dashboard in Osprey, in a browser and out of one [SHADCN-DASHBOARD]

## Hosts and apps

- [ferroui-capi-host](ferroui-capi-host.md): FerroUI C ABI host in Osprey (`@osprey/ferroui-native`) and FerroUI → ospreylang → osprey-native binding ownership [FERROUI-CAPI-HOST] [FERROUI-RAW]
- [ferroui-retarget](ferroui-retarget.md): move every GPUI app to FerroUI and delete the GPUI host [NATIVE-FERROUI-RETARGET]
- [ci-speed](ci-speed.md): faster CI and build-only incremental releases [CI-SPEED-RELEASE-CARRY]
- [host-goldens](host-goldens.md): pixel-identical goldens of every app on every host, in pinned environments [NATIVE-GOLDENS]
- [native-host-contract](native-host-contract.md): framework neutrality, the conformance suite and the coverage matrix [NATIVE-HOSTS-NEUTRAL] [NATIVE-HOSTS-CONFORMANCE] [NATIVE-HOSTS-COVERAGE]
- [web-host](web-host.md): the shared web renderer and the browser host [NATIVE-HOSTS-FAMILY]
- [winui-host](winui-host.md): the WinUI host's remaining capabilities, packaging and scenes [WINUI-HOST-CAPABILITIES]
- [phone-hosts](phone-hosts.md): SwiftUI and Android on phones [NATIVE-HOSTS-MOBILE]
- [storage](storage/README.md): Storage, read-only, with a background index, questions, duplicate files, a CLI and MCP, in priority order [STORAGE-PLAN]
- [remaining-apps](remaining-apps.md): Inbox, Counter, Workbench, Bank, GPT-2 and Tally [NATIVE-APPS-ALL]
- [casting-mobile](casting-mobile.md): Casting on iOS and Android [CAST-MOBILE-GPUI]

## Shared-memory bridge [NATIVE-SHM]

- [shm-schema](shm-schema.md): boundary models, generated views and tdbin codecs
- [shm-lifetime](shm-lifetime.md): allocator, snapshots, budgets, delivery and shutdown
- [shm-browser](shm-browser.md): wasm views, workers and the VS Code transport [NATIVE-SHM-WIRE]
- [shm-accessibility](shm-accessibility.md): semantic trees and assistive-technology journeys [NATIVE-SHM-ACCESSIBILITY]
- [shm-acceptance](shm-acceptance.md): measurements, fixtures, fuzzing and deleting the old bridge [NATIVE-SHM-VERIFY]

## Developer experience [NATIVE-DX]

- [native-dx-host-kits](native-dx-host-kits.md): prebuilt host kits that load the app [NATIVE-DX-HOSTKIT]
- [native-dx-cli](native-dx-cli.md): the `osprey native` commands, the template and the install guide [NATIVE-DX-CLI]
- [ui-markup](ui-markup.md): declarative `.screen` markup, lossless CST, retentive bidirectional lens, `tdbin` packs and Osprey UI Designer [UI-MARKUP]
