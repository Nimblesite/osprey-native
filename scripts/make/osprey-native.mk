# Osprey Native's targets [REPO-SPLIT]. They run from the root of an Osprey workspace: an ospreylang
# checkout with this repository's files laid over it, which `make _workspace` at this repository's root
# builds and ospreylang's `make downstream` lays down. Run from the workspace root: make -f scripts/make/osprey-native.mk <goal>.
include Makefile

.PHONY: ferroui-capi-test shadcn-gallery-content shadcn-oracle design-models workbench-bundle compiler native-ci osprey-lints canary ferroui-studio web-host rust-hosts gpui-host-test ferroui-host-test ferroui-self-test ferroui-app-self-test swift-host swift-host-tally swift-host-linked android-host native-website website-test app-suites shadcn-suites shadcn-suite shadcn-doctests ui-suites goldens-suite goldens-launcher design-suites design-proofs shadcn-capi-test shadcn-wasm-parity talon-e2e \
	gpui-apps gpui-smoke gpui-self-test gpui-headless gpui-app-self-test gpui-suites \
	casting-ios casting-ios-test casting-android casting-android-test casting-mobile-build casting-mobile-tools casting-mobile-transport

## osprey-lints: Every project this repository tracks checks with every analyzer rule, and one warning fails it
##               [NATIVE-LINTS]: --warnings-as-errors counts each warning as an error; an info-level finding
##               is shown, never counted. Every package manifest denies unexampled-export.
osprey-lints:
	for m in $$(git -C .split ls-files '*osprey.toml'); do grep -q '^\[package\]' $$m || continue; \
	  grep -qx 'unexampled-export = "deny"' $$m || { echo "$$m: a package must deny unexampled-export [DOC-EXPORT-EXAMPLE-REQUIRED]"; exit 1; }; done
	jobs=$$(nproc 2>/dev/null || sysctl -n hw.ncpu 2>/dev/null || echo 4); \
	shard="$${LINT_SHARD:-1/1}"; idx="$${shard%/*}"; total="$${shard#*/}"; \
	git -C .split ls-files '*osprey.toml' | while IFS= read -r m; do d=$$(dirname "$$m"); \
	  sz=$$(find "$$d" -maxdepth 3 \( -name '*.osp' -o -name '*.ospml' \) -exec cat {} + 2>/dev/null | wc -c | tr -d ' '); \
	  printf '%d\t%s\n' "$${sz:-0}" "$$d"; done \
	  | sort -rn | cut -f2- | awk -v i="$$idx" -v n="$$total" '(NR - 1) % n == (i - 1)' \
	  | xargs -P "$$jobs" -I {} $(BIN) {} --check --analyse --warnings-as-errors

## canary: The @osprey/native package suite [REPO-SPLIT-CANARY], every documented example's doctest, then its run under each managed memory backend (gc, arc)
##         against tests/expected_output.txt byte for byte. NATIVE_COVERAGE=<file> writes its line
##         coverage there for scripts/coverage.mjs. Every app and host suite runs in ospreylang's CI with
##         this repository laid over it.
NATIVE_COVERAGE ?=
# `osprey test`, failing a suite that ends before its plan (`1..N`) even when it exits 0.
OSPREY_TEST = bash scripts/suite.sh $(BIN)
canary:
	bash scripts/test-suite.sh $(BIN)
	bash .split/scripts/test-workspace.sh
	$(if $(NATIVE_COVERAGE),mkdir -p $(dir $(NATIVE_COVERAGE)))
	$(OSPREY_TEST) src/osprey/packages/native/tests$(if $(NATIVE_COVERAGE), --coverage-json $(NATIVE_COVERAGE))
	$(BIN) src/osprey/packages/native --doctests
	mkdir -p target/canary
	for memory in gc arc; do \
	  (cd src/osprey/packages/native/tests && "$(abspath $(BIN))" . --run --quiet --memory=$$memory) > target/canary/native-$$memory.txt && \
	  diff -u src/osprey/packages/native/tests/expected_output.txt target/canary/native-$$memory.txt || exit 1; \
	done

NATIVE_COVERAGE_DIR ?= target/coverage
COVERAGE_OUT = $(abspath $(NATIVE_COVERAGE_DIR))
PROBE = $(CURDIR)/src/toolchain/hosts/gpui/probe/build
# FerroUI's C library at ospreylang's pin [FERROUI-RAW]: every FerroUI host build links it.
FERROUI_CAPI = FERROUI_CAPI_PREFIX="$${FERROUI_CAPI_PREFIX:-$$(bash $(CURDIR)/scripts/fetch-ferroui-capi.sh)}"
FERROUI_ENV = $(FERROUI_CAPI) OSPREY_NATIVE_APP_DIR="$(PROBE)" OSPREY_RUNTIME_DIR="$(CURDIR)/src/toolchain/compiler/lib" \
	OSPREY_NATIVE_ABI="$(CURDIR)/src/toolchain/compiler/runtime/native_abi.h"
SWIFT_HOST = src/toolchain/hosts/swift
MAC = $(filter Darwin,$(shell uname -s))
# Every desktop application the GPUI host runs [GPUI-HOST-VERIFICATION]: the probe (the host's own folder), Flock and
# Painting and Casting in this repository, Signal Flow in ospreylang. GPUI_APPS= narrows gpui-apps and gpui-smoke.
GPUI_APPS ?= src/toolchain/hosts/gpui src/osprey/examples/gpui/flock src/osprey/examples/gpui/painting \
	src/osprey/packages/signal_flow/app src/osprey/examples/casting
# Each application with the folder holding its self-test.json: the probe's is the probe folder, every other app's the
# folder with its run.sh.
GPUI_SELF_TESTS := $(foreach app,$(GPUI_APPS),$(app):$(if $(filter src/toolchain/hosts/gpui,$(app)),$(app)/probe,$(app)))
# A self-test runs without a window unless GPUI_WINDOW= opens a real one.
GPUI_WINDOW ?= --headless
# The host's run.sh for an application whose archive gpui-apps compiled.
GPUI_RUN = OSPREY_BIN="$(CURDIR)/$(BIN)" OSPREY_GPUI_PREBUILT=1 bash

