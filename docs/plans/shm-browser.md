# Plan: shared-memory bridge — browser and VS Code [NATIVE-SHM-WIRE]

Contract: [the shared frame](../specs/applications/0047-OspreyNativeHosts.md#the-shared-frame-native-shm). One schema, allocator, publication path and delivery implementation: each migration names and deletes the code it replaces, with no compatibility wrapper, second bridge or dual mode. Siblings: [shm-schema](shm-schema.md), [shm-lifetime](shm-lifetime.md), [shm-browser](shm-browser.md), [shm-accessibility](shm-accessibility.md), [shm-acceptance](shm-acceptance.md). Index: [plans](README.md).

- [ ] Browser: read leased wasm views, refresh view epochs on growth, work same-thread without isolation and in a shared worker only with isolation that never blocks or spins the UI thread. Check: both modes verified.
- [ ] Replace the WASI JSON frames with canonical tdbin over the bounded base64 carrier of the actual VS Code transport, verified once before exposing immutable views; unknown versions and malformed input fail before presentation.
- [ ] Write the browser boundary decision ([NATIVE-SHM-WIRE]: direct wasm views, shared memory for cross-thread use, canonical tdbin for VS Code isolation and persistence) into spec 0047, which lacks it today (verify).
