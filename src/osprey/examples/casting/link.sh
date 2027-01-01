#!/usr/bin/env bash
# What Casting links beside its own archive: the TLS client, media server and visualiser runtime ([FFI-TLS-CLIENT],
# [FFI-FILE-SERVER], [FFI-MEDIA-RENDER]), taken from the compiler's own HTTP runtime archive, and OpenSSL.
# Prints the variables the FerroUI host's build reads.
#   eval "$(link.sh <osprey>)"
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
compiler=$(python3 -c 'import os,shutil,sys; print(os.path.realpath(shutil.which(sys.argv[1]) or sys.argv[1]))' "$1")
runtime=
for folder in "$(dirname "$compiler")" "$(dirname "$compiler")/../lib"; do
    [ -f "$folder/libhttp_runtime_arc.a" ] && { runtime="$(cd "$folder" && pwd)/libhttp_runtime_arc.a"; break; }
done
[ -n "$runtime" ] || { echo "casting: no libhttp_runtime_arc.a beside $compiler" >&2; exit 1; }
units=(tls_client_runtime.o file_server_runtime.o media_render_runtime.o)
mkdir -p "$here/build/net"
cd "$here/build/net"
ar x "$runtime" "${units[@]}"
ar rcs "$here/build/libosprey_cast_net.a" "${units[@]}"
search="$here/build"
[ "$(uname -s)" != Darwin ] || search="$search:$(brew --prefix openssl@3)/lib"
echo "export OSPREY_NATIVE_LINK_SEARCH='$search' OSPREY_NATIVE_LINK_LIBS=static=osprey_cast_net,dylib=ssl,dylib=crypto"
