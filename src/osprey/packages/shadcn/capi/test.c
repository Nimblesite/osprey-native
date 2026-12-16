// Implements [DESIGN-CORE-CABI] [DESIGN-CORE-VERIFY] [REVIEW-MEMORY-LEAK-TEST]:
// C11 test program for libshadcn. Verifies all 7 ABI exports, light/dark themes, component
// styles, error envelopes, synchronous input buffer copying, exact zero-leak ARC live object
// and byte counts across all 7 exports over 20,000 calls, and --batch JSON parity.
#if !defined(_WIN32)
#define _POSIX_C_SOURCE 200112L // Strict C11 hides setenv without it.
#endif
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "libshadcn.h"

#if defined(_WIN32)
#include <windows.h>
#include <psapi.h>
#else
// Exported by the Osprey ARC runtime linked into libshadcn.
extern size_t osp_arc_live_objects(void);
extern size_t osp_arc_live_bytes(void);
#endif

static void fail_msg(const char *what, const char *detail) {
    fprintf(stderr, "FAIL: %s (%s)\n", what, detail ? detail : "null");
    exit(1);
}

static void check_substrings(const char *raw, const char *label, const char *s1, const char *s2, const char *s3) {
    const char *needles[3] = {s1, s2, s3};
    for (int i = 0; i < 3; i++) {
        if (needles[i] && (!raw || !strstr(raw, needles[i]))) {
            fprintf(stderr, "FAIL: %s: missing '%s' in: %s\n", label, needles[i], raw ? raw : "(null)");
            exit(1);
        }
    }
    osprey_release_string(raw);
}

static void test_basics(void) {
    if (osprey_main() != 0 || osprey_main() != 0) fail_msg("osprey_main", "nonzero");
    if (osprey_host_abi_version() != 1) fail_msg("osprey_host_abi_version", "expected 1");
    if (osprey_shadcn_abiVersion() != 1) fail_msg("osprey_shadcn_abiVersion", "expected 1");

    check_substrings(osprey_shadcn_components(), "components", "\"version\":1", "\"ok\":", "\"name\":\"button\"");
    check_substrings(osprey_shadcn_theme(false), "light theme", "\"ok\":", "#171717", "#E7000B");
    check_substrings(osprey_shadcn_theme(true), "dark theme", "\"ok\":", "#0A0A0A", "#FFFFFF1A");
}

static void test_styles_and_errors(void) {
    // Mutable input buffers verify [IOS-HOST-ABI] copies inputs synchronously.
    char comp[16] = "button", part[16] = "button", props[32] = "variant=default,size=default", st[8] = "";
    const char *btn = osprey_shadcn_style(comp, part, props, st, false, 1280);
    comp[0] = part[0] = props[0] = 'X';
    check_substrings(btn, "button default light", "\"ok\":", "#171717", "#FAFAFA");

    check_substrings(
        osprey_shadcn_style("button", "button", "variant=outline,size=sm", "hover,focus-visible", true, 1280),
        "outline dark hover+focus", "\"ok\":", "\"width\":3", NULL);

    static const char *const errs[][5] = {
        {"nonexistent", "nonexistent", "", "", "unknown comp"},
        {"button", "button", "variant=neon", "", "unknown variant"},
        {"button", "button", "variant=default", "rest", "rest rejected"},
        {"button", "button", "variant=default", "hover,flying", "unknown state"},
    };
    for (size_t i = 0; i < sizeof(errs) / sizeof(errs[0]); i++) {
        check_substrings(
            osprey_shadcn_style(errs[i][0], errs[i][1], errs[i][2], errs[i][3], false, 1280),
            errs[i][4], "\"error\":", NULL, NULL);
    }

    const char *direct = osprey_shadcn_style("button", "button", "variant=destructive,size=lg", "focus-visible", false, 1280);
    const char *via_req = osprey_shadcn_request(
        "{\"op\":\"style\",\"component\":\"button\",\"part\":\"button\",\"props\":\"variant=destructive,size=lg\",\"states\":\"focus-visible\",\"dark\":false,\"width\":1280}");
    if (!direct || !via_req || strcmp(direct, via_req) != 0) fail_msg("direct vs request parity", "strings differ");
    osprey_release_string(direct);
    osprey_release_string(via_req);

    check_substrings(
        osprey_shadcn_stateStyles("button", "button", "variant=outline,size=sm", "", true, 1280),
        "stateStyles 6 slots", "\"rest\":", "\"hover,focus-visible\":", "\"pressed,focus-visible\":");
    check_substrings(
        osprey_shadcn_styleWith("{\"dark\":false,\"radius\":10,\"tokens\":{}}", "button", "button", "", "", 1280),
        "styleWith missing tokens error", "\"error\":", "background", NULL);
    check_substrings(
        osprey_shadcn_request("{\"op\":\"theme\",\"dark\":\"yes\"}"),
        "wrong field type bad_request", "\"bad_request\"", "dark", NULL);
}