## ferroui-studio: Perception Studio's event budgets on the FerroUI host [NATIVE-SHM-EVENT] (daw_events, studio_events):
##                 Studio's sources from a Perception checkout (PERCEPTION=, Nimblesite/perception) laid into the
##                 workspace, its registry packages resolved to this checkout's own (scripts/studio-packages.sh),
##                 compiled for the Mac and linked; every event must leave Studio's `event` export within
##                 one display frame. A Mac goal: Studio compiles for the macOS target.
PERCEPTION ?= .perception
STUDIO_APP = $(CURDIR)/target/perception-studio-app
ferroui-studio: _runtime_macos
	git -C "$(PERCEPTION)" ls-files -z -- src/studio src/synth src/osc | tar -C "$(PERCEPTION)" --null -T - -cf - | tar -xf -
	PATH="$(dir $(abspath $(BIN))):$$PATH" bash scripts/studio-packages.sh "$$(bash src/toolchain/hosts/kit/osprey-pkg.sh)" "$(abspath $(BIN))"
	mkdir -p $(STUDIO_APP)
	nice -n 10 $(BIN) src/studio/.osprey/build --compile --target=macos -o $(STUDIO_APP)/libOspreyApp.a
	cd src/toolchain/hosts/ferroui && $(FERROUI_CAPI) \
	    OSPREY_NATIVE_APP_DIR="$(STUDIO_APP)" OSPREY_RUNTIME_DIR="$(CURDIR)/src/toolchain/compiler/lib" \
	    OSPREY_NATIVE_ABI="$(CURDIR)/src/toolchain/compiler/runtime/native_abi.h" \
	    nice -n 10 cargo test --release --features desktop --test studio_events --test daw_events --no-run
	cd src/toolchain/hosts/ferroui && $(FERROUI_CAPI) \
	    OSPREY_NATIVE_APP_DIR="$(STUDIO_APP)" OSPREY_RUNTIME_DIR="$(CURDIR)/src/toolchain/compiler/lib" \
	    OSPREY_NATIVE_ABI="$(CURDIR)/src/toolchain/compiler/runtime/native_abi.h" \
	    /usr/sbin/taskpolicy -a cargo test --release --features desktop --test studio_events --test daw_events -- --nocapture

## gpui-host-test: The GPUI host over the GPUI probe's archive: strict clippy, every warning an error [NATIVE-LINTS],
##                 then its suites with line coverage to $(NATIVE_COVERAGE_DIR)/gpui.lcov.
gpui-host-test: $(if $(MAC),_runtime_macos)
	OSPREY_BIN="$(CURDIR)/$(BIN)" bash src/toolchain/hosts/gpui/run.sh --compile
	python3 src/toolchain/hosts/gpui/dependencies.py
	mkdir -p $(NATIVE_COVERAGE_DIR)
	cd src/toolchain/hosts/gpui && OSPREY_GPUI_APP_DIR="$(PROBE)" cargo clippy --all-targets -- -D warnings
	cd src/toolchain/hosts/gpui && OSPREY_GPUI_APP_DIR="$(PROBE)" cargo llvm-cov clean --workspace
	cd src/toolchain/hosts/gpui && OSPREY_GPUI_APP_DIR="$(PROBE)" cargo llvm-cov --lcov --output-path $(COVERAGE_OUT)/gpui.lcov

