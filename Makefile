# Osprey Native builds inside an Osprey workspace [REPO-SPLIT]: ospreylang at scripts/osprey-version with
# this repository laid over it (scripts/workspace.sh) in ~/.cache/osprey-native/workspace, outside the checkout
# so editors never index ospreylang. Every goal lays the workspace down again, then runs its recipe from
# scripts/make/osprey-native.mk there. Everyday targets have plain names; the rest start with `_`.
WORKSPACE ?= $(HOME)/.cache/osprey-native/workspace
RUN = $(MAKE) -C "$(WORKSPACE)" -f scripts/make/osprey-native.mk
RARE := ferroui-capi-test ferroui-capi-proofs ferroui-page compiler rust-hosts ferroui-studio swift-host android-host web-host website-test gpui-apps gpui-smoke gpui-self-test gpui-app-self-test gpui-suites app-suites shadcn-suites shadcn-suite ui-doctests shadcn-doctests talon-e2e workbench-bundle design-suites design-models shadcn-oracle shadcn-gallery-content shadcn-gallery-web goldens-suite ferroui-self-test ferroui-app-self-test

.PHONY: help test ci website website-gallery _workspace $(addprefix _,$(RARE))

## help: List the targets.
help:
	@grep -h -E '^## ' Makefile | sed 's/^## //'

## test: The canary: the @osprey/native package suite.
test: _workspace
	$(RUN) canary

## ci: The compiler at scripts/osprey-version, the canary, the Rust hosts (and the SwiftUI host on a Mac), the web host, then the website journeys.
ci: _workspace
	$(RUN) native-ci

## website: Build the Osprey Native website into src/toolchain/osprey-native-website/_site.
website: _workspace
	$(RUN) native-website

## website-gallery: Build the local website with its Osprey WASM gallery embedded.
website-gallery _shadcn-gallery-web: export BIN ?= $(shell command -v osprey)
website-gallery: _workspace
	$(RUN) native-website-gallery

## _plan-index: Check docs/plans/README.md against the open GitHub issues and their priority labels [PLAN-INDEX-CHECK] (needs `gh auth login`).
.PHONY: _plan-index
_plan-index:
	osprey scripts/plan-index.ospml --run --quiet

## _workspace: Lay ospreylang, then this repository, into ~/.cache/osprey-native/workspace.
_workspace:
	scripts/workspace.sh "$(WORKSPACE)"

## _kit-<goal>: Host kits [NATIVE-KIT], from scripts/make/host-kits.mk, pinned to scripts/osprey-version: _kit-cli (the
##               osprey-native launcher's lints and journey), _kits and _kits-any (this system's kits and the shared
##               ones, into target/kits), _kit-e2e (a developer's journey against them).
.PHONY: _kit-cli _kit-launcher _kits _kits-any _kit-index _kit-e2e
_kit-cli _kit-launcher _kits _kits-any _kit-index _kit-e2e: _workspace
	$(MAKE) -C "$(WORKSPACE)" -f scripts/make/host-kits.mk $(@:_%=%) OSPREY_PIN=$(shell sed 's/^v//' scripts/osprey-version)

## _<recipe>: Run another recipe in scripts/make/osprey-native.mk: _ferroui-capi-proofs, _compiler, _ferroui-page, _rust-hosts, _swift-host, _android-host, _web-host, _website-test, _gpui-apps, _gpui-smoke, _gpui-self-test, _gpui-app-self-test, _gpui-suites, _workbench-bundle, _shadcn-suites, _shadcn-suite, _ui-doctests, _shadcn-doctests, _design-suites, _design-models, _shadcn-oracle, _shadcn-gallery-content, _shadcn-gallery-web, _goldens-suite, _ferroui-self-test, _ferroui-app-self-test.
$(addprefix _,$(RARE)): _workspace
	$(RUN) $(@:_%=%)
