# Host kits [NATIVE-KIT]: the osprey-native launcher, each host as the archive a developer fetches, and
# the developer's journey against them. Run from the root of an Osprey workspace, like osprey-native.mk:
# make -f scripts/make/host-kits.mk <goal>.
include scripts/make/osprey-native.mk

.PHONY: kit-cli kit-launcher kit-lint kits kits-any kit-index kit-e2e

KIT = src/toolchain/hosts/kit
KITS_OUT ?= $(CURDIR)/target/kits
# The compiler release the kits are pinned to [NATIVE-KIT-PIN]: scripts/osprey-version without its `v`.
OSPREY_PIN ?= $(shell $(BIN) --version | sed -n '1s/^osprey //p')
OSPREY_NATIVE_VERSION ?= 0.0.0-dev
KIT_ENV = OSPREY_BIN="$(CURDIR)/$(BIN)" OSPREY_PIN="$(OSPREY_PIN)" OSPREY_NATIVE_VERSION="$(OSPREY_NATIVE_VERSION)" \
	OSPREY_RUNTIME_DIR="$(CURDIR)/src/toolchain/compiler/lib"
WINDOWS = $(filter MINGW% MSYS% CYGWIN%,$(shell uname -s))
# The hosts built for this system: GPUI and FerroUI everywhere (#17), FerroUI on its C ABI on macOS and Linux
# [FERROUI-CAPI-HOST], SwiftUI's source kit on a Mac, WinUI on Windows.
KIT_HOSTS ?= gpui ferroui $(if $(WINDOWS),winui,ferroui-capi) $(if $(MAC),swift)
# The hosts whose kit is the same on every system.
KIT_HOSTS_ANY ?= web android
# The hosts the journey drives on this system.
KIT_E2E ?= gpui $(if $(MAC),swift)
LAUNCHER = $(KIT)/target/release/osprey-native

## kit-cli: The osprey-native launcher and the golden comparison it runs [NATIVE-GOLDENS]: strict clippy, every warning an
##          error [NATIVE-LINTS], then their suites with line coverage to $(NATIVE_COVERAGE_DIR)/{goldens,kit}.lcov.
kit-cli:
	mkdir -p $(NATIVE_COVERAGE_DIR)
	set -e; for crate in goldens kit; do \
	  (cd src/toolchain/hosts/$$crate && cargo clippy --all-targets -- -D warnings && cargo llvm-cov clean --workspace && \
	    cargo llvm-cov --lcov --output-path $(COVERAGE_OUT)/$$crate.lcov); \
	done

## kit-launcher: The release build of osprey-native, at $(LAUNCHER) whatever target folder the workspace configures,
##               stamped with $(OSPREY_NATIVE_VERSION): a launcher takes only kits of its own version [NATIVE-KIT-PIN].
kit-launcher:
	cd $(KIT) && OSPREY_NATIVE_VERSION="$(OSPREY_NATIVE_VERSION)" cargo build --release --target-dir target
	$(LAUNCHER) --version | grep -Fx "osprey-native $(OSPREY_NATIVE_VERSION)"

## kit-lint: GPUI and FerroUI as their kits build them, loading the application's library at launch [NATIVE-KIT-LOAD]:
##           strict clippy with every warning an error [NATIVE-LINTS]. The other host goals build them linked instead.
kit-lint:
	python3 src/toolchain/hosts/gpui/dependencies.py
	cd src/toolchain/hosts/gpui && OSPREY_HOST_KIT=1 OSPREY_NATIVE_ABI="$(CURDIR)/src/toolchain/compiler/runtime/native_abi.h" \
		cargo clippy --release --all-targets --target-dir target -- -D warnings
	cd src/toolchain/hosts/ferroui && FERROUI_CAPI_PREFIX="$${FERROUI_CAPI_PREFIX:-$$(bash $(CURDIR)/scripts/fetch-ferroui-capi.sh)}" \
		OSPREY_HOST_KIT=1 OSPREY_NATIVE_ABI="$(CURDIR)/src/toolchain/compiler/runtime/native_abi.h" \
		cargo clippy --release --all-targets --features desktop --target-dir target -- -D warnings

## kits: This system's host kits [NATIVE-KIT-ARCHIVE] in $(KITS_OUT) (KIT_HOSTS= narrows them). The Mac kits need
##       _runtime_macos for the ARC runtime an application's library links.
kits: $(if $(MAC),_runtime_macos)
	for host in $(KIT_HOSTS); do $(KIT_ENV) bash $(KIT)/build-kit.sh $$host "$(KITS_OUT)" || exit 1; done

## kits-any: The kits every system shares: the browser host, the package sources and Android's source kit.
kits-any:
	node src/toolchain/vscode-extension/scripts/generate-native-abi.mjs
	npm ci --prefix src/toolchain/hosts/web --no-audit --no-fund
	npm ci --prefix src/toolchain/vscode-extension --no-audit --no-fund
	for host in $(KIT_HOSTS_ANY); do $(KIT_ENV) bash $(KIT)/build-kit.sh $$host "$(KITS_OUT)" || exit 1; done

## kit-index: kits.json for the archives in $(KITS_OUT) [NATIVE-KIT-INDEX].
kit-index:
	python3 $(KIT)/index.py "$(KITS_OUT)" "$(OSPREY_NATIVE_VERSION)"

## kit-e2e: A developer's journey with the built launcher and kits [NATIVE-KIT-E2E]: new, build and, for a host
##          that runs without a window, run (KIT_E2E= names the hosts), with the pinned osprey-pkg fetching
##          the registry packages. Build the kits first: kits, kits-any.
kit-e2e: kit-launcher kit-index
	OSPREY_BIN="$(CURDIR)/$(BIN)" OSPREY_PKG="$$(bash $(KIT)/osprey-pkg.sh)" bash $(KIT)/e2e.sh $(LAUNCHER) "$(KITS_OUT)" $(KIT_E2E)
