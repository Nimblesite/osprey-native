# Plan: the shared-memory bridge [NATIVE-SHM]

Contract: [the shared frame](../specs/applications/0047-OspreyNativeHosts.md#the-shared-frame-native-shm). Index: [plans](README.md).

One schema, allocator, publication path and delivery implementation. Each migration deletes the code it replaces ([NO-LEGACY]). Work from the top.

## 1. Schema and generated views

- [ ] Generate exact signed-64-bit counter/offset accessors with bigint in JavaScript, rejecting negative values and overflow; adjacent identities still collapse at 2^53 under the number mapping (`target/logs/native-shm/lifecycle-numeric-red.json`), and cross-language conformance tests keep the distinction.
- [ ] Declare all boundary models in `src/toolchain/schemas/native.td` (limits, typed errors, ownership descriptors, transport frames) and generate matching Osprey, Rust, Swift, C# and TypeScript views/builders with fixed layouts and exact shared-ABI fingerprints. Check: compile-time cross-language layout checks and deliberate startup mismatch refusal pass.
- [ ] Deliver the missing typeDiagram view/generator support upstream and pin it: the zero-copy reader, schema-driven canonical tdbin codecs, verify-once readers and the numeric representation scene data needs; at that revision verify the local, unpinned changes — bigint model and codec emission for Rust, TypeScript, C#, Swift and Osprey, the tdbin scalar writer, the shared-layout manifest with its 64-byte inline-record limit and the C# logical emitter (verify).
- [ ] Same logical fixtures read identically through all generated views; canonical wire output expands shared DAGs within limits and matches a freshly built equivalent tree; reserved kinds, malformed lengths, hashes and excessive depth/expansion are refused; shared identity is never written to disk.

## 2. Memory, lifetime and delivery

- [ ] Single allocator and handle registry, immutable chunk builder/seal/retain/release protocol, checked references, iterative reclamation and generated lease wrappers. Check: GC/ARC tests reject managed-heap references, prove host-held snapshots survive collection and replacement, and force stale and double-release failures.
- [ ] Complete snapshots, protected owning-root acquisition and atomic logical commit of candidate state, root and commands. Check: every failed preparation leaves state unchanged and emits no command; ASan/TSan, Miri and loom cover the lifetime and interleaving invariants.
- [ ] Finite startup budgets and completion reservations: exhausted queues and allocations return the specified errors without blocking the UI, dropping accepted input or invalidating current snapshots; retained old chunks and shared-DAG expansion count toward their budgets.
- [ ] Remove round-tripped `saved` state, migrate persistence explicitly to versioned tdbin, retain GPU payloads through actual completion and count the necessary uploads and platform copies.
- [ ] Ordered capability delivery, completion admission, precise pointer-motion coalescing and non-reentrant dispatch. Check: a request from a skipped render snapshot still executes once and its completion reaches the application; cancellation, duplicate delivery and stale instances are tested.
- [ ] Compile authored machine JSON to generated constants at build time (direct-memory constants in-process, canonical tdbin for external assets) and delete runtime JSON machine parsing from the bridge; external HTTP, MCP, Cast and config formats stay adapter responsibilities.
- [ ] Close/admission stop, cancellation, ticket drain, executor join and lease drain before unload. Check: delayed GPU and adapter completions cannot touch destroyed state, and `Busy` retains memory safely.

## 3. Browser and VS Code [NATIVE-SHM-WIRE]

- [ ] Browser: read leased wasm views, refresh view epochs on growth, work same-thread without isolation and in a shared worker only with isolation that never blocks or spins the UI thread. Check: both modes verified.
- [ ] Replace the WASI JSON frames with canonical tdbin over the bounded base64 carrier of the actual VS Code transport, verified once before exposing immutable views; unknown versions and malformed input fail before presentation.
- [ ] Write the browser boundary decision ([NATIVE-SHM-WIRE]: direct wasm views, shared memory for cross-thread use, canonical tdbin for VS Code isolation and persistence) into spec 0047, which lacks it today (verify).

## 4. Accessibility [NATIVE-SHM-ACCESSIBILITY]

- [ ] Satisfy [NATIVE-SHM-ACCESSIBILITY]: generated semantic models, coherent render and semantic revisions, keyboard and accessibility focus kept independent, announcements through reliable queues. Check: retained AT callbacks and stale action refusal hold under publication and release races.
- [ ] Record real VoiceOver, Narrator, TalkBack and browser screen-reader journeys on their supported hosts, plus keyboard and switch access, enlarged text, contrast and reduced motion, asserting semantic state, actions and focus at every interaction; state web WCAG 2.2 A/AA applicability and results, and retain manual AT evidence where automation falls short. Screenshots alone never pass this gate.

## 5. Measurement and acceptance [NATIVE-SHM-VERIFY]

- [ ] Record instructions, parsed/serialized/copied bytes, allocations and p50/p99 dispatch/frame timings for Storage's large tree, Flock at 5,000 birds, Casting playback and a long Agent transcript in `src/osprey/packages/native/README.md`, naming hardware, revision, workload and warm/cold conditions; include the ARC framework modes 0–3 baseline (verify).
- [ ] Expand the native and host tests with A/B/C skipped-render commands, slow/pinned readers, allocation failure at each commit stage, full queues, duplicate completions, stale bindings and shutdown with a GPU lease, so every [NATIVE-SHM-VERIFY] row has a fixture.
- [ ] Complete the windowed Casting, Painting and Flock journeys with fresh rendered screenshots and golden comparison on an unlocked desktop (locked-screen runs stop at "the window did not render the requested screenshot frame"). Check: `make -C src/toolchain/targets/macos/tests casting`, `painting` and `flock`.
- [ ] All hosts pass the same logical conformance fixtures and canonical tdbin comparison, with process-local allocation IDs never affecting it; tests and self-test scripts stay readable, converting their inputs at the driver edge.
- [ ] Existing app journeys and goldens pass unchanged on every supported host. Check: guards prove zero JSON parsing/serialization on shared paths and no unlisted copies, counting unavoidable construction, platform and transport copies separately; named external-format adapters are the only exclusions.
- [ ] Run hostile-frame fuzzing, pinned-reader memory stress, shutdown races, GC/ARC lifetime suites and wasm memory-growth tests, keeping receipts for every [NATIVE-SHM-VERIFY] row and all source, schema and generator revisions.
- [ ] Publish before/after measurements for the same four workloads: zero shared-path serialization, no instruction-count regression on any workload, frame-time distributions rather than wall-clock CI thresholds; then delete the obsolete bridge paths, leaving no dual mode or JSON fallback.
- [ ] Add to [NATIVE-SHM-VERIFY] in spec 0047 the grounding references it lacks (Fabric, Rust ownership and synchronization, wasm memory semantics, Metal completion, the typeDiagram wire and reader specifications) (verify).
