# Using `@osprey/shadcn` from Osprey and C

`@osprey/shadcn` resolves all 25 components from pinned `shadcn@4.24.1` (`new-york-v4`) into pure `@osprey/design` styles (`BoxStyle` and `StateStyles`). It has no effects, no host bindings and no renderer lock-in, so any Osprey program, C/C++/Swift/Kotlin/Rust caller or WebAssembly host receives byte-identical styles ([DESIGN-CORE-OUTPUTS](../specs/design/DesignCore.md#outputs-design-core-outputs), [SHADCN-PACKAGE](../specs/design/Shadcn.md)).

Both runnable examples below are shown verbatim from the built and output-checked sources in CI:

- Osprey example: [`src/osprey/examples/shadcn_guide/main.ospml`](../../src/osprey/examples/shadcn_guide/main.ospml)
- C11 example: [`src/osprey/examples/shadcn_guide/example.c`](../../src/osprey/examples/shadcn_guide/example.c)

## From Osprey

Neither package is in the registry yet. Until they are, name their folders in your `source_roots`, as [the example's `osprey.toml`](../../src/osprey/examples/shadcn_guide/osprey.toml) does. Once they are on [packages.ospreylang.dev](https://packages.ospreylang.dev), add them to your `osprey.toml`:

```toml
[dependencies]
"@osprey/design" = { epoch = 1, min_release = 1 }
"@osprey/shadcn" = { epoch = 1, min_release = 1 }
```

Query single states with `Shadcn::style`, or pre-resolve all six host-interactive states (`rest`, `hover`, `pressed`, `focus-visible`, `hover,focus-visible`, `pressed,focus-visible`) with `Shadcn::part` + `States::across` so a host renders pointer/focus changes without round-tripping through your app. Components, parts, variants, sizes, states and appearance (`design::Light | design::Dark`) are closed types, so an invalid name fails to compile:

```osprey
// Guide example: using @osprey/shadcn from Osprey ([SHADCN-PACKAGE], [DESIGN-CORE-OUTPUTS]).
// Built, executed and compared against expected_output.txt in CI; shown verbatim in docs/guides/shadcn.md.
namespace shadcn_guide

import design::Colours
import design::States
import shadcn::Cascade
import shadcn::Shadcn

describe (label, result) = match result
    Error msg => Error(message = "error(${label}): ${msg}")
    Success box => Success(value = "${label}: ink=${Colours::hex box.ink} radius=${box.corners.topLeft} ring=${box.ring.width}")

formatAll () =
    comps = Shadcn::components ()
    line1 = "release=${Shadcn::release ()} components=${length comps}"
    defaultBtn = shadcn::Button(part = shadcn::ButtonRoot, variant = shadcn::ButtonDefault, size = shadcn::ButtonSizeDefault, icon = false)
    outlineSmBtn = shadcn::Button(part = shadcn::ButtonRoot, variant = shadcn::ButtonOutline, size = shadcn::ButtonSizeSm, icon = false)
    destructiveLgBtn = shadcn::Button(part = shadcn::ButtonRoot, variant = shadcn::ButtonDestructive, size = shadcn::ButtonSizeLg, icon = false)
    hoverFocus = States::of [design::Hover, design::FocusVisible]
    match describe ("button-default-light", Shadcn::style (defaultBtn, States::rest (), design::Light, 1280))
        Error msg => Error(message = msg)
        Success line2 => match describe ("button-outline-sm-focus-dark", Shadcn::style (outlineSmBtn, hoverFocus, design::Dark, 1280))
            Error msg => Error(message = msg)
            Success line3 => match Shadcn::theme design::Light
                Error msg => Error(message = "theme error: ${msg}")
                Success light => match Shadcn::part (light, 1280, destructiveLgBtn)
                    Error msg => Error(message = "part error: ${msg}")
                    Success drawing =>
                        all = States::across (\st => Cascade::paint (drawing, st), States::rest ())
                        line4 = "state-styles: rest-ink=${Colours::hex all.rest.ink} focus-ring=${all.focused.ring.width}"
                        Success(value = "${line1}\n${line2}\n${line3}\n${line4}")

main () = match formatAll ()
    Error msg =>
        print msg
        1
    Success out =>
        print out
        0
```

Notes:

- Build interaction states with `States::rest ()`, `States::of [design::Hover, design::FocusVisible]`, or the single-state constants (`States::hover`, `States::pressed`, `States::focusVisible`, `States::selected`, `States::open`, `States::invalid`, `States::disabled`).
- Unknown variants, parts belonging to another component, or props a component lacks fail to compile.
- Pass custom complete token sets with `Themes::from (tokens, radius, appearance)` (`design::Light` or `design::Dark`).

## From C (`libshadcn`)

No release carries the library yet; build it with `bash scripts/shadcn-capi.sh package`. A release will carry a binaries-only archive for your platform (`osprey-shadcn-capi-<version>-<target>.tar.gz`, carrying `lib/libshadcn.a` or `lib/libshadcn.dll` and `include/libshadcn.h`, with zero Osprey source files per `[NATIVE-DISTRIBUTION]`).

Generated header exports (`#include "libshadcn.h"`):

| Symbol | Purpose |
| --- | --- |
| `osprey_main(void)` | Initialize the Osprey runtime once before calling any other export (idempotent). |
| `osprey_release_string(const char *)` | Release every string returned by `osprey_shadcn_*` once (never call `free`). |
| `osprey_shadcn_abiVersion(void)` | Returns `1` (the JSON envelope version). |
| `osprey_shadcn_components(void)` | Versioned JSON list of all 25 components, parts, props, defaults and states. |
| `osprey_shadcn_theme(bool dark)` | Versioned JSON theme (`release`, `dark`, `radius`, `radii`, and 31 `tokens`). |
| `osprey_shadcn_style(component, part, props, states, dark, width)` | One resolved `BoxStyle` JSON envelope. |
| `osprey_shadcn_stateStyles(component, part, props, states, dark, width)` | All six host-interactive `StateStyles` slots for a base app state. |
| `osprey_shadcn_styleWith(themeJson, component, part, props, states, width)` | Resolve one `BoxStyle` using a custom complete theme JSON object. |
| `osprey_shadcn_request(rawJson)` | Single JSON request dispatcher (`op`: `abiVersion`, `components`, `theme`, `style`, `stateStyles`, `styleWith`). |

Every string export returns either `{"version":1,"ok":...}` or `{"version":1,"error":{"code":"...","message":"..."}}`. Keep all calls on one thread and release every returned pointer with `osprey_release_string`. Because `libshadcn.a` embeds the Osprey runtime and `osprey_main`, link at most one Osprey static archive per native binary.

```c
// Guide example: using libshadcn from C11 ([DESIGN-CORE-CABI]).
// Built and verified in CI from the packaged binaries-only C archive.
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "libshadcn.h"

int main(void) {
    if (osprey_main() != 0) {
        fprintf(stderr, "osprey_main failed\n");
        return 1;
    }

    printf("abi=%lld\n", (long long)osprey_shadcn_abiVersion());

    const char *theme = osprey_shadcn_theme(false);
    if (!theme || !strstr(theme, "#171717")) {
        fprintf(stderr, "unexpected theme: %s\n", theme ? theme : "(null)");
        return 1;
    }
    osprey_release_string(theme);

    const char *style = osprey_shadcn_style(
        "button", "button", "variant=outline,size=sm", "hover,focus-visible", false, 1280);
    if (!style || !strstr(style, "\"ok\":")) {
        fprintf(stderr, "unexpected style: %s\n", style ? style : "(null)");
        return 1;
    }
    printf("button-outline-sm-hover-focus=%s\n", style);
    osprey_release_string(style);
    return 0;
}
```

Link commands after extracting the release archive into `dist/`:

```sh
# macOS (ARM64)
clang -std=c11 -Idist/include example.c dist/lib/libshadcn.a -framework Metal -framework Foundation -o example

# Linux (x64 or ARM64)
clang -std=c11 -Idist/include example.c dist/lib/libshadcn.a -lm -lpthread -ldl -o example

# Windows (x64, linking against libshadcn.dll / libshadcn.lib)
clang -std=c11 -Idist/include example.c dist/lib/libshadcn.lib -o example.exe
```

## Standalone `wasm32`

`src/osprey/packages/shadcn/wasm` compiles the same `ShadcnRequest::dispatch` entrypoint to `wasm32` (`osprey build src/osprey/packages/shadcn/wasm --target=wasm32 -o shadcn.wasm`). Hosts send request JSON strings to `osprey_web_dispatch` and receive the identical versioned JSON envelope via `osprey_web.render`.