## ferroui-raw-test: Run ospreylang's @osprey/ferroui suite (633/633 Clang C11 ABI, headless & golden) and collect its coverage.
ferroui-raw-test:
	mkdir -p $(COVERAGE_OUT)
	@set -eu; prefix="$${FERROUI_CAPI_PREFIX:-$$(bash scripts/fetch-ferroui-capi.sh)}"; \
	  export OSPREY_BIN="$(abspath $(BIN))" CPATH="$$prefix/include" LIBRARY_PATH="$$prefix/lib"; \
	  export DYLD_LIBRARY_PATH="$$prefix/lib" LD_LIBRARY_PATH="$$prefix/lib"; \
	  goldens=src/osprey/packages/ferroui/tests/goldens; \
	  if grep -rlq '^version https://git-lfs.github.com/spec/v1' "$$goldens"; then \
	    git lfs install --local --skip-repo >/dev/null; \
	    git lfs pull https://github.com/Nimblesite/osprey.git --include="$$goldens/**"; \
	  fi; \
	  FERROUI_CAPI_PREFIX="$$prefix" bash scripts/tests/ferroui.sh "$$OSPREY_BIN" target/ferroui-raw-test; \
	  cp target/ferroui-raw-test/*.json "$(COVERAGE_OUT)/"

# Compiles every Lean file in the folder $(1), then audits each with src/osprey/packages/uitest/tests/proofs/Axioms.lean: every theorem may
# rest only on Lean's own axioms, so an `axiom`, a `sorry` or a `native_decide` fails. $(2) names the Lean sources of
# shipped code, which every theorem must be about: one about anything else, such as a hand-written model, fails, and so does
# a folder with no shipped source. The folder's `lean-toolchain` picks the Lean for all of it.
define CHECK_PROOFS
	mkdir -p target/proofs
	@set -eu; root=$(CURDIR); cd $(1); modules=; shipped=; \
	  for source in $(2); do module=$$(basename "$$source" .lean); lean --root="$$root/$$(dirname "$$source")" -DwarningAsError=true -o "$$root/target/proofs/$$module.olean" "$$root/$$source"; shipped="$$shipped $$module"; done; \
	  for proof in *.lean; do LEAN_PATH="$$root/target/proofs" lean -DwarningAsError=true -o "$$root/target/proofs/$${proof%.lean}.olean" "$$proof"; modules="$$modules $${proof%.lean}"; done; \
	  LEAN_PATH="$$root/target/proofs" lean --run "$$root/src/osprey/packages/uitest/tests/proofs/Axioms.lean" $$modules --shipped $$shipped
endef

# The environment every program over FerroUI's C library is compiled and run in.
FERROUI_CAPI_ENV = set -eu; prefix="$${FERROUI_CAPI_PREFIX:-$$(bash scripts/fetch-ferroui-capi.sh)}"; \
	  export OSPREY_BIN="$(abspath $(BIN))" CPATH="$$prefix/include" LIBRARY_PATH="$$prefix/lib"; \
	  export DYLD_LIBRARY_PATH="$$prefix/lib" LD_LIBRARY_PATH="$$prefix/lib";

## ferroui-capi-proofs: Prove the C ABI host's tag arithmetic with Z3 on the LLVM the compiler emits for it, under gc and arc,
##                      and hold every extern to ferroui.h. Needs z3. No Mac needed: CI proves it on Linux.
ferroui-capi-proofs:
	@$(FERROUI_CAPI_ENV) python3 src/toolchain/hosts/ferroui/tests/prove_tags.py

# The C ABI host's suites that open no window, each under each memory backend: independent, so they run side by side.
# Each one's words go to a file until it ends, so no suite prints into another.
FERROUI_CAPI_RUNS := $(foreach suite,capi kinds probe,_ferroui-capi-$(suite)-gc _ferroui-capi-$(suite)-arc)
.PHONY: ferroui-capi-proofs ferroui-capi-headless $(FERROUI_CAPI_RUNS)
$(FERROUI_CAPI_RUNS): _ferroui-capi-%:
	@mkdir -p $(COVERAGE_OUT) target/ferroui-capi
	@$(FERROUI_CAPI_ENV) status=0; \
	  bash scripts/suite.sh "$$OSPREY_BIN" src/toolchain/hosts/ferroui/tests/$(firstword $(subst -, ,$*)) \
	    --memory=$(lastword $(subst -, ,$*)) --coverage-json "$(COVERAGE_OUT)/$*.json" > target/ferroui-capi/$*.log 2>&1 || status=$$?; \
	  echo "== $*"; cat target/ferroui-capi/$*.log; exit $$status

ferroui-capi-headless: $(FERROUI_CAPI_RUNS)

## ferroui-capi-test: Exercise real headless frames under gc and arc, side by side, every documented example of the
##                    host written in Osprey (ferroui_native), then real desktop frames in turn.
ferroui-capi-test:
	mkdir -p $(COVERAGE_OUT)
	$(MAKE) -j3 -f scripts/make/osprey-native.mk ferroui-capi-headless
	@$(FERROUI_CAPI_ENV) "$$OSPREY_BIN" src/osprey/packages/ferroui_native --doctests
	@$(FERROUI_CAPI_ENV) for memory in gc arc; do \
	    python3 src/toolchain/hosts/ferroui/tests/window/run.py --memory=$$memory --coverage-json "$(COVERAGE_OUT)/window-$$memory.json"; \
	  done

## ferroui-host-test: The FerroUI host over the GPUI probe's archive: strict clippy, every warning an error [NATIVE-LINTS],
##                    then its suites with line coverage to $(NATIVE_COVERAGE_DIR)/ferroui.lcov; on a Mac, a real
##                    window's menu bar across menu changes (menu_bar, #51); then ferroui-self-test.
ferroui-host-test: $(if $(MAC),_runtime_macos)
	OSPREY_BIN="$(CURDIR)/$(BIN)" bash src/toolchain/hosts/gpui/run.sh --compile
	mkdir -p $(NATIVE_COVERAGE_DIR)
	cd src/toolchain/hosts/ferroui && $(FERROUI_ENV) cargo clippy --all-targets --features desktop -- -D warnings
	cd src/toolchain/hosts/ferroui && $(FERROUI_ENV) cargo llvm-cov clean --workspace
	cd src/toolchain/hosts/ferroui && $(FERROUI_ENV) cargo llvm-cov --lib --lcov --output-path $(COVERAGE_OUT)/ferroui.lcov
	$(if $(MAC),cd src/toolchain/hosts/ferroui && $(FERROUI_ENV) cargo test --features desktop --test menu_bar)
	$(MAKE) -f scripts/make/osprey-native.mk ferroui-self-test
	$(if $(MAC),$(MAKE) -f scripts/make/osprey-native.mk ferroui-app-self-test)

## ferroui-app-self-test: Each example's own self-test.json on the FerroUI host, its shots held pixel for pixel to its
##                    goldens/ferroui/macos. FERROUI_UPDATE_GOLDENS=1 writes them. A Mac only: no Linux goldens yet.
FERROUI_APPS ?= orrery theme_studio microgrid
ferroui-app-self-test:
	@set -eu; for app in $(FERROUI_APPS); do \
	  from="$(CURDIR)/src/osprey/examples/$$app"; out="$(CURDIR)/target/ferroui-self-test/$$app"; mkdir -p "$$out/app"; \
	  $(BIN) "$$from" --compile --quiet --no-warnings --target=macos -o "$$out/app/libOspreyApp.a" </dev/null; \
	  (cd src/toolchain/hosts/ferroui && $(FERROUI_ENV) OSPREY_NATIVE_APP_DIR="$$out/app" cargo run --features desktop -- \
	    --self-test "$$from/self-test.json" "$$out" --headless --goldens "$$from/goldens/ferroui/macos" $(if $(FERROUI_UPDATE_GOLDENS),--update-goldens)); \
	done

## ferroui-self-test: The probe's self-test.json in a headless FerroUI window [UI-MACHINE-SELF-TEST] (FerroUI's CPU
##                    renderer, no display): each shot's PNG held pixel for pixel to the probe's goldens/ferroui/<os>
##                    (each OS rasterises glyphs its own way: CoreText, FreeType). FERROUI_UPDATE_GOLDENS=1 writes them.
##                    Needs the probe compiled (ferroui-host-test).
FERROUI_UPDATE_GOLDENS ?=
FERROUI_GOLDEN_OS = $(if $(MAC),macos,$(if $(filter Linux,$(shell uname -s)),linux,windows))
ferroui-self-test:
	cd src/toolchain/hosts/ferroui && $(FERROUI_ENV) cargo run --features desktop -- \
	    --self-test "$(CURDIR)/src/toolchain/hosts/gpui/probe/self-test.json" "$(CURDIR)/target/ferroui-self-test" --headless \
	    --goldens "$(CURDIR)/src/toolchain/hosts/gpui/probe/goldens/ferroui/$(FERROUI_GOLDEN_OS)" $(if $(FERROUI_UPDATE_GOLDENS),--update-goldens)

## rust-hosts: The GPUI and FerroUI hosts over the GPUI probe's archive: strict clippy, every warning an error
##             [NATIVE-LINTS], then their suites with line coverage to $(NATIVE_COVERAGE_DIR)/{gpui,ferroui}.lcov.
rust-hosts: gpui-host-test ferroui-host-test

# The line coverage of the SwiftUI suite built in scratch folder $(1), as lcov to $(2). The suite's bundle is
# OspreyHostPackageTests or, under a newer SwiftPM, the test target's own name. What SwiftPM generates into a
# scratch folder, such as the suite's entry point, is build output, not the host's source, so it is left out.
define swift-lcov
	bin=$$(swift build --package-path $(SWIFT_HOST) --scratch-path $(1) --show-bin-path) && suite=$$(ls -d "$$bin"/*.xctest) && \
	    xcrun llvm-cov export -format=lcov -instr-profile "$$bin/codecov/default.profdata" -ignore-filename-regex '/\.build[^/]*/' \
	    "$$suite/Contents/MacOS/$$(basename "$$suite" .xctest)" > $(2)
endef

# The suites that need another application linked than Tally: <name>:<app folder>:<the suites' class prefix>.
SWIFT_LINKED = workbench:src/osprey/packages/workbench/app:WorkbenchLayout painting:src/osprey/examples/gpui/painting:LinkedPainting

## swift-host-tally: The SwiftUI host in Swift 6 mode linked to Tally, with line coverage to
##                   $(NATIVE_COVERAGE_DIR)/swift.lcov, then its launcher's packaging test. macOS only.
swift-host-tally:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	OSPREY_BIN="$(CURDIR)/$(BIN)" bash $(SWIFT_HOST)/view.sh --prepare
	swift test --package-path $(SWIFT_HOST) --scratch-path $(SWIFT_HOST)/.build --enable-code-coverage \
	    $(foreach linked,$(SWIFT_LINKED),--skip $(word 3,$(subst :, ,$(linked))))
	$(call swift-lcov,$(SWIFT_HOST)/.build,$(COVERAGE_OUT)/swift.lcov)
	python3 $(SWIFT_HOST)/Tests/run_test.py

