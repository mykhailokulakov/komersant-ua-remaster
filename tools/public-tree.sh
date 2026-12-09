#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
root=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "public-tree: not inside a git checkout" >&2; exit 1; }
cd "$root"
py=/usr/bin/python3
windows=
case $(uname -s) in MINGW* | MSYS* | CYGWIN*) windows=1 ;; esac
if [ -n "$windows" ]; then
  py=$(command -v python || command -v python3) || { echo "public-tree: no python on PATH" >&2; exit 1; }
  "$py" -c 'import sys; sys.exit(sys.version_info < (3, 9))' || { echo "public-tree: $py is not Python 3.9 or later" >&2; exit 1; }
fi
export PYTHON="$py"
made=
tmp=
cleanup() {
  trap '' INT TERM HUP
  [ -z "$tmp" ] || command rm -rf "$tmp"
  [ -z "$made" ] || command rm -rf "$made"
}
trap cleanup EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
if [ -f EXPORTED_FROM ]; then
  tree=$root
else
  [ $# -eq 1 ] || { echo "public-tree: give DIR, a folder that does not exist yet" >&2; exit 1; }
  dir=$1
  [ -z "$windows" ] || dir=$(cygpath -m "$dir")
  set -- "$dir"
  case "$1" in /*) ;; [A-Za-z]:/*) [ -n "$windows" ] || { echo "public-tree: DIR must be an absolute path" >&2; exit 1; } ;; *) echo "public-tree: DIR must be an absolute path" >&2; exit 1 ;; esac
  [ ! -e "$1" ] && [ ! -L "$1" ] || { echo "public-tree: $1 already exists" >&2; exit 1; }
  [ -d "$(dirname "$1")" ] || { echo "public-tree: the folder that holds $1 does not exist" >&2; exit 1; }
  made=$1
  export CARGO_TARGET_DIR="$made/target"
  "$py" -I tools/export.py HEAD "$made"
  git -C "$made" init -q
  git -C "$made" add -A
  git -C "$made" -c user.name="public-tree" -c user.email="public-tree@commers.local" commit -qm "public tree"
  cargo run -q --locked -p export-check -- "$root" "$made"
  tree=$made
fi
cd "$tree"
export KOMERSANT_NO_VERIFY=1
for n in 1 2 3 4 5 6; do tools/check_arch.sh "$n"; done
tools/release-build.sh
cargo run -q --locked -p catalogue -- check .
cargo run -q --locked -p catalogue -- complete .
"$py" -I tools/real48.py 84 0 2000
"$py" -I tools/export.py --selfcheck
tmp=$(mktemp -d)
log=$tmp/test.log
{ cargo test --workspace --locked --no-fail-fast 2>&1 && s=0 || s=$?; echo "$s" >"$tmp/status"; } | tee "$log"
status=$(cat "$tmp/status")
awk '/^test result:/ { r++; p += $4; f += $6; i += $8 }
     / \.\.\. ignored/ { n++ }
     END { printf "public-tree: %d test results, passed %d, failed %d, ignored %d\n", r, p, f, i
           if (i != n) { printf "public-tree: %d ignored in the totals, %d ignored test lines\n", i, n > "/dev/stderr"; exit 1 } }' "$log"
[ "$status" = 0 ] || { echo "public-tree: cargo test failed (exit $status)" >&2; exit 1; }
bad=$(grep -a ' \.\.\. ignored' "$log" | grep -av 'KOMERSANT_NO_VERIFY' || true)
[ -z "$bad" ] || { printf 'public-tree: ignored without KOMERSANT_NO_VERIFY:\n%s\n' "$bad" >&2; exit 1; }
echo "public-tree ok"
