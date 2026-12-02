#!/bin/sh
# Architecture checks 1-6 of docs/architecture.md § 9. Usage: tools/check_arch.sh N [ROOT]
# Prints the evidence; exit 0 = pass. PATH needs rustup (docs/component-versions.md).
set -eu
n=${1:?usage: check_arch.sh N [ROOT]}
cd "${2:-.}"
fail() { printf '%s\n' "$1"; exit 1; }
case $n in
1) cargo build --workspace ;;
2) RUSTFLAGS='-F unsafe_code' cargo build --all-features --target x86_64-unknown-none -p domain -p app ;;
3) out=$(cargo tree -p domain -p app -e normal,build,dev --target all --all-features --prefix none --format '{p}' | sed 's/ (.*//' | sed '/^$/d' | sort -u)
   printf '%s\n' "$out"
   [ "$out" = "app v0.1.0
domain v0.1.0" ] || fail "check 3: dependency set is not exactly app and domain" ;;
4) out=$(grep -L '^#!\[no_std\]' remake/domain/src/lib.rs remake/app/src/lib.rs || true)
   [ -z "$out" ] || fail "check 4: no #![no_std] line in: $out" ;;
5) cargo metadata --no-deps --format-version 1 | python3 -I -c '
import json, sys
m = json.load(sys.stdin)
bad = [t["src_path"] for p in m["packages"] for t in p["targets"]
       if "custom-build" in t["kind"] and ("/remake/domain/" in t["src_path"] or "/remake/app/" in t["src_path"])]
print(len(bad)); [print(b) for b in bad]; sys.exit(1 if bad else 0)' ;;
6) out=$(grep -rnE 'cfg_attr|target_|\b(unix|windows|feature)\b|\binclude|\bpath\b|\bextern\b' remake/domain/src remake/app/src --include='*.rs' \
     | grep -vxE '[^:]+:[0-9]+:extern crate alloc;' || true)
   [ -z "$out" ] || fail "$out" ;;
*) fail "unknown check $n" ;;
esac