## swift-host-linked: The SwiftUI host suites linked to workbench and painting, with line coverage to
##                    $(NATIVE_COVERAGE_DIR)/swift-<name>.lcov. macOS only.
swift-host-linked:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(foreach linked,$(SWIFT_LINKED),$(call swift-linked,$(subst :, ,$(linked))))

## swift-host-linked-<name>: One of SWIFT_LINKED's suites (workbench, painting), so CI runs them in parallel [CI-SPEED-SWIFT-SOAK].
swift-host-linked-%:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(foreach linked,$(filter $*:%,$(SWIFT_LINKED)),$(call swift-linked,$(subst :, ,$(linked))))
	test -n "$(filter $*:%,$(SWIFT_LINKED))"

## swift-host: The SwiftUI host in Swift 6 mode, every warning an error [NATIVE-LINTS]: its suites linked to Tally, then
##             each of SWIFT_LINKED's suites linked to its own application, each run's line coverage to
##             $(NATIVE_COVERAGE_DIR) (swift.lcov, swift-<name>.lcov), then its launcher's packaging test. macOS only.
swift-host: swift-host-tally swift-host-linked

# One of SWIFT_LINKED's runs, given its three words.
define swift-linked
	OSPREY_SWIFT_APP=$(word 2,$(1)) OSPREY_BIN="$(CURDIR)/$(BIN)" bash $(SWIFT_HOST)/view.sh --prepare
	swift test --package-path $(SWIFT_HOST) --scratch-path $(SWIFT_HOST)/.build-$(word 1,$(1)) --enable-code-coverage --filter $(word 3,$(1))
	$(call swift-lcov,$(SWIFT_HOST)/.build-$(word 1,$(1)),$(COVERAGE_OUT)/swift-$(word 1,$(1)).lcov)

endef

## android-host: The Android host's Kotlin with every warning an error, and every Android lint check an
##               error [NATIVE-LINTS], then its suites on the JVM through its own JNI bridge, linked in turn with each
##               of ANDROID_APPS, each run's line coverage as lcov to $(NATIVE_COVERAGE_DIR)/android-<app>.lcov.
##               Needs ANDROID_HOME and JAVA_HOME.
ANDROID_HOST = src/toolchain/hosts/android
ANDROID_APPS ?= src/osprey/examples/tally src/osprey/examples/storage src/osprey/examples/gpui/painting src/osprey/packages/workbench/app src/osprey/examples/agent
android-host:
	scripts/mobile/gradlew -p $(ANDROID_HOST) --console=plain :host:compileDebugKotlin :host:lintDebug
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(foreach app,$(ANDROID_APPS),$(call android-suites,$(app),$(notdir $(patsubst %/app,%,$(app)))))

# One application's suites over the host's bridge linked with it, given its folder and name.
define android-suites
	OSPREY_ANDROID_APP=$(1) OSPREY_ANDROID_NAME=$(2) OSPREY_BIN="$(CURDIR)/$(BIN)" bash $(ANDROID_HOST)/jvm-bridge.sh
	scripts/mobile/gradlew -p $(ANDROID_HOST) --console=plain -Posprey.jvm=$(2) :host:testDebugUnitTest :host:createDebugUnitTestCoverageReport
	tr '<' '\n' < $(ANDROID_HOST)/host/build/reports/coverage/test/debug/report.xml | awk -F'"' -v root=$(ANDROID_HOST)/host/src/main/java/ \
	    '/^package name=/ {package = $$2} /^sourcefile name=/ {print "SF:" root package "/" $$2} \
	     /^line nr=/ {print "DA:" $$2 "," $$6} /^\/sourcefile/ {print "end_of_record"}' > $(NATIVE_COVERAGE_DIR)/android-$(2).lcov

endef

## web-host: The browser host's strict type check, then its suites with no browser: its WASI imports, capabilities, bridge,
##           session and entry. Fails under 95% line, branch or function coverage, and writes its
##           lcov to $(NATIVE_COVERAGE_DIR)/web-host.lcov for scripts/coverage.mjs.
web-host:
	node src/toolchain/vscode-extension/scripts/generate-native-abi.mjs
	npm ci --prefix src/toolchain/hosts/web --no-audit --no-fund
	npm run lint --prefix src/toolchain/hosts/web
	npm test --prefix src/toolchain/hosts/web
	mkdir -p $(NATIVE_COVERAGE_DIR)
	sed 's#^SF:#SF:src/toolchain/hosts/web/#' src/toolchain/hosts/web/coverage/lcov.info > $(NATIVE_COVERAGE_DIR)/web-host.lcov

## app-suites: The suites of the apps no host suite drives, which ospreylang's CI ran before the split [REPO-SPLIT]:
##             Storage, the mobile Inbox domain and Talon Bank, with line coverage to $(NATIVE_COVERAGE_DIR),
##             then ui-suites.
app-suites:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(OSPREY_TEST) src/osprey/examples/storage/test --coverage-json $(COVERAGE_OUT)/storage.json
	$(OSPREY_TEST) src/osprey/examples/mobile/inbox/test
	$(OSPREY_TEST) src/osprey/examples/talon/app/test --coverage-json $(COVERAGE_OUT)/talon.json
	$(MAKE) -f scripts/make/osprey-native.mk ui-suites

## shadcn-suites: @osprey/shadcn's UI and letters suites and the shadcn gallery's recording, examples and journeys, one
##                after another. CI runs each as its own parallel job: make shadcn-suite SUITE=<name> [CI-PHASES].
SHADCN_SUITE_gallery = src/osprey/examples/shadcn_gallery/test
SHADCN_SUITE_gallery-letters = src/osprey/packages/shadcn/letters/tests
SHADCN_SUITE_ui = src/osprey/packages/shadcn/ui/tests
SHADCN_SUITE_gallery-previews = src/osprey/examples/shadcn_gallery/examples/recording/tests
SHADCN_SUITE_gallery-examples = src/osprey/examples/shadcn_gallery/examples/tests
SHADCN_SUITE_gallery-journeys = src/osprey/examples/shadcn_gallery/journeys
SHADCN_SUITES = gallery gallery-letters ui gallery-previews gallery-examples gallery-journeys
shadcn-suites:
	for suite in $(SHADCN_SUITES); do $(MAKE) -f scripts/make/osprey-native.mk shadcn-suite SUITE=$$suite || exit 1; done

