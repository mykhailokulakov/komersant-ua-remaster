#!/bin/sh
# Rebuild every derived reverse-engineering artefact from original/COMERSNT.EXE (or the exe given as $1).
# Fails if the capstone version, the unpacked image's sha256, a segment's procedure count or the sha256 of re/procs.tsv and re/asm differs from the values below.
set -eu
cd "$(dirname "$0")/.."
EXE="${1:-original/COMERSNT.EXE}"
IMAGE_SHA256=bdd87d783fa092f267e3d12ab95fcd1ef3c559844108a0409c5c4cb0b380f27b
EXPECTED_PROCS="0000=19 05d0=4 0ab6=8 0db6=58 13f2=3"  # seg=count of `proc` rows in re/procs.tsv
CAPSTONE=5.0.9
[ -x .venv/bin/python ] || { python3 -I -m venv .venv && .venv/bin/pip -q install "capstone==$CAPSTONE"; }
# the package metadata, not capstone.__version__ (hard-coded to 5.0.7 in the package)
capver=$(.venv/bin/python -I -c 'import importlib.metadata as m; print(m.version("capstone"))')
[ "$capver" = "$CAPSTONE" ] || { echo "regen: capstone $capver installed, expected $CAPSTONE" >&2; exit 1; }
.venv/bin/python -I tools/unlzexe.py "$EXE" re/image.bin.new
echo "$IMAGE_SHA256  re/image.bin.new" | shasum -a 256 -c - || { rm -f re/image.bin.new; echo "regen: image sha256 mismatch" >&2; exit 1; }
mv re/image.bin.new re/image.bin
mkdir -p re/asm
.venv/bin/python -I tools/annotate.py --selfcheck
.venv/bin/python -I tools/annotate.py --procs > re/procs.tsv
# every name carries the unit prefix exactly once (U13F2.U13F2.Intr, or a bare ComputeScore)
badprefix=$(awk -F'\t' '$1=="proc" || $1=="split" {n=split($5,a,"."); if(n!=2)print $5}' re/procs.tsv)
[ -z "$badprefix" ] || { echo "regen: unit prefix missing or doubled in re/procs.tsv: $badprefix" >&2; exit 1; }
for pair in $EXPECTED_PROCS; do
  seg=${pair%=*}; want=${pair#*=}
  got=$(awk -F'\t' -v s="$seg" '$1=="proc" && $2==s' re/procs.tsv | wc -l | tr -d ' ')
  [ "$got" = "$want" ] || { echo "regen: segment $seg has $got procedures, expected $want" >&2; exit 1; }
done
for seg in 0000 05d0 0ab6 0db6 13f2; do
  .venv/bin/python -I tools/annotate.py "$seg" > "re/asm/$seg.asm"
done
# SYSTEM (1462, the RTL: Real48 of KOM-93, Str/Val of KOM-97): recursive descent from the routine starts of re/symbols.tsv, so the data
# between routines is not decoded as code (Hunt 13 F1); the powers-of-ten table 1462:12B2-12EE is declared data; bytes no path reaches print as db.
# disasm.py fails when a path hits undecodable bytes or a branch lands inside an instruction.
.venv/bin/python -I tools/disasm.py re/image.bin 14620 16290 --data 158d2-1590e --entries re/symbols.tsv 1462 > re/asm/1462.asm
.venv/bin/python -I tools/disasm.py --selfcheck >/dev/null
# the self-check's own instruction (System.Randomize 1462:0ED6) and StrReal (1462:13B8) must be listed as instructions
grep -aq '^154f6  b42c  *mov ah, 0x2c' re/asm/1462.asm && grep -aq '^159d8  55  *push bp' re/asm/1462.asm || { echo "regen: re/asm/1462.asm lacks the instructions at 154f6 (Randomize) or 159d8 (StrReal)" >&2; exit 1; }
# cp866 decoding: the high-score header literal at 0DB6:3FCC (lin 11B2C) must read as Cyrillic exactly once
[ "$(grep -aFc '11b2c  str_3fcc: db "    ИМЯ' re/asm/0db6.asm)" = 1 ] || { echo "regen: re/asm/0db6.asm lacks the cp866 header literal 'ИМЯ' at 11b2c" >&2; exit 1; }
# the disassembler output is pinned too: a capstone change that moves an instruction or a procedure start fails here
shasum -a 256 -c - <<'EOF' || { echo "regen: re/procs.tsv or re/asm differs from the pinned sha256 (capstone $capver)" >&2; exit 1; }
45e4c8d9ff5037c587124174e1e9a0840bbe65c93ff43e514c36524938e86fd6  re/procs.tsv
ac2c73e1dc8eb344fb275445048e74ca28db0c74c74470f510f00ef8e1a2a871  re/asm/0000.asm
b72d4184a0f5947c79bf2878305c7fdf98caad5ad33d8b4c0e8dd10503d1e4ce  re/asm/05d0.asm
0fdbaafa06dd286fa2037159c4ebdc90cc52964b1449432b58072f0989a99817  re/asm/0ab6.asm
e5ffed8689a08e2781c4a99b5c7883ab48919a477d3ffefb71d498932009dbe6  re/asm/0db6.asm
80cc5959146abbf5bca6bcc3a13c6a336b85f41b7c32273aff7c6c1e20ddca82  re/asm/13f2.asm
64a9a2b2496380f333a2bd8207e3d048176417267b61483e68a6313c005ef432  re/asm/1462.asm
EOF
shasum -a 256 re/image.bin
