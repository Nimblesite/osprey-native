# Osprey Native's targets [REPO-SPLIT]. They run from the root of an Osprey workspace: an ospreylang
# checkout with this repository's files laid over it, which `make _workspace` at this repository's root
# builds and ospreylang's `make downstream` lays down. Run from the workspace root: make -f scripts/make/osprey-native.mk <goal>.
include Makefile

.PHONY: compiler native-ci canary web-host native-website website-test gpui-smoke gpui-self-test

## canary: The @osprey/native package suite [REPO-SPLIT-CANARY]. NATIVE_COVERAGE=<file> writes its line
##         coverage there for scripts/coverage.mjs. Every app and host suite runs in ospreylang's CI with
##         this repository laid over it.
NATIVE_COVERAGE ?=
canary:
	$(if $(NATIVE_COVERAGE),mkdir -p $(dir $(NATIVE_COVERAGE)))
	$(BIN) test src/osprey/packages/native/tests$(if $(NATIVE_COVERAGE), --coverage-json $(NATIVE_COVERAGE))

## web-host: The browser host's strict type check, then its suites with no browser: its WASI imports, capabilities, bridge,
##           session and entry. Fails under 95% line, branch or function coverage, and writes its
##           lcov to $(NATIVE_COVERAGE_DIR)/web-host.lcov for scripts/coverage.mjs.
NATIVE_COVERAGE_DIR ?= target/coverage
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

## native-ci: Every Osprey Native check this host can run: the canary, the web host, then the website and its journeys.
native-ci: compiler canary web-host website-test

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
