# Osprey Native builds inside an Osprey workspace [REPO-SPLIT]: ospreylang at scripts/osprey-version with
# this repository laid over it (scripts/workspace.sh) in ~/.cache/osprey-native/workspace, outside the checkout
# so editors never index ospreylang. Every goal lays the workspace down again, then runs its recipe from
# scripts/make/osprey-native.mk there. Everyday targets have plain names; the rest start with `_`.
WORKSPACE ?= $(HOME)/.cache/osprey-native/workspace
RUN = $(MAKE) -C "$(WORKSPACE)" -f scripts/make/osprey-native.mk
RARE := compiler rust-hosts swift-host android-host web-host website-test gpui-smoke gpui-self-test

.PHONY: help test ci website _workspace $(addprefix _,$(RARE))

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

## _workspace: Lay ospreylang, then this repository, into ~/.cache/osprey-native/workspace.
_workspace:
	scripts/workspace.sh "$(WORKSPACE)"

## _<recipe>: Run another recipe in scripts/make/osprey-native.mk: _compiler, _rust-hosts, _swift-host, _android-host, _web-host, _website-test, _gpui-smoke, _gpui-self-test.
$(addprefix _,$(RARE)): _workspace
	$(RUN) $(@:_%=%)
