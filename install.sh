#!/bin/sh
# Per-user installer for StartWiz and standalone Unix installs.
set -eu
main() {
    fail() { printf 'TermWiz: %s\n' "$*" >&2; exit 1; }
    version=v0.1.0
    case "$#:${1:-}" in
        0:) ;;
        1:--help) echo "Usage: sh install.sh [--version $version]"; exit 0 ;;
        2:--version) [ "$2" = "$version" ] || fail "This installer is for $version only." ;;
        *) fail "Usage: sh install.sh [--version $version]" ;;
    esac
    case "${HOME:-}" in /*) ;; *) fail 'Set HOME to an absolute path.' ;; esac
    case "$(uname -s):$(uname -m)" in
        Linux:x86_64)
            platform=linux-x64
            digest=18c8924f7cf2866e7ae9b1428c21634503d6b71bc4af55f574ee28a51ba88250
            parent=$HOME/.local/bin
            name=termwiz ;;
        Darwin:arm64)
            platform=macos-apple-silicon
            digest=0bf27e56f5f0efd06939c0162a9d02e0f5879b19268e9d91e4183a87fd60b58b
            parent=$HOME/Applications
            name=TermWiz.app ;;
        Darwin:x86_64)
            platform=macos-intel
            digest=d56faf5105a40a95c1459d0931d9c295e59f6a098cc530c6d9bd426e01c3a8d9
            parent=$HOME/Applications
            name=TermWiz.app ;;
        *) fail 'Requires x64 Linux or an Intel or Apple silicon Mac.' ;;
    esac
    dest=$parent/$name
    [ ! -e "$dest" ] && [ ! -L "$dest" ] || fail "Move the existing $dest before installing."
    mkdir -p "$parent"
    work=$(mktemp -d "$parent/.termwiz.XXXXXXXX")
    trap 'rm -rf -- "$work"' EXIT
    trap 'exit 1' HUP INT TERM
    curl -q --proto '=https' --proto-redir '=https' --retry 3 -fsSL \
        "https://github.com/BatchRouter/TermWiz/releases/download/$version/termwiz-$platform.tar.gz" -o "$work/archive"
    if command -v sha256sum >/dev/null 2>&1; then
        actual=$(sha256sum < "$work/archive")
    else
        actual=$(shasum -a 256 < "$work/archive")
    fi
    [ "${actual%% *}" = "$digest" ] || fail 'Archive checksum mismatch.'
    tar -xzf "$work/archive" -C "$work"
    [ -x "$work/$name" ] || fail 'The archive has no executable.'
    mv -n "$work/$name" "$dest"
    [ ! -e "$work/$name" ] || fail "Could not install to $dest."
    printf 'Installed TermWiz %s at %s\n' "$version" "$dest"
}
main "$@"
