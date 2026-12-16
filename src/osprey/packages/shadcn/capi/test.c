// Implements [DESIGN-CORE-CABI] [DESIGN-CORE-VERIFY]: C11 test program for libshadcn.
// Verifies ABI exports, light/dark themes, component styles, error envelopes, input buffer
// lifetime, 20,000-call flat resident memory, and --batch JSON parity with Osprey & wasm32.
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#if defined(__APPLE__)
#include <mach/mach.h>
#elif defined(__linux__)
#include <unistd.h>
#elif defined(_WIN32)
#include <windows.h>
#include <psapi.h>
#endif

#include "libshadcn.h"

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

static uint64_t current_rss_bytes(void) {
#if defined(__APPLE__)
    struct mach_task_basic_info info;
    mach_msg_type_number_t count = MACH_TASK_BASIC_INFO_COUNT;
    if (task_info(mach_task_self(), MACH_TASK_BASIC_INFO, (task_info_t)&info, &count) == KERN_SUCCESS)
        return (uint64_t)info.resident_size;
    return 0;
#elif defined(__linux__)
    FILE *f = fopen("/proc/self/statm", "r");
    if (!f) return 0;
    unsigned long sz = 0, res = 0;
    int ok = fscanf(f, "%lu %lu", &sz, &res);
    fclose(f);
    long pg = sysconf(_SC_PAGESIZE);
    return (ok == 2 && pg > 0) ? (uint64_t)res * (uint64_t)pg : 0;
#elif defined(_WIN32)
    PROCESS_MEMORY_COUNTERS pmc;
    return GetProcessMemoryInfo(GetCurrentProcess(), &pmc, sizeof(pmc)) ? (uint64_t)pmc.WorkingSetSize : 0;
#else
    return 0;
#endif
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

static void test_flat_memory_20000_calls(void) {
    for (int i = 0; i < 1000; i++) {
        const char *s = osprey_shadcn_style("button", "button", "variant=outline,size=sm", "hover", (i & 1) != 0, 1280);
        if (!s || !strstr(s, "\"ok\":")) fail_msg("warmup", s);
        osprey_release_string(s);
    }
    uint64_t before = current_rss_bytes();
    for (int i = 0; i < 20000; i++) {
        const char *s = osprey_shadcn_style("button", "button", "variant=default,size=default", "hover,focus-visible", (i & 1) != 0, 1280);
        if (!s || !strstr(s, "\"ok\":")) fail_msg("20k loop", s);
        osprey_release_string(s);
    }
    uint64_t after = current_rss_bytes();
    uint64_t delta = after > before ? (after - before) : 0;
    if (before > 0 && delta > 8ULL * 1024ULL * 1024ULL) {
        fprintf(stderr, "FAIL: 20000 calls grew RSS by %llu bytes\n", (unsigned long long)delta);
        exit(1);
    }
    printf("capi: 20000 calls flat memory ok (before=%llu after=%llu delta=%llu bytes)\n",
           (unsigned long long)before, (unsigned long long)after, (unsigned long long)delta);
}

static void run_batch(void) {
    if (osprey_main() != 0) fail_msg("osprey_main batch", "nonzero");
    char buf[8192];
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
    test_basics();
    test_styles_and_errors();
    test_flat_memory_20000_calls();
    printf("capi: all tests passed\n");
    return 0;
}
