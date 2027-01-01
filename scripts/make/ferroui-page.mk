# FerroUI in a web page [SHADCN-GALLERY-FERROUI], included by osprey-native.mk.

## ferroui-page: [SHADCN-GALLERY-FERROUI] The WebAssembly module in which FerroUI paints an Osprey application on a page's
##               canvas, from FerroUI's source at ospreylang's pin with FerroUI's own browser tools, all kept in
##               FERROUI_PAGE_HOME. Builds nothing while its sources are the ones it was made from.
.PHONY: ferroui-page _ferroui-page-source _ferroui-page-build
FERROUI_PAGE_HOME ?= $(HOME)/.cache/osprey-native/ferroui-page
# One folder for each pin: a new pin is new paths to Cargo, which then takes nothing of the old one for it.
FERROUI_PAGE_SRC := $(FERROUI_PAGE_HOME)/pinned/$(shell cat scripts/ferroui-capi-version)
FERROUI_PAGE_CRATE := $(FERROUI_PAGE_HOME)/crate
FERROUI_PAGE_SITE := $(FERROUI_PAGE_CRATE)/target/browser/ferroui-osprey-page
FERROUI_PAGE_HOST := $(CURDIR)/src/toolchain/hosts/ferroui
FERROUI_PIN = $(shell cat scripts/ferroui-capi-version)
FERROUI_PAGE_FROM = scripts/ferroui-capi-version scripts/make/ferroui-page.mk src/toolchain/compiler/runtime/native_abi.h $(shell find $(FERROUI_PAGE_HOST)/browser $(FERROUI_PAGE_HOST)/scene $(FERROUI_PAGE_HOST)/tree $(wildcard $(FERROUI_PAGE_HOST)/*.rs) $(FERROUI_PAGE_HOST)/Cargo.toml -type f | LC_ALL=C sort)
FERROUI_PAGE_MADE = $(shell cat $(FERROUI_PAGE_FROM) | shasum -a 256 | cut -d' ' -f1)
ferroui-page:
	test "$$(cat $(FERROUI_PAGE_SITE)/made-from 2>/dev/null)" = "$(FERROUI_PAGE_MADE)" || $(MAKE) -f scripts/make/osprey-native.mk _ferroui-page-build

_ferroui-page-source:
	mkdir -p $(FERROUI_PAGE_SRC) $(FERROUI_PAGE_CRATE)/wwwroot
	git init --quiet $(FERROUI_PAGE_SRC)
	git -C $(FERROUI_PAGE_SRC) cat-file -e $(FERROUI_PIN) || git -C $(FERROUI_PAGE_SRC) fetch --quiet --depth 1 https://github.com/wieslawsoltes/FerroUI.git $(FERROUI_PIN)
	git -C $(FERROUI_PAGE_SRC) -c advice.detachedHead=false checkout --quiet --force $(FERROUI_PIN)
	git -C $(FERROUI_PAGE_SRC) submodule update --quiet --init --depth 1 third_party/ProGPU
	# Only as a Rust dependency: Skia for the browser cannot be linked into the shared library the crate also names.
	perl -pi -e 's/^crate-type = .*/crate-type = ["rlib"]/' $(FERROUI_PAGE_SRC)/src/FerroUI.CApi/Cargo.toml
	# Cargo rebuilds what is newer than its last build, and a fresh checkout is newer than any restored build. This
	# folder only ever holds the pinned commit, so its files wear one old date and the restored build stands.
	find $(FERROUI_PAGE_SRC) -name .git -prune -o -type f -exec touch -t 200001010000 {} +

_ferroui-page-build: _ferroui-page-source
	bash $(FERROUI_PAGE_SRC)/scripts/browser/setup.sh $(FERROUI_PAGE_HOME)/tools
	sed -e "s|@HOST@|$(FERROUI_PAGE_HOST)|g" -e "s|@FERROUI@|$(FERROUI_PAGE_SRC)|g" $(FERROUI_PAGE_HOST)/browser/page/Cargo.toml.in > $(FERROUI_PAGE_CRATE)/Cargo.toml
	cp $(FERROUI_PAGE_HOST)/browser/page/Cargo.lock $(FERROUI_PAGE_CRATE)/Cargo.lock
	printf '%s\n' '<!doctype html><html><head><title>FerroUI</title>' '</head><body><script type="module" src="start.js"></script></body></html>' > $(FERROUI_PAGE_CRATE)/wwwroot/index.html
	echo 'import "./ferroui-loader.js";' > $(FERROUI_PAGE_CRATE)/wwwroot/start.js
	FERROUI_CAPI_PREFIX=$(FERROUI_PAGE_SRC)/src/FerroUI.CApi FERROUI_BROWSER_WORKSPACE=$(FERROUI_PAGE_CRATE) \
	    bash -c '. $(FERROUI_PAGE_HOME)/tools/env.sh && bash $(FERROUI_PAGE_SRC)/scripts/build-browser.sh ferroui-osprey-page --reuse-webapp --brotli'
	# Skia has the linker leave a function it cannot find to the page, where calling it ends the application: none may be FerroUI's.
	test -s $(FERROUI_PAGE_SITE)/ferroui-osprey-page.js && ! grep -o 'missing function: ferro_[a-z0-9_]*' $(FERROUI_PAGE_SITE)/ferroui-osprey-page.js
	echo "$(FERROUI_PAGE_MADE)" > $(FERROUI_PAGE_SITE)/made-from
