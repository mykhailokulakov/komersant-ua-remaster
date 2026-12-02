"""Address-notation check (KOM-80 C2, KOM-84 F2, R13): code `SSSS:OOOO`, data `DS:OOOO`, a linear address only as `(lin XXXXX)`.

usage: check_r13.py [REPO]   exits 1 and lists each offender; `--selfcheck` runs the asserts.
Offenders, in every scanned file:
- an address `SSSS:OOOO`, `DS:OOOO` (also with a `..OOOO` or `-OOOO` range end) that is not all uppercase hex, `DS` included
  (`dcN:` keys such as `dc10:015E` are file keys, not addresses, and are skipped);
- an address-shaped token that is not exactly 4+4 hex digits (`0DB6:1E5`, `DB6:1E5A`, `DS:1D0`), or has a trailing `h`; an en or em dash
  separates a range like `..` and `-` do (KOM-89 F3);
- a lowercase or odd register form (`ds:`, `cs:`, `es:`, `ss:`, `Ds:`);
- a unit name before an offset (`SYSTEM:0EE2`, `U13F2:006C`);
- `lin XXXXX` outside parentheses;
- a bare 5-digit hex token that mixes digits and letters A-F (`12BB3`, `0DB60`); in BARE_FILES a bare 5-digit number also counts;
- in re/segments.tsv, a segment id that is not uppercase.
Files: spec/*.md, re/*.tsv, re/*.md, re/decomp/rtl.md, docs/**/*.md, tools/*/src/*.rs.
"""
import glob
import os
import re
import shutil
import sys
import tempfile

H = "[0-9A-Fa-f]"
REG = re.compile(r"(?<![A-Za-z])(?:[dces]s|Ds|Cs):[0-9A-Fa-f]")
UNIT = re.compile(r"\b(?:SYSTEM|System|Crt|CRT|MAIN|U[0-9A-F]{4}):[0-9A-Fa-f]{4}\b")
SEP = r"(?:\.\.|-|\u2013|\u2014)"  # range separators: `..`, hyphen, en dash, em dash
ADDR = re.compile(r"(?<![0-9A-Za-z])(?!dc\d)(?:" + H + r"{4}|[Dd][Ss]):" + H + r"{4}(?:" + SEP + H + r"{4})?(?![0-9A-Za-z])")
# shortcut: a 1-2 digit left side is a time (12:00), ratio (1:50) or key (f:1), not a segment; reword if a real address ever has one
LOOSE = re.compile(r"(?<![0-9A-Za-z:])(?!dc\d)(?:" + H + r"{3,4}|DS):" + H + r"+(?![0-9A-Za-z])")  # anything shaped like an address
EXACT = re.compile(r"(?:" + H + r"{4}|DS):" + H + r"{4}")
SUFFIXED = re.compile(r"(?<![0-9A-Za-z:])(?:" + H + r"{4}|DS):" + H + r"{4}[hH]\b")
U = "[0-9A-F]"
LIN = re.compile(r"\(lin " + U + r"{5}(?:(?:-|\.\.|, ?)" + U + r"{5})*\)")
LINWORD = re.compile(r"\blin " + H + "{5}")
BARE = re.compile(r"(?<![0-9A-Za-z:])[0-9A-Fa-f]{5}(?:-[0-9A-Fa-f]{5})?(?![0-9A-Za-z])")
MIXED = re.compile(r"(?<![0-9A-Za-z:])(?!E[0-9]{4}\b)(?=[0-9A-Fa-f]*[0-9])(?=[0-9]*[A-Fa-f])" + H + r"{5}(?![0-9A-Za-z])")
BARE_FILES = ("re/symbols.tsv", "re/decomp/rtl.md", "re/DECOMPILING.md", "spec/formats.md")
# procs.tsv is generated, segments.tsv is tracked input: both have columns of bare linear addresses (start, end, linear) by design
NO_MIXED = ("re/procs.tsv", "re/segments.tsv")


def offences(path, line):
    """Reasons `line` of `path` breaks R13."""
    out = []
    if REG.search(line):
        out.append("lowercase or odd register form (use DS:OOOO)")
    if UNIT.search(line):
        out.append("unit name before an offset (use SSSS:OOOO)")
    if any(m.group(0) != m.group(0).upper() for m in ADDR.finditer(line)):
        out.append("address not in uppercase hex (use SSSS:OOOO, DS:OOOO)")
    if any(not EXACT.fullmatch(m.group(0)) for m in LOOSE.finditer(line)):
        out.append("address not exactly 4+4 hex digits (SSSS:OOOO, DS:OOOO)")
    if SUFFIXED.search(line):
        out.append("address with a trailing `h` (use SSSS:OOOO, DS:OOOO)")
    if re.search(r"\(lin [^)]*[a-f]", line):
        out.append("lowercase hex in a `(lin XXXXX)` form")
    rest = LIN.sub("", line)
    if LINWORD.search(rest):
        out.append("`lin XXXXX` without parentheses (use `(lin XXXXX)`)")
    elif path not in NO_MIXED and (MIXED.search(rest) or path in BARE_FILES and any(re.search(r"[0-9]", m.group(0)) for m in BARE.finditer(rest))):
        # shortcut: a 5-digit decimal number in BARE_FILES also counts, reword it; a word like `facade` has no digit
        out.append("bare linear address (use SSSS:OOOO, or `(lin XXXXX)`)")
    return out