static void exercise_one_export(int idx) {
    bool dark = (idx & 1) != 0;
    const char *s = NULL;
    switch (idx % 7) {
        case 0:
            if (osprey_shadcn_abiVersion() != 1) fail_msg("leak abiVersion", "expected 1");
            return;
        case 1:
            s = osprey_shadcn_components();
            break;
        case 2:
            s = osprey_shadcn_theme(dark);
            break;
        case 3:
            s = osprey_shadcn_style("button", "button", "variant=outline,size=sm", "hover,focus-visible", dark, 1280);
            break;
        case 4:
            s = osprey_shadcn_stateStyles("button", "button", "variant=default,size=default", "", dark, 1280);
            break;
        case 5:
            s = osprey_shadcn_styleWith("{\"dark\":false,\"radius\":10,\"tokens\":{}}", "button", "button", "", "", 1280);
            break;
        case 6:
            s = osprey_shadcn_request("{\"op\":\"style\",\"component\":\"button\",\"part\":\"button\",\"props\":\"variant=ghost\",\"states\":\"hover\",\"dark\":false,\"width\":1280}");
            break;
    }
    if (!s || (!strstr(s, "\"ok\":") && !strstr(s, "\"error\":"))) fail_msg("leak export envelope", s);
    osprey_release_string(s);
}

#if defined(_WIN32)
// A DLL exports only its interface, not the runtime's live counts, so Windows holds the whole process flat:
// one leaked 64-byte object per call would add 1.2 MiB.
enum { WINDOWS_ALLOWANCE = 1024 * 1024 };

static size_t private_bytes(void) {
    PROCESS_MEMORY_COUNTERS_EX use = {0};
    use.cb = sizeof(use);
    if (!K32GetProcessMemoryInfo(GetCurrentProcess(), (PROCESS_MEMORY_COUNTERS *)&use, sizeof(use))) {
        fail_msg("process memory", "unreadable");
    }
    return use.PrivateUsage;
}

static void test_zero_leak_all_exports(void) {
    for (int i = 0; i < 2100; i++) exercise_one_export(i);
    size_t before = private_bytes();
    for (int i = 0; i < 20000; i++) exercise_one_export(i);
    size_t after = private_bytes();
    if (after > before + WINDOWS_ALLOWANCE) {
        fprintf(stderr, "FAIL: leak across 20000 calls (all 7 exports): bytes %zu -> %zu\n", before, after);
        exit(1);
    }
    printf("capi: 20000 calls across all 7 exports hold memory flat (%zu -> %zu bytes)\n", before, after);
}
#else
static void test_zero_leak_all_exports(void) {
    for (int i = 0; i < 700; i++) {
        exercise_one_export(i);
    }
    size_t before_objs = osp_arc_live_objects();
    size_t before_bytes = osp_arc_live_bytes();

    // Prove ARC tracking is genuinely armed: an un-released return MUST raise live counts.
    const char *probe = osprey_shadcn_style("button", "button", "variant=default", "", false, 1280);
    if (!probe) fail_msg("arc probe", "null");
    if (osp_arc_live_objects() <= before_objs || osp_arc_live_bytes() <= before_bytes) {
        fprintf(stderr, "FAIL: ARC tracking not armed (before=%zu/%zu held=%zu/%zu)\n",
                before_objs, before_bytes, osp_arc_live_objects(), osp_arc_live_bytes());
        exit(1);
    }
    osprey_release_string(probe);
    if (osp_arc_live_objects() != before_objs || osp_arc_live_bytes() != before_bytes) {
        fprintf(stderr, "FAIL: ARC probe did not return to baseline (%zu/%zu -> %zu/%zu)\n",
                before_objs, before_bytes, osp_arc_live_objects(), osp_arc_live_bytes());
        exit(1);
    }

    for (int i = 0; i < 20000; i++) {
        exercise_one_export(i);
    }
    size_t after_objs = osp_arc_live_objects();
    size_t after_bytes = osp_arc_live_bytes();
    if (after_objs != before_objs || after_bytes != before_bytes) {
        fprintf(stderr, "FAIL: ARC leak across 20000 calls (all 7 exports): objects %zu -> %zu, bytes %zu -> %zu\n",
                before_objs, after_objs, before_bytes, after_bytes);
        exit(1);
    }
    printf("capi: 20000 calls across all 7 exports exact ARC zero leak (live_objects=%zu live_bytes=%zu)\n",
           after_objs, after_bytes);
}
#endif

static void run_batch(void) {
    if (osprey_main() != 0) fail_msg("osprey_main batch", "nonzero");
    char buf[16384];
    while (fgets(buf, sizeof(buf), stdin)) {
        size_t len = strlen(buf);
        while (len > 0 && (buf[len - 1] == '\n' || buf[len - 1] == '\r')) buf[--len] = '\0';
        if (len == 0) continue;
        const char *resp = osprey_shadcn_request(buf);
        if (!resp) fail_msg("batch null response", buf);
        fputs(resp, stdout);
        fputc('\n', stdout);
        osprey_release_string(resp);
    }
}

int main(int argc, char **argv) {
    if (argc == 2 && strcmp(argv[1], "--batch") == 0) { run_batch(); return 0; }
#if !defined(_WIN32)
    // The runtime reads this once, at its first allocation.
    if (setenv("OSPREY_ARC_DEBUG", "1", 1) != 0) fail_msg("setenv", "OSPREY_ARC_DEBUG");
#endif
    test_basics();
    test_styles_and_errors();
    test_zero_leak_all_exports();
    printf("capi: all tests passed\n");
    return 0;
}
