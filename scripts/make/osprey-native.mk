# Osprey Native's targets [REPO-SPLIT]. They run from the root of an Osprey workspace: an ospreylang
# checkout with this repository's files laid over it, which `make _workspace` at this repository's root
# builds and ospreylang's `make downstream` lays down. Run from the workspace root: make -f scripts/make/osprey-native.mk <goal>.
include Makefile

.PHONY: compiler native-ci canary native-website gpui-smoke gpui-self-test

## canary: The @osprey/native package suite [REPO-SPLIT-CANARY]. NATIVE_COVERAGE=<file> writes its line
##         coverage there for scripts/coverage.mjs. Every app and host suite runs in ospreylang's CI with
##         this repository laid over it.
NATIVE_COVERAGE ?=
canary:
	$(if $(NATIVE_COVERAGE),mkdir -p $(dir $(NATIVE_COVERAGE)))
	$(BIN) test src/osprey/packages/native/tests$(if $(NATIVE_COVERAGE), --coverage-json $(NATIVE_COVERAGE))

## compiler: The C runtime archives and the release osprey binary this product builds with.
compiler: _runtime
	$(COMPILER_BUILD)

## native-ci: Every Osprey Native check this host can run: the canary, then the website build.
native-ci: compiler canary native-website

## native-website: Build the Osprey Native website (Eleventy) into src/toolchain/osprey-native-website/_site.
native-website:
	cd src/toolchain/osprey-native-website && npm ci --no-audit --no-fund
	$(MAKE) -C src/toolchain/osprey-native-website build

## gpui-smoke: Every desktop app's headless smoke in the GPUI host.
gpui-smoke:
	$(MAKE) _gpui-smoke

## gpui-self-test: Every desktop app's headless self-test in the GPUI host.
gpui-self-test:
	$(MAKE) _gpui-self-test