def check(repo):
    files = sorted(glob.glob(f"{repo}/spec/*.md") + glob.glob(f"{repo}/re/*.tsv") + glob.glob(f"{repo}/re/*.md") + glob.glob(f"{repo}/docs/**/*.md", recursive=True)
                   + glob.glob(f"{repo}/tools/*/src/*.rs") + [f"{repo}/re/decomp/rtl.md"])
    bad = []
    for f in files:
        rel = f[len(repo) + 1:] if repo != "." else f[2:] if f.startswith("./") else f
        for n, line in enumerate(open(f, encoding="utf-8"), 1):
            bad += [f"{rel}:{n}: {why}" for why in offences(rel, line)]
            if rel == "re/segments.tsv" and not line.startswith("#") and line.split("\t")[0] != line.split("\t")[0].upper():
                bad.append(f"{rel}:{n}: segment id not uppercase")
    return bad


def selfcheck(repo="."):
    assert offences("x.md", "at `ds:1D08`") and offences("x.md", "at `Ds:1D08`") and offences("x.md", "SYSTEM:0EE2") and offences("x.md", "U13F2:006C")
    assert not offences("x.md", "DS:1D08 and 0DB6:1E5A") and not offences("x.md", "dosbox:1D08x")
    assert offences("x.md", "seed at DS:1d08") and offences("x.md", "routine 0db6:1e5a") and offences("x.md", "range DS:3CDA..3cdd") and offences("x.md", "0DB6:0F9A-0fbc")
    assert offences("x.md", "linear 12BB3") and offences("x.md", "base 0DB60") and offences("x.md", "at lin 0B3F8") and offences("x.md", "(lin 0EE64, 0EE77) and lin 0EEDF")
    assert offences("x.md", "unit 0dB6:1E5A") and offences("x.md", "seed at DS:1d08, routine 0db6:1e5a, linear 12BB3, unit 0dB6:1E5A.")
    assert not offences("x.md", "(lin 0F9BA) (lin 0EB8C..0EBBC) (lin 0EE64, 0EE77) dc10:015E dc6:03C4/name E0432") and not offences("x.md", "0DB6:0F9A-0FBC")
    assert offences("re/symbols.tsv", "at 14030 ok") and offences("re/symbols.tsv", "0f98e")
    assert not offences("re/symbols.tsv", "(lin 0F9BA) and (lin 0EB8C..0EBBC) and 0DB6:0F9A-0FBC")
    assert not offences("spec/bank.md", "12345 gold") and not offences("re/procs.tsv", "proc\t0ab6\t0d4d\t0b8ad")
    assert offences("re/globals.tsv", "0eb75")
    assert offences("x.md", "(lin 0EB8C)..0EBBC") and offences("x.md", "(lin 0EB8C)-0EBBC") and offences("x.md", "range (lin 0EB8C) to 0EBBC")  # range end after `..` or `-`
    assert not offences("x.md", "(lin 0EB8C..0EBBC)") and offences("x.md", "(lin 0db60)") and offences("x.md", "(lin 0EB8C..0ebbc)")
    # the hunter's plant (hunt 9 F2) appended to a scratch spec turns the whole check red, and the real tree is green
    assert check(repo) == [], check(repo)
    with tempfile.TemporaryDirectory() as d:
        shutil.copytree(f"{repo}/spec", f"{d}/spec", ignore=shutil.ignore_patterns("stand", "catalogue"))
        os.makedirs(f"{d}/re/decomp")
        open(f"{d}/re/decomp/rtl.md", "w").close()
        open(f"{d}/spec/bank.md", "a", encoding="utf-8").write("\nseed at DS:1d08, routine 0db6:1e5a, linear 12BB3, unit 0dB6:1E5A.\n")
        out = check(d)
        assert out and all(o.startswith("spec/bank.md:") for o in out), out
    # hunt 10 F3: each plant, alone, on a scratch spec turns the whole check red; the exempt forms stay green
    for plant in ("0DB6:1E5 and seed DS:1D0", "0DB6:1E5A\u20131e5c", "DB6:1E5A", "DS:1D08h and 0db6:1E5Ah"):
        with tempfile.TemporaryDirectory() as d:
            shutil.copytree(f"{repo}/spec", f"{d}/spec", ignore=shutil.ignore_patterns("stand", "catalogue"))
            os.makedirs(f"{d}/re/decomp")
            open(f"{d}/re/decomp/rtl.md", "w").close()
            open(f"{d}/spec/bank.md", "a", encoding="utf-8").write(f"\n{plant}\n")
            out = check(d)
            assert out and all(o.startswith("spec/bank.md:") for o in out), (plant, out)
    assert not offences("x.md", "at 12:00, odds 1:50, key f:1, dc10:015E and 0DB6:1E5A\u20131E5C") and offences("x.md", "DS:1D08h")
    print("check_r13 self-check ok")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--selfcheck"]:
        selfcheck(sys.argv[2] if len(sys.argv) > 2 else ".")
        sys.exit(0)
    out = check(sys.argv[1] if len(sys.argv) > 1 else ".")
    print("\n".join(out) if out else "check_r13 ok")
    sys.exit(1 if out else 0)
