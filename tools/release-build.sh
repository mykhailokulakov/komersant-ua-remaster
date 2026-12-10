#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
root=$(pwd -P)
copy=target/release-build
rm -rf "$copy"
home=$HOME
cargo_home=${CARGO_HOME:-$HOME/.cargo}
windows=
case $(uname -s) in MINGW* | MSYS* | CYGWIN*) windows=1 ;; esac
extra=
if [ -n "$windows" ]; then
  root=$(cygpath -w "$root")
  home=$(cygpath -w "$home")
  cargo_home=$(cygpath -w "$cargo_home")
  extra=$(printf '\037%s\037%s' "-Clink-arg=/PDBALTPATH:%_PDB%" "-Ctarget-feature=+crt-static")
fi
CARGO_ENCODED_RUSTFLAGS=$(printf '%s\037%s%s' "--remap-path-prefix=$cargo_home=/cargo" "--remap-path-prefix=$root=." "$extra")
export CARGO_ENCODED_RUSTFLAGS
out=$(cargo build -q --release --locked -p komersant --bin komersant --message-format=json)
bin=$(printf '%s\n' "$out" | sed -n '/"reason":"compiler-artifact"/s/.*"executable":"\([^"]*\)".*/\1/p')
n=$(printf '%s\n' "$bin" | awk 'NF { n++ } END { print n + 0 }')
[ "$n" = 1 ] || { echo "release-build: cargo named $n executables, not 1" >&2; exit 1; }
[ -z "$windows" ] || bin=$(cygpath -u "$(printf '%s\n' "$bin" | sed 's/\\\\/\\/g')")
[ -f "$bin" ] || { echo "release-build: the executable cargo named is not a file" >&2; exit 1; }
forms() {
  printf '%s\n' "$1"
  [ -z "$windows" ] || { printf '%s\n' "$1" | tr '\\' /; cygpath -u "$1" | grep -v -x / || :; }
}
icase=
[ -z "$windows" ] || icase=-i
bad=0
scan() {
  n=$(grep -a -F $icase -c -- "$(forms "$2")" "$bin") && s=0 || s=$?
  case $s in
    0) echo "release-build: the binary holds $1 on $n lines" >&2; bad=1 ;;
    1) ;;
    *) echo "release-build: grep failed on the binary (exit $s)" >&2; exit 1 ;;
  esac
}
scan "the home folder" "$home"
scan "cargo's home" "$cargo_home"
scan "this checkout's path" "$root"
[ -z "$windows" ] || scan "Git Bash's folder" "$(cygpath -w /)"
[ "$bad" = 0 ] || exit 1
mkdir -p target
mkdir "$copy"
cp "$bin" "$copy/"
echo "release-build ok"
