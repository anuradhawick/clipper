#!/usr/bin/env bash
# Symlinks system libEGL.so/libGLESv2.so into the tauri-runtime-cef download: the Tauri 3
# alpha CLI's deb bundler requires them but the CEF 154 distribution omits them. Re-run
# after a CEF cache re-download. https://v3.tauri.app/start/migrate/from-tauri-2
set -euo pipefail

cache_root="${XDG_CACHE_HOME:-$HOME/.cache}/tauri-cef"
libs=(libEGL.so libGLESv2.so)

if [[ ! -d "$cache_root" ]]; then
    echo "error: $cache_root not found; run 'pnpm tauri build' once so the CEF distribution is downloaded." >&2
    exit 1
fi

libdir="/usr/lib/$(dpkg-architecture -qDEB_HOST_MULTIARCH 2>/dev/null || true)"
[[ -d "$libdir" ]] || libdir="/usr/lib/$(uname -m)-linux-gnu"
[[ -d "$libdir" ]] || libdir="/usr/lib"

patched=0
for cef_dir in "$cache_root"/*/cef_linux_*; do
    [[ -d "$cef_dir" ]] || continue
    for lib in "${libs[@]}"; do
        if [[ -e "$cef_dir/$lib" ]]; then
            continue
        fi
        src=""
        for candidate in "$libdir/$lib" "$libdir/${lib%.so}".so.*; do
            if [[ -e "$candidate" ]]; then
                src="$candidate"
                break
            fi
        done
        if [[ -z "$src" ]]; then
            echo "warning: no system $lib found in $libdir" >&2
            continue
        fi
        ln -sf "$src" "$cef_dir/$lib"
        echo "patched: $cef_dir/$lib -> $src"
        patched=$((patched + 1))
    done
done

if [[ $patched -gt 0 ]]; then
    echo "CEF cache patched ($patched file(s)); next: pnpm tauri build --bundles deb"
else
    echo "CEF cache already complete; nothing to patch"
fi