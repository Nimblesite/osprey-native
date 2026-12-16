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