## shadcn-suite: One suite of SHADCN_SUITES, SUITE=<name>, with line coverage to $(NATIVE_COVERAGE_DIR)/shadcn-<name>.json.
shadcn-suite:
	test -n "$(SHADCN_SUITE_$(SUITE))" || { echo "SUITE must be one of: $(SHADCN_SUITES)"; exit 1; }
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(if $(filter gallery-previews,$(SUITE)),$(OSPREY_TEST) src/osprey/examples/shadcn_gallery/examples/recording/data/tests)
	$(OSPREY_TEST) $(SHADCN_SUITE_$(SUITE)) --coverage-json $(COVERAGE_OUT)/shadcn-$(SUITE).json

# The launcher every golden test compares with [NATIVE-GOLDENS], built from this tree.
GOLDENS_LAUNCHER = $(CURDIR)/target/launcher/release/osprey-native
goldens-launcher:
	cd src/toolchain/hosts/kit && cargo build --release --target-dir "$(CURDIR)/target/launcher"

## goldens-suite: uitest::Goldens against real screenshots [NATIVE-GOLDENS]: one passes within its allowed percentage of
##                difference and fails above it.
goldens-suite: goldens-launcher
	mkdir -p $(NATIVE_COVERAGE_DIR)
	OSPREY_NATIVE="$(GOLDENS_LAUNCHER)" $(OSPREY_TEST) src/osprey/packages/uitest/tests/goldens --coverage-json $(COVERAGE_OUT)/uitest-goldens.json

## ui-suites: The UI-machine suites [UI-MACHINE-TEST], each package's doctests and the proof workbench, moved from ospreylang
##            [REPO-SPLIT-NATIVE-APPS]: @osprey/uitest, @osprey/signal_flow, the graphics and vscode packages, the workbench's own suites and doctests,
##            the workbench built for every target it ships to, its goal-fault regression [WORKBENCH-GOALS] and
##            its committed proof exports byte-checked against the pinned corpus and its package [[assets]] against its files.
ui-suites:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	for package in uitest signal_flow graphics vscode markup; do \
	  $(OSPREY_TEST) src/osprey/packages/$$package/tests --coverage-json $(COVERAGE_OUT)/$$package.json || exit 1; \
	done
	for package in uitest signal_flow graphics vscode markup; do \
	  $(BIN) src/osprey/packages/$$package --doctests || exit 1; \
	done
	$(MAKE) -f scripts/make/osprey-native.mk goldens-suite
	$(OSPREY_TEST) src/osprey/packages/workbench/tests --coverage-json $(COVERAGE_OUT)/workbench.json
	$(BIN) src/osprey/packages/workbench --doctests
	for target in wasm32 macos ios-sim; do \
	  $(BIN) src/osprey/packages/workbench/app --llvm --quiet --no-warnings --target=$$target > target/workbench-$$target.ll && \
	  grep -q define target/workbench-$$target.ll || exit 1; \
	done
	bash scripts/workbench-goal-fault.sh $(BIN)
	python3 scripts/proof/workbench-proof-assets.py src/osprey/packages/workbench --check
	python3 scripts/workbench-package.py --check
	python3 scripts/proof/test-workbench-proof-assets.py
	python3 scripts/proof/test-workbench-navier-lesson.py

## design-suites: @osprey/design, @osprey/shadcn, Material M3, generic Conformance across all 25 shadcn components,
##                C ABI request/JSON suites, design doctests and the Osprey guide example, with coverage to $(NATIVE_COVERAGE_DIR).
design-suites: shadcn-gallery-content
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(BIN) src/osprey/packages/design --doctests
	for memory in gc arc; do \
	  $(OSPREY_TEST) src/osprey/packages/design/tests/kit --memory=$$memory --coverage-json $(COVERAGE_OUT)/design-kit-$$memory.json || exit 1; \
	  $(OSPREY_TEST) src/osprey/packages/design/tests/material --memory=$$memory --coverage-json $(COVERAGE_OUT)/design-material-$$memory.json || exit 1; \
	  $(OSPREY_TEST) src/osprey/packages/shadcn/tests --memory=$$memory --coverage-json $(COVERAGE_OUT)/shadcn-$$memory.json || exit 1; \
	  $(OSPREY_TEST) src/osprey/packages/shadcn/capi/tests --memory=$$memory --coverage-json $(COVERAGE_OUT)/shadcn-capi-$$memory.json || exit 1; \
	done
	mkdir -p target && $(BIN) src/osprey/examples/shadcn_guide --run --quiet > target/shadcn-guide.out && diff -u src/osprey/examples/shadcn_guide/expected_output.txt target/shadcn-guide.out

## shadcn-doctests: @osprey/shadcn's and the shadcn gallery's documentation examples (sharded in CI with OSPREY_DOCTEST_SHARD) [DOC-DOCTEST-HARNESS].
shadcn-doctests:
	$(BIN) src/osprey/packages/shadcn --doctests
	$(BIN) src/osprey/examples/shadcn_gallery --doctests

## shadcn-gallery-content: [SHADCN-GALLERY-WHOLE] Every component page of shadcn's, held to upstream at the pin byte for byte and
##                read with no word or preview lost. UPDATE=1 brings the pages over again.
shadcn-gallery-content:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	for memory in gc arc; do \
	  UPDATE=$(UPDATE) $(OSPREY_TEST) src/osprey/examples/shadcn_gallery/content/tests --memory=$$memory --coverage-json $(COVERAGE_OUT)/shadcn-gallery-content-$$memory.json || exit 1; \
	done

## design-models: Every model.ospml in @osprey/design, @osprey/shadcn, the shadcn oracle, its gallery and @osprey/uitest is what typeDiagram
##                generates from the .td beside it; UPDATE=1 writes them instead. The generator is ospreylang's, with the
##                typediagram-core release pinned here by its digest.
TYPEDIAGRAM_VERSION := 0.14.0
TYPEDIAGRAM_SHA256 := 70b9c89a39a1b32cbfca03cb4f7e35850ab190f5b3f75d8c41476f42990ee257
DESIGN_MODELS := packages/design/design.td:packages/design/src:design packages/shadcn/parts.td:packages/shadcn/src/parts_model.ospml:shadcn packages/shadcn/catalog.td:packages/shadcn/src/catalog.ospml:shadcn packages/shadcn/shadcn.td:packages/shadcn/src:shadcn packages/shadcn/tests/oracle/oracle.td:packages/shadcn/tests/oracle:shadcn_oracle packages/uitest/uitest.td:packages/uitest/src:uitest examples/shadcn_gallery/content/content.td:examples/shadcn_gallery/content/src:shadcn_content \
	examples/shadcn_gallery/gallery.td:examples/shadcn_gallery/src:gallery examples/shadcn_gallery/examples/recording/recording.td:examples/shadcn_gallery/examples/recording/src/model.ospml:preview examples/shadcn_gallery/examples/examples.td:examples/shadcn_gallery/examples/src/examples_model.ospml:shadcn_examples \
	packages/shadcn/letters/letters.td:packages/shadcn/letters/src:shadcn_letters packages/shadcn/ui/ui.td:packages/shadcn/ui/src:shadcn_ui packages/shadcn/ui/selecting.td:packages/shadcn/ui/src/selecting_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/chart.td:packages/shadcn/ui/src/chart_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/calendar.td:packages/shadcn/ui/src/calendar_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/questionnaire.td:packages/shadcn/ui/src/questionnaire_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/icons.td:packages/shadcn/ui/src/icons_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/presets.td:packages/shadcn/ui/src/presets_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/base_slots.td:packages/shadcn/ui/src/base_slots_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/base_props.td:packages/shadcn/ui/src/base_props_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/traits.td:packages/shadcn/ui/src/traits_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/elements.td:packages/shadcn/ui/src/element_model.ospml:shadcn_ui
