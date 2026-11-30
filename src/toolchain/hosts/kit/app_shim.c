// Linked into an application's shared library on macOS and Linux ([NATIVE-KIT-SHIM]).
// The application's archive calls `native_slice`, which a statically linked host defines itself.
// A loaded library cannot see the host's symbols, so this gives it the binder a Windows `app.dll`
// already has ([WINUI-HOST-IMPORTS]): the host passes its `native_slice` to
// `osprey_import_native_slice` before `osprey_main`, and every call is forwarded to it.
#include <stddef.h>

typedef const char *(*osprey_native_slice_fn)(const char *key);

static osprey_native_slice_fn bound = NULL;

__attribute__((visibility("default"))) void osprey_import_native_slice(osprey_native_slice_fn host) {
    bound = host;
}

// Before a host binds there is nobody to answer: an absent slice is the empty string, the same
// answer a host gives for a key it never wrote.
const char *native_slice(const char *key) {
    return bound == NULL ? "" : bound(key);
}
