# Osprey Native's targets [REPO-SPLIT]. They run from the root of an Osprey workspace: an ospreylang
# checkout with this repository's files laid over it, which `make _workspace` at this repository's root
# builds and ospreylang's `make downstream` lays down. Run from the workspace root: make -f scripts/make/osprey-native.mk <goal>.
include Makefile

.PHONY: compiler native-ci canary web-host rust-hosts swift-host android-host native-website website-test gpui-smoke gpui-self-test

## canary: The @osprey/native package suite [REPO-SPLIT-CANARY]. NATIVE_COVERAGE=<file> writes its line
##         coverage there for scripts/coverage.mjs. Every app and host suite runs in ospreylang's CI with
##         this repository laid over it.
NATIVE_COVERAGE ?=
canary:
	$(if $(NATIVE_COVERAGE),mkdir -p $(dir $(NATIVE_COVERAGE)))
	$(BIN) test src/osprey/packages/native/tests$(if $(NATIVE_COVERAGE), --coverage-json $(NATIVE_COVERAGE))

NATIVE_COVERAGE_DIR ?= target/coverage
COVERAGE_OUT = $(abspath $(NATIVE_COVERAGE_DIR))
PROBE = $(CURDIR)/src/toolchain/hosts/gpui/probe/build
FERROUI_ENV = OSPREY_NATIVE_APP_DIR="$(PROBE)" OSPREY_RUNTIME_DIR="$(CURDIR)/src/toolchain/compiler/lib" \
	OSPREY_NATIVE_ABI="$(CURDIR)/src/toolchain/compiler/runtime/native_abi.h"
SWIFT_HOST = src/toolchain/hosts/swift
MAC = $(filter Darwin,$(shell uname -s))

## rust-hosts: The GPUI and FerroUI hosts over the GPUI probe's archive: strict clippy, every warning an error
##             [NATIVE-LINTS], then their suites with line coverage to $(NATIVE_COVERAGE_DIR)/{gpui,ferroui}.lcov.
rust-hosts: $(if $(MAC),_runtime_macos)
	bash src/toolchain/hosts/gpui/run.sh --compile
	python3 src/toolchain/hosts/gpui/dependencies.py
	mkdir -p $(NATIVE_COVERAGE_DIR)
	cd src/toolchain/hosts/gpui && OSPREY_GPUI_APP_DIR="$(PROBE)" cargo clippy --release --all-targets -- -D warnings
	cd src/toolchain/hosts/gpui && OSPREY_GPUI_APP_DIR="$(PROBE)" cargo llvm-cov --release --lcov --output-path $(COVERAGE_OUT)/gpui.lcov
	cd src/osprey/packages/ferroui && $(FERROUI_ENV) cargo clippy --release --all-targets -- -D warnings
	cd src/osprey/packages/ferroui && $(FERROUI_ENV) cargo llvm-cov --release --lib --lcov --output-path $(COVERAGE_OUT)/ferroui.lcov

## swift-host: The SwiftUI host in Swift 6 mode, every warning an error [NATIVE-LINTS]: its suites with line
##             coverage to $(NATIVE_COVERAGE_DIR)/swift.lcov, then its launcher's packaging test. macOS only.
swift-host:
	swift test --package-path $(SWIFT_HOST) --enable-code-coverage --skip WorkbenchLayout
	python3 $(SWIFT_HOST)/Tests/run_test.py
	mkdir -p $(NATIVE_COVERAGE_DIR)
	bin=$$(swift build --package-path $(SWIFT_HOST) --show-bin-path) && xcrun llvm-cov export -format=lcov \
	    -instr-profile "$$bin/codecov/default.profdata" "$$bin/OspreyHostPackageTests.xctest/Contents/MacOS/OspreyHostPackageTests" \
	    > $(COVERAGE_OUT)/swift.lcov

## android-host: The Android host's Kotlin with every warning an error, and every Android lint check an
##               error [NATIVE-LINTS]. Needs ANDROID_HOME.
android-host:
	scripts/mobile/gradlew -p src/toolchain/hosts/android --console=plain :host:compileDebugKotlin :host:lintDebug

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

## compiler: The C runtime archives and the release osprey binary this product builds with.
compiler: _runtime
	$(COMPILER_BUILD)

## native-ci: Every Osprey Native check this system can run: the canary, the Rust hosts, the SwiftUI host on a
##            Mac, the web host, then the website and its journeys.
native-ci: compiler canary rust-hosts $(if $(MAC),swift-host) web-host website-test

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

## gpui-smoke: Every desktop app's headless smoke in the GPUI host.
gpui-smoke:
	$(MAKE) _gpui-smoke

## gpui-self-test: Every desktop app's headless self-test in the GPUI host.
gpui-self-test:
	$(MAKE) _gpui-self-test
