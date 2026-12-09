#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
root=$(pwd -P)
cargo_home=${CARGO_HOME:-$HOME/.cargo}
CARGO_ENCODED_RUSTFLAGS=$(printf '%s\037%s' "--remap-path-prefix=$cargo_home=/cargo" "--remap-path-prefix=$root=.")
export CARGO_ENCODED_RUSTFLAGS
out=$(cargo build -q --release --locked -p komersant --bin komersant --message-format=json)
bin=$(printf '%s\n' "$out" | sed -n '/"reason":"compiler-artifact"/s/.*"executable":"\([^"]*\)".*/\1/p')
n=$(printf '%s\n' "$bin" | awk 'NF { n++ } END { print n + 0 }')
[ "$n" = 1 ] || { echo "release-build: cargo named $n executables, not 1" >&2; exit 1; }
[ -f "$bin" ] || { echo "release-build: the executable cargo named is not a file" >&2; exit 1; }
bad=0
scan() {
  n=$(grep -a -F -c -- "$2" "$bin") && s=0 || s=$?
  case $s in
    0) echo "release-build: the binary holds $1 on $n lines" >&2; bad=1 ;;
    1) ;;
    *) echo "release-build: grep failed on the binary (exit $s)" >&2; exit 1 ;;
  esac
}
scan "the home folder" "$HOME"
scan "cargo's home" "$cargo_home"
scan "this checkout's path" "$root"
[ "$bad" = 0 ] || exit 1
echo "release-build ok"