DESIGN_MODELS += packages/shadcn/ui/emojis.td:packages/shadcn/ui/src/emojis_model.ospml:shadcn_ui
DESIGN_MODELS += examples/microgrid/microgrid.td:examples/microgrid/src:microgrid
design-models:
	mkdir -p target/typediagram
	cd target/typediagram && npm pack --silent typediagram-core@$(TYPEDIAGRAM_VERSION) >/dev/null
	echo "$(TYPEDIAGRAM_SHA256)  target/typediagram/typediagram-core-$(TYPEDIAGRAM_VERSION).tgz" | shasum -a 256 -c -
	tar -xzf target/typediagram/typediagram-core-$(TYPEDIAGRAM_VERSION).tgz -C target/typediagram
	@set -eu; for one in $(DESIGN_MODELS); do \
	  schema=src/osprey/$${one%%:*}; rest=$${one#*:}; dest=$${rest%%:*}; ns=$${rest#*:}; \
	  case "$$dest" in *.ospml) model=src/osprey/$$dest ;; *) model=src/osprey/$$dest/model.ospml ;; esac; \
	  made=target/typediagram/$$ns-$$(basename "$$model"); \
	  node scripts/make/osprey-schema.mjs target/typediagram/package/dist "$$schema" "$$made" "$$ns"; \
	  $(BIN) fmt "$$made" >/dev/null; \
	  if [ -n "$(UPDATE)" ]; then cp "$$made" ".split/$$model"; cp "$$made" "$$model"; fi; \
	  cmp "$$made" "$$model" || { echo "$$model is not what $$schema generates: run make _design-models UPDATE=1"; exit 1; }; \
	done

## shadcn-oracle: The golden pictures [DESIGN-CORE-VERIFY]: every component drawn from Osprey's styles in a headless Chromium, held to
##                shadcn's own pixel for pixel, to its committed golden and to the committed measurements. UPDATE=1 writes the
##                goldens and measurements into this repository; ONLY=<component> draws one. The browser is Playwright's.
##                It works in this workspace's own target/shadcn-oracle, so two workspaces never collide, and keeps its
##                goldens by the system and browser that drew them [NATIVE-GOLDENS-KEY].
ORACLE_PLAYWRIGHT := 1.64.1
# The browser that release installs, so every machine draws with the same one.
ORACLE_CHROMIUM := 1248
ORACLE_SYSTEM = $(if $(MAC),macos-$(firstword $(subst ., ,$(shell sw_vers -productVersion))),$(shell uname -s))
shadcn-oracle: goldens-launcher
	ls "$(HOME)"/Library/Caches/ms-playwright/chromium_headless_shell-$(ORACLE_CHROMIUM)/*/chrome-headless-shell "$(HOME)"/.cache/ms-playwright/chromium_headless_shell-$(ORACLE_CHROMIUM)/*/chrome-headless-shell >/dev/null 2>&1 || npx --yes playwright@$(ORACLE_PLAYWRIGHT) install chromium-headless-shell
	chromium=$$(ls -d "$(HOME)"/Library/Caches/ms-playwright/chromium_headless_shell-$(ORACLE_CHROMIUM)/*/chrome-headless-shell "$(HOME)"/.cache/ms-playwright/chromium_headless_shell-$(ORACLE_CHROMIUM)/*/chrome-headless-shell 2>/dev/null); \
	cd "$(CURDIR)" && CHROMIUM="$$chromium" GOLDENS_ENVIRONMENT="$(ORACLE_SYSTEM)-chromium-$(ORACLE_CHROMIUM)" OSPREY_NATIVE="$(GOLDENS_LAUNCHER)" OSPREY_UPDATE_GOLDENS=$(if $(UPDATE),1) SHADCN_ONLY=$(ONLY) "$(abspath $(BIN))" test src/osprey/packages/shadcn/tests/oracle && \
	CHROMIUM="$$chromium" LUCIDE_REACT_DIR="$(CURDIR)/target/shadcn-oracle/node_modules/lucide-react" \
	  TABLER_REACT_DIR="$(CURDIR)/target/shadcn-oracle/node_modules/@tabler/icons-react" \
	  SHADCN_ROOT="$(CURDIR)/src/osprey/packages/shadcn" SHADCN_ICON_HTML="$(CURDIR)/target/shadcn-oracle/icons.html" \
	  "$(abspath $(BIN))" test src/osprey/packages/shadcn/tests/icons

## design-proofs: Lean 4 proofs about the Lean sources the compiler builds into the code ([MATH-CODE]): @osprey/design ColourMath,
##                gallery Tiling and microgrid GridMath. A theorem about anything else is refused.
design-proofs:
	$(call CHECK_PROOFS,src/osprey/packages/design/proofs,src/osprey/packages/design/src/ColourMath.lean)
	$(call CHECK_PROOFS,src/osprey/examples/shadcn_gallery/proofs,src/osprey/examples/shadcn_gallery/src/Tiling.lean)
	$(call CHECK_PROOFS,src/osprey/examples/microgrid/proofs,src/osprey/examples/microgrid/src/GridMath.lean)

## shadcn-capi-test: Build libshadcn C library for this OS (plus iOS/iOS-Sim/Android headers on macOS), run C11 tests +
##                   20,000-call flat memory check, package binaries-only archive and verify cleanroom C guide example.
shadcn-capi-test: $(if $(MAC),_runtime_macos _runtime_ios_arc _runtime_ios_sim_arc)
	OSPREY_BIN="$(abspath $(BIN))" bash scripts/shadcn-capi.sh test
	OSPREY_BIN="$(abspath $(BIN))" bash scripts/shadcn-capi.sh package

## shadcn-wasm-parity: Build standalone shadcn.wasm, validate with wasm-validate, and prove byte-for-byte parity
##                     across Native Osprey, C ABI, Node WASI wasm32 and browser-shim wasm32 for all 25 components.
shadcn-wasm-parity:
	OSPREY_BIN="$(abspath $(BIN))" bash scripts/shadcn-capi.sh wasm
	OSPREY_BIN="$(abspath $(BIN))" bash scripts/shadcn-capi.sh parity

