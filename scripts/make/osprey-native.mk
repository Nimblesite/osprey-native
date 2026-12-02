# Osprey Native's targets [REPO-SPLIT]. They run from the root of an Osprey workspace: an ospreylang
# checkout with this repository's files laid over it, which `make _workspace` at this repository's root
# builds and ospreylang's `make downstream` lays down. Run from the workspace root: make -f scripts/make/osprey-native.mk <goal>.
include Makefile

.PHONY: compiler native-ci canary web-host web-lint web-tests rust-hosts rust-lint rust-tests swift-host swift-lint android-host android-lint android-tests native-website website-test app-suites talon-e2e \
	gpui-apps gpui-smoke gpui-self-test gpui-app-self-test gpui-suites \
	casting-ios casting-ios-test casting-android casting-android-test casting-mobile-build casting-mobile-tools casting-mobile-transport

## canary: The @osprey/native package suite [REPO-SPLIT-CANARY], then its run under each managed memory backend (gc, arc)
##         against tests/expected_output.txt byte for byte. NATIVE_COVERAGE=<file> writes its line
##         coverage there for scripts/coverage.mjs. Every app and host suite runs in ospreylang's CI with
##         this repository laid over it.
NATIVE_COVERAGE ?=
canary:
	$(if $(NATIVE_COVERAGE),mkdir -p $(dir $(NATIVE_COVERAGE)))
	$(BIN) test src/osprey/packages/native/tests$(if $(NATIVE_COVERAGE), --coverage-json $(NATIVE_COVERAGE))
	mkdir -p target/canary
	for memory in gc arc; do \
	  $(BIN) src/osprey/packages/native/tests --run --quiet --memory=$$memory > target/canary/native-$$memory.txt && \
	  diff -u src/osprey/packages/native/tests/expected_output.txt target/canary/native-$$memory.txt || exit 1; \
	done

NATIVE_COVERAGE_DIR ?= target/coverage
COVERAGE_OUT = $(abspath $(NATIVE_COVERAGE_DIR))
PROBE = $(CURDIR)/src/toolchain/hosts/gpui/probe/build
FERROUI_ENV = OSPREY_NATIVE_APP_DIR="$(PROBE)" OSPREY_RUNTIME_DIR="$(CURDIR)/src/toolchain/compiler/lib" \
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

## rust-hosts: rust-lint, then rust-tests.
rust-hosts: rust-lint rust-tests

# cargo-llvm-cov's instrumented environment, so a suite built in CI's checks phase runs from cache in its tests phase.
LLVM_COV_ENV = eval "$$(cargo llvm-cov show-env --sh 2>/dev/null)" &&
GPUI_CARGO = cd src/toolchain/hosts/gpui && export OSPREY_GPUI_APP_DIR="$(PROBE)" &&
FERROUI_CARGO = cd src/osprey/packages/ferroui && export $(FERROUI_ENV) &&

## rust-lint: The GPUI and FerroUI hosts over the GPUI probe's archive: rustfmt's layout and strict clippy, every warning
##            an error [NATIVE-LINTS], then their suites built for line coverage without running them.
rust-lint: $(if $(MAC),_runtime_macos)
	bash src/toolchain/hosts/gpui/run.sh --compile
	python3 src/toolchain/hosts/gpui/dependencies.py
	$(GPUI_CARGO) cargo fmt --check
	$(FERROUI_CARGO) cargo fmt --check
	$(GPUI_CARGO) cargo clippy --release --all-targets -- -D warnings
	$(FERROUI_CARGO) cargo clippy --release --all-targets -- -D warnings
	$(GPUI_CARGO) $(LLVM_COV_ENV) cargo test --release --no-run
	$(FERROUI_CARGO) $(LLVM_COV_ENV) cargo test --release --lib --no-run

## rust-tests: The GPUI and FerroUI suites, as rust-lint built them, with line coverage to
##             $(NATIVE_COVERAGE_DIR)/{gpui,ferroui}.lcov. Stale profiles are dropped first.
rust-tests: $(if $(MAC),_runtime_macos)
	bash src/toolchain/hosts/gpui/run.sh --compile
	python3 src/toolchain/hosts/gpui/dependencies.py
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(GPUI_CARGO) $(LLVM_COV_ENV) cargo llvm-cov clean --profraw-only && cargo test --release && \
	    cargo llvm-cov report --release --lcov --output-path $(COVERAGE_OUT)/gpui.lcov
	$(FERROUI_CARGO) $(LLVM_COV_ENV) cargo llvm-cov clean --profraw-only && cargo test --release --lib && \
	    cargo llvm-cov report --release --lcov --output-path $(COVERAGE_OUT)/ferroui.lcov

