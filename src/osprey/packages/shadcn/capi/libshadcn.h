#pragma once
#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// Runs the program's top-level statements and `fn main`, returning its
// exit status. Call before any other export. Repeated calls return the
// cached status; reentrant initialization returns 1. Call all exports
// from one host thread. [TARGET-ENTRY]
int32_t osprey_main(void);

// Version 1 copies borrowed import strings before returning from the import.
int32_t osprey_host_abi_version(void);
// Returned strings remain valid until their Osprey reference is released once.
// Never use libc free on that pointer. [HOST-ABI]
void osprey_release_string(const char *value);

// Exports copy borrowed string inputs before calling Osprey. The callee may
// retain or return the owned copy; host input buffers may be reused on return.
// fn shadcn::abiVersion() -> int
int64_t osprey_shadcn_abiVersion(void);
// fn shadcn::components() -> string
const char *osprey_shadcn_components(void);
// fn shadcn::theme(dark: bool) -> string
const char *osprey_shadcn_theme(bool dark);
// fn shadcn::style(component: string, part: string, props: string, states: string, dark: bool, width: int) -> string
const char *osprey_shadcn_style(const char *component, const char *part, const char *props, const char *states, bool dark, int64_t width);
// fn shadcn::stateStyles(component: string, part: string, props: string, states: string, dark: bool, width: int) -> string
const char *osprey_shadcn_stateStyles(const char *component, const char *part, const char *props, const char *states, bool dark, int64_t width);
// fn shadcn::styleWith(themeJson: string, component: string, part: string, props: string, states: string, width: int) -> string
const char *osprey_shadcn_styleWith(const char *themeJson, const char *component, const char *part, const char *props, const char *states, int64_t width);
// fn shadcn::request(raw: string) -> string
const char *osprey_shadcn_request(const char *raw);

#ifdef __cplusplus
}
#endif