include scripts/make/ferroui-page.mk

## shadcn-gallery-web: [SHADCN-GALLERY-FERROUI] The gallery's Osprey module beside FerroUI's, which paints it on one canvas.
.PHONY: shadcn-gallery-web web-bundle-deps
SHADCN_GALLERY_WEB := $(CURDIR)/src/toolchain/hosts/web/build/shadcn
shadcn-gallery-web: web-bundle-deps ferroui-page
	OSPREY_BIN="$(abspath $(BIN))" node src/toolchain/hosts/web/scripts/build.mjs \
	    --app src/osprey/examples/shadcn_gallery --title "shadcn component gallery" \
	    --out "$(SHADCN_GALLERY_WEB)" --ferroui "$(FERROUI_PAGE_SITE)"
	$(BIN) src/osprey/examples/shadcn_gallery/content --run --quiet --warnings-as-errors > "$(SHADCN_GALLERY_WEB)/routes.json"

## workbench-bundle: The proof workbench as the bundle the Osprey VSIX picks up [WORKBENCH-VSIX-DEPLOY]: the suite that
##                   refuses every malformed bundle, the @osprey/workbench package published into a folder registry as the
##                   registry checks it, then osprey-workbench-any.tar.gz in $(WORKBENCH_OUT). Needs the
##                   wasm32 toolchain (a WASI sysroot, wasm-ld and _runtime_wasm).
WORKBENCH_OUT ?= $(CURDIR)/target/workbench-bundle
workbench-bundle:
	OSPREY_BIN="$(CURDIR)/$(BIN)" python3 scripts/test-workbench-bundle.py
	rm -rf target/workbench-registry
	"$$(bash src/toolchain/hosts/kit/osprey-pkg.sh)" publish --folder target/workbench-registry --project src/osprey/packages/workbench
	OSPREY_BIN="$(CURDIR)/$(BIN)" python3 scripts/workbench-bundle.py "$(WORKBENCH_OUT)"

## talon-e2e: Talon Bank built for the web host against its ledger, then its Playwright suites and its journey
##            against its goldens.
talon-e2e: web-bundle-deps
	node src/toolchain/hosts/web/scripts/build.mjs --app src/osprey/examples/talon/app --title "Talon Bank" \
	    --out src/toolchain/hosts/web/build/talon --argument http://127.0.0.1:18790
	cd src/osprey/examples/talon/playwright-e2e-tests && npm ci --no-audit --no-fund && npx playwright install --with-deps chromium
	cd src/osprey/examples/talon/playwright-e2e-tests && npx playwright test && npx playwright test -c journey.config.js

web-bundle-deps:
	npm ci --prefix src/toolchain/hosts/web --no-audit --no-fund
	# The web build bundles the extension's shared UI styles and its icon font.
	npm ci --prefix src/toolchain/vscode-extension --no-audit --no-fund

## compiler: The C runtime archives and the release osprey binary this product builds with.
compiler: _runtime
	$(COMPILER_BUILD)

## native-ci: Every Osprey Native check this system can run: the canary, the Rust hosts, the SwiftUI host on a
##            Mac, the web host, then the website and its journeys.
native-ci: compiler osprey-lints canary design-models rust-hosts $(if $(MAC),swift-host ferroui-capi-proofs ferroui-capi-test design-proofs) web-host website-test app-suites shadcn-suites design-suites shadcn-doctests shadcn-capi-test talon-e2e shadcn-wasm-parity

## native-website: Build the Osprey Native website (Eleventy) into src/toolchain/osprey-native-website/_site.
native-website:
	cd src/toolchain/osprey-native-website && npm ci --no-audit --no-fund
	$(MAKE) -C src/toolchain/osprey-native-website build

.PHONY: shadcn-gallery-website native-website-gallery
shadcn-gallery-website: shadcn-gallery-web
	SHADCN_GALLERY_BUNDLE="$(SHADCN_GALLERY_WEB)" $(MAKE) -f scripts/make/osprey-native.mk native-website

native-website-gallery: shadcn-gallery-website
	cd src/toolchain/osprey-native-website && OSPREY_BIN="$(abspath $(BIN))" SHADCN_GALLERY_BUNDLE="$(SHADCN_GALLERY_WEB)" npx playwright test tests/shadcn-section.spec.mjs

.PHONY: website-gallery-goldens
website-gallery-goldens: $(if $(SHADCN_GALLERY_BUNDLE),native-website,shadcn-gallery-website) goldens-launcher
	cd src/toolchain/osprey-native-website && npx playwright install chromium
	cd src/toolchain/osprey-native-website && OSPREY_NATIVE="$(GOLDENS_LAUNCHER)" SHADCN_GALLERY_BUNDLE="$(or $(SHADCN_GALLERY_BUNDLE),$(SHADCN_GALLERY_WEB))" SHADCN_GALLERY_GOLDENS=1 npx playwright test tests/shadcn-section.spec.mjs tests/shadcn-upstream.spec.mjs --grep 'goldens|upstream'

## website-test: The Osprey Native website's browser journeys against its built site, writing the
##               line coverage of its script to $(NATIVE_COVERAGE_DIR)/website.lcov.
website-test: native-website
	cd src/toolchain/osprey-native-website && npx playwright install --with-deps chromium && OSPREY_BIN="$(abspath $(BIN))" npm test
	mkdir -p $(NATIVE_COVERAGE_DIR)
	sed 's#^SF:#SF:src/toolchain/osprey-native-website/#' src/toolchain/osprey-native-website/coverage/site.lcov > $(NATIVE_COVERAGE_DIR)/website.lcov

## gpui-apps: Every desktop app's archive for this system, compiled in parallel with $(BIN): the probe, Flock, Painting,
##           Signal Flow and Casting (GPUI_APPS= narrows them). The Mac slice needs _runtime_macos.
gpui-apps: $(if $(MAC),_runtime_macos)
	pids=; \
	for app in $(GPUI_APPS); do OSPREY_BIN="$(CURDIR)/$(BIN)" bash $$app/run.sh --compile & pids="$$pids $$!"; done; \
	status=0; for pid in $$pids; do wait $$pid || status=1; done; exit $$status

## gpui-smoke: Every desktop app started in the GPUI host without a window, its smoke.jsonl replayed through the real C
##             boundary; the probe's has no script and taps its Add button. [GPUI-HOST-VERIFICATION]
gpui-smoke: gpui-apps
	for app in $(GPUI_APPS); do $(GPUI_RUN) $$app/run.sh --smoke || exit 1; done