# The line coverage of the SwiftUI suite built in scratch folder $(1), as lcov to $(2). The suite's bundle is
# OspreyHostPackageTests or, under a newer SwiftPM, the test target's own name. What SwiftPM generates into a
# scratch folder, such as the suite's entry point, is build output, not the host's source, so it is left out.
define swift-lcov
	bin=$$(swift build --package-path $(SWIFT_HOST) --scratch-path $(1) --show-bin-path) && suite=$$(ls -d "$$bin"/*.xctest) && \
	    xcrun llvm-cov export -format=lcov -instr-profile "$$bin/codecov/default.profdata" -ignore-filename-regex '/\.build[^/]*/' \
	    "$$suite/Contents/MacOS/$$(basename "$$suite" .xctest)" > $(2)
endef

# The suites that need another application linked than Tally: <name>:<app folder>:<the suites' class prefix>.
SWIFT_LINKED = workbench:src/osprey/workbench:WorkbenchLayout painting:src/osprey/examples/gpui/painting:LinkedPainting

## swift-host: The SwiftUI host in Swift 6 mode, every warning an error [NATIVE-LINTS]: its suites linked to Tally, then
##             each of SWIFT_LINKED's suites linked to its own application, each run's line coverage to
##             $(NATIVE_COVERAGE_DIR) (swift.lcov, swift-<name>.lcov), then its launcher's packaging test. macOS only.
## swift-lint: The SwiftUI host and its suites built in Swift 6 mode, every warning an error, linked to Tally.
swift-lint: _runtime_macos
	OSPREY_BIN="$(CURDIR)/$(BIN)" bash $(SWIFT_HOST)/view.sh --prepare
	swift build --package-path $(SWIFT_HOST) --scratch-path $(SWIFT_HOST)/.build --build-tests --enable-code-coverage

swift-host: _runtime_macos
	mkdir -p $(NATIVE_COVERAGE_DIR)
	OSPREY_BIN="$(CURDIR)/$(BIN)" bash $(SWIFT_HOST)/view.sh --prepare
	swift test --package-path $(SWIFT_HOST) --scratch-path $(SWIFT_HOST)/.build --enable-code-coverage \
	    $(foreach linked,$(SWIFT_LINKED),--skip $(word 3,$(subst :, ,$(linked))))
	$(call swift-lcov,$(SWIFT_HOST)/.build,$(COVERAGE_OUT)/swift.lcov)
	$(foreach linked,$(SWIFT_LINKED),$(call swift-linked,$(subst :, ,$(linked))))
	python3 $(SWIFT_HOST)/Tests/run_test.py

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
ANDROID_APPS ?= src/osprey/examples/tally src/osprey/examples/storage src/osprey/examples/gpui/painting src/osprey/workbench src/osprey/examples/agent
android-host: android-lint android-tests

## android-lint: The Android host's Kotlin with every warning an error and every Android lint check an error.
android-lint:
	scripts/mobile/gradlew -p $(ANDROID_HOST) --console=plain :host:compileDebugKotlin :host:lintDebug

## android-tests: The Android host's suites over each of ANDROID_APPS, with line coverage.
android-tests:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(foreach app,$(ANDROID_APPS),$(call android-suites,$(app),$(notdir $(app))))

# One application's suites over the host's bridge linked with it, given its folder and name.
define android-suites
	OSPREY_ANDROID_APP=$(1) OSPREY_BIN="$(CURDIR)/$(BIN)" bash $(ANDROID_HOST)/jvm-bridge.sh
	scripts/mobile/gradlew -p $(ANDROID_HOST) --console=plain -Posprey.jvm=$(2) :host:testDebugUnitTest :host:createDebugUnitTestCoverageReport
	tr '<' '\n' < $(ANDROID_HOST)/host/build/reports/coverage/test/debug/report.xml | awk -F'"' -v root=$(ANDROID_HOST)/host/src/main/java/ \
	    '/^package name=/ {package = $$2} /^sourcefile name=/ {print "SF:" root package "/" $$2} \
	     /^line nr=/ {print "DA:" $$2 "," $$6} /^\/sourcefile/ {print "end_of_record"}' > $(NATIVE_COVERAGE_DIR)/android-$(2).lcov

endef

## web-host: The browser host's strict type check, then its suites with no browser: its WASI imports, capabilities, bridge,
##           session and entry. Fails under 95% line, branch or function coverage, and writes its
##           lcov to $(NATIVE_COVERAGE_DIR)/web-host.lcov for scripts/coverage.mjs.
web-host: web-lint web-tests

## web-lint: The browser host's strict type check.
web-lint:
	node src/toolchain/vscode-extension/scripts/generate-native-abi.mjs
	npm ci --prefix src/toolchain/hosts/web --no-audit --no-fund
	npm run lint --prefix src/toolchain/hosts/web

## web-tests: The browser host's suites with no browser, with line coverage.
web-tests:
	node src/toolchain/vscode-extension/scripts/generate-native-abi.mjs
	npm ci --prefix src/toolchain/hosts/web --no-audit --no-fund
	npm test --prefix src/toolchain/hosts/web
	mkdir -p $(NATIVE_COVERAGE_DIR)
	sed 's#^SF:#SF:src/toolchain/hosts/web/#' src/toolchain/hosts/web/coverage/lcov.info > $(NATIVE_COVERAGE_DIR)/web-host.lcov

## app-suites: The suites of the apps no host suite drives, which ospreylang's CI ran before the split [REPO-SPLIT]:
##             Storage, the shared mobile Inbox domain and Talon Bank's app, with line coverage to $(NATIVE_COVERAGE_DIR).
app-suites:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(BIN) test src/osprey/examples/storage/test --coverage-json $(COVERAGE_OUT)/storage.json
	$(BIN) src/osprey/examples/mobile/inbox/test --run
	$(BIN) test src/osprey/examples/talon/app/test --coverage-json $(COVERAGE_OUT)/talon.json

## talon-e2e: Talon Bank built for the web host against its ledger, then its Playwright suites and its journey
##            against its goldens.
talon-e2e:
	npm ci --prefix src/toolchain/hosts/web --no-audit --no-fund
	# The web build bundles the extension's shared UI styles and its icon font.
	npm ci --prefix src/toolchain/vscode-extension --no-audit --no-fund
	node src/toolchain/hosts/web/scripts/build.mjs --app src/osprey/examples/talon/app --title "Talon Bank" \
	    --out src/toolchain/hosts/web/build/talon --argument http://127.0.0.1:18790
	cd src/osprey/examples/talon/playwright-e2e-tests && npm ci --no-audit --no-fund && npx playwright install --with-deps chromium
	cd src/osprey/examples/talon/playwright-e2e-tests && npx playwright test && npx playwright test -c journey.config.js

## compiler: The C runtime archives and the release osprey binary this product builds with.
compiler: _runtime
	$(COMPILER_BUILD)

## native-ci: Every Osprey Native check this system can run: the canary, the Rust hosts, the SwiftUI host on a
##            Mac, the web host, then the website and its journeys.
native-ci: compiler canary rust-hosts $(if $(MAC),swift-host) web-host website-test app-suites talon-e2e

## native-website: Build the Osprey Native website (Eleventy) into src/toolchain/osprey-native-website/_site.
native-website:
	cd src/toolchain/osprey-native-website && npm ci --no-audit --no-fund
	$(MAKE) -C src/toolchain/osprey-native-website build

## website-test: The Osprey Native website's browser journeys against its built site, writing the
##               line coverage of its script to $(NATIVE_COVERAGE_DIR)/website.lcov.
website-test: native-website
	cd src/toolchain/osprey-native-website && npx playwright install --with-deps chromium && npm test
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

## gpui-app-self-test: One app's self-test.json on the GPUI host [UI-MACHINE-SELF-TEST]: APP_DIR=<the folder with run.sh>,
##                      SCRIPT_DIR=<the folder with self-test.json>, GPUI_WINDOW= for a real window.
gpui-app-self-test: $(if $(MAC),_runtime_macos)
	$(COMPILER_BUILD)
	OSPREY_BIN="$(CURDIR)/$(BIN)" bash $(APP_DIR)/run.sh --self-test "$(CURDIR)/$(SCRIPT_DIR)/self-test.json" "$(CURDIR)/target/gpui-self-test/$(notdir $(SCRIPT_DIR))" $(GPUI_WINDOW)

## gpui-suites: Flock's, Painting's and Casting's host-free suites [UI-MACHINE-TEST] and Painting's comparison script against stubs,
##              with each app's line coverage in $(NATIVE_COVERAGE_DIR)/{flock,painting,casting}.json for scripts/coverage.mjs.
gpui-suites:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	$(BIN) test src/osprey/examples/gpui/flock/test --coverage-json $(COVERAGE_OUT)/flock.json
	$(BIN) test src/osprey/examples/gpui/painting/test --coverage-json $(COVERAGE_OUT)/painting.json
	$(BIN) test src/osprey/examples/casting/test --coverage-json $(COVERAGE_OUT)/casting.json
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