## gpui-self-test: Every desktop app's self-test.json on the GPUI host, the scripts the WinUI host runs too
##                  [UI-MACHINE-SELF-TEST]: without a window unless GPUI_WINDOW= opens one. Each app's records go to
##                  target/gpui-self-test/<app>.
gpui-self-test: gpui-apps
	for pair in $(GPUI_SELF_TESTS); do \
		app=$${pair%%:*}; script=$${pair##*:}; \
		$(GPUI_RUN) $$app/run.sh --self-test "$(CURDIR)/$$script/self-test.json" "$(CURDIR)/target/gpui-self-test/$$(basename $$script)" $(GPUI_WINDOW) || exit 1; \
	done

## gpui-headless: Every desktop app's headless smoke and headless self-test back to back per app so each relinks once.
gpui-headless: gpui-apps
	for pair in $(GPUI_SELF_TESTS); do \
		app=$${pair%%:*}; script=$${pair##*:}; \
		$(GPUI_RUN) $$app/run.sh --smoke || exit 1; \
		$(GPUI_RUN) $$app/run.sh --self-test "$(CURDIR)/$$script/self-test.json" "$(CURDIR)/target/gpui-self-test/$$(basename $$script)" --headless || exit 1; \
	done

## gpui-app-self-test: One app's self-test.json on the GPUI host [UI-MACHINE-SELF-TEST]: APP_DIR=<the folder with run.sh>,
##                      SCRIPT_DIR=<the folder with self-test.json>, GPUI_WINDOW= for a real window.
gpui-app-self-test: $(if $(MAC),_runtime_macos)
	$(COMPILER_BUILD)
	OSPREY_BIN="$(CURDIR)/$(BIN)" bash $(APP_DIR)/run.sh --self-test "$(CURDIR)/$(SCRIPT_DIR)/self-test.json" "$(CURDIR)/target/gpui-self-test/$(notdir $(SCRIPT_DIR))" $(GPUI_WINDOW)

## gpui-suites: Flock's, Painting's, Casting's, Orrery's and Theme Studio's host-free suites [UI-MACHINE-TEST] and Painting's comparison script against stubs,
##              with each app's line coverage in $(NATIVE_COVERAGE_DIR)/{flock,painting,casting,orrery,theme-studio}.json for scripts/coverage.mjs.
gpui-suites:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(OSPREY_TEST) src/osprey/examples/gpui/flock/test --coverage-json $(COVERAGE_OUT)/flock.json
	$(OSPREY_TEST) src/osprey/examples/gpui/painting/test --coverage-json $(COVERAGE_OUT)/painting.json
	$(OSPREY_TEST) src/osprey/examples/casting/test --coverage-json $(COVERAGE_OUT)/casting.json
	$(OSPREY_TEST) src/osprey/examples/orrery/test --coverage-json $(COVERAGE_OUT)/orrery.json
	$(OSPREY_TEST) src/osprey/examples/theme_studio/test --coverage-json $(COVERAGE_OUT)/theme-studio.json
	$(OSPREY_TEST) src/osprey/examples/microgrid/test --coverage-json $(COVERAGE_OUT)/microgrid.json
	python3 src/osprey/examples/gpui/painting/reference/compare_test.py

## agent: Open Osprey Agent, the coding agent on @osprey/native, on the SwiftUI host. PROJECT names the folder it works
##        in; the key comes from DEEPSEEKKEY in the repository's .env.
agent:
	$(MAKE) build _runtime_macos
	bash src/osprey/examples/agent/run.sh "$(or $(PROJECT),$(CURDIR))"

## agent-test: Osprey Agent's turn logic and its real update path, with scripted completions: no network, no window.
##             First, each project run.sh builds type checks within 120 seconds, or the user gets no window and no error.
agent-test: _runtime
	$(COMPILER_BUILD)
	for project in . test test-app; do perl -e 'alarm 120; exec @ARGV' $(BIN) src/osprey/examples/agent/$$project --check --quiet >/dev/null || exit 1; done
	set -o pipefail && $(BIN) src/osprey/examples/agent/test --run --quiet --no-warnings | awk '{print; last = $$0} END {exit last !~ / 0 failed$$/}'
	$(BIN) src/osprey/examples/agent/test-app --run --quiet --no-warnings

## agent-headless: Osprey Agent's whole UI on the SwiftUI host, the model a test double, against its goldens.
##                 [UI-MACHINE-SELF-TEST]
agent-headless: _runtime_macos
	$(COMPILER_BUILD)
	OSPREY_BIN="$(CURDIR)/$(BIN)" bash src/osprey/examples/agent/self-test.sh

## agent-live: Osprey Agent in a real window with real DeepSeek calls, checked by acceptance tests the agent never sees
##             and an LLM judge. Spends tokens; the key is DEEPSEEKKEY in .env.
agent-live: _runtime_macos
	$(COMPILER_BUILD)
	OSPREY_BIN="$(CURDIR)/$(BIN)" bash src/osprey/examples/agent/self-test.sh --live

## agent-qwen: Local only: ospreylang's Qwen server lane `ui` runs the real Agent window on Osprey Qwen and its GGUF, real coding and tools,
##             screenshot goldens and a direct Qwen judgement. No doubles.
agent-qwen: _runtime _runtime_macos_arc
	$(COMPILER_BUILD)
	$(MAKE) _qwen-lanes LANES=ui

## casting-ios: Build and open the casting player in an iPhone simulator.
casting-ios:
	bash src/osprey/examples/casting/ios/run.sh

## casting-ios-test: The casting player's native UI journey in an iPhone simulator; OSPREY_SIMULATOR_VISIBLE=1 shows it,
##                   OSPREY_UPDATE_GOLDENS=1 rewrites its screenshot goldens.
casting-ios-test:
	OSPREY_SIMULATOR_VISIBLE=$(or $(OSPREY_SIMULATOR_VISIBLE),0) bash src/osprey/examples/casting/ios/test.sh

## casting-android: Build and open the casting player on the Android device named by OSPREY_ANDROID_SERIAL.
casting-android:
	bash src/osprey/examples/casting/android/run.sh

## casting-android-test: The casting player's native journeys on that device, recording screenshots;
##                       OSPREY_UPDATE_GOLDENS=1 rewrites the goldens.
casting-android-test: casting-android
	python3 src/osprey/examples/casting/mobile_test.py android

## casting-mobile-build: Cross-compile the casting C ABI; TARGET selects ios, ios-sim, android-arm64 or android-x64.
casting-mobile-build:
	bash src/osprey/examples/casting/mobile-build.sh $(or $(TARGET),ios-sim)

## casting-mobile-tools: The mobile apps' tool regressions.
casting-mobile-tools:
	python3 src/osprey/examples/casting/test_mobile_tools.py

## casting-mobile-transport: The native Cast TLS transport against a real loopback receiver; PLATFORM=ios or android.
casting-mobile-transport:
	bash src/osprey/examples/casting/mobile-transport-test.sh $(or $(PLATFORM),ios)
