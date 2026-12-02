"""Alias check (KOM-80 F3): every key of re/decomp/dc*.globals.tsv equals its re/globals.tsv row key or is in that row's aliases.

usage: check_globals.py [REPO]   exits 1 and lists each dc key that the row does not record; `--selfcheck` runs the asserts.
"""
import glob
import re
import sys


def bare(name):
    """`court_timer[p]?` -> `court_timer`"""
    return re.sub(r"(\[.*|\?)+$", "", name.strip())


def row_keys(row):
    """Keys a globals.tsv row records: its own and the keys in its aliases cell (`03C4`, `dc6:03C4/name`)."""
    ks = {int(row[0][3:], 16)}
    for tok in row[6].split():
        m = re.match(r"(?:dc\d+:)?([0-9A-Fa-f]{4})(?:/|$)", tok)
        if m:
            ks.add(int(m.group(1), 16))
    return ks


def load_rows(path):
    rows = [l.rstrip("\n").split("\t") for l in open(path, encoding="utf-8") if l.startswith("DS:")]
    return [r for r in rows if len(r) >= 8]


def extent(row):
    lo, hi = (int(x, 16) for x in row[5].split("-"))
    return lo, hi


def check(repo):
    rows = load_rows(f"{repo}/re/globals.tsv")
    bad = []
    for f in sorted(glob.glob(f"{repo}/re/decomp/dc*.globals.tsv")):
        dc = re.search(r"(dc\d+)\.", f).group(1)
        for n, l in enumerate(open(f, encoding="utf-8"), 1):
            m = re.fullmatch(r"DS:([0-9A-F]{4})", l.split("\t")[0].strip()) if not l.startswith("#") else None
            if not m:
                continue  # header, comment or the `DS:OFFS` column line
            c, k = l.rstrip("\n").split("\t"), int(m.group(1), 16)
            hit = [r for r in rows if extent(r)[0] <= k <= extent(r)[1]]
            named = [r for r in hit if f"{dc}:{bare(c[1])}" in map(bare, r[7].split(";"))]
            row = (named or sorted(hit, key=lambda r: extent(r)[1] - extent(r)[0]) or [None])[0]
            if row is None:
                bad.append(f"{dc}.globals.tsv:{n} {c[0]} {c[1]}: no globals.tsv row covers it")
            elif k not in row_keys(row):
                bad.append(f"{dc}.globals.tsv:{n} {c[0]} {c[1]} -> {row[0]} {row[2]}: key not in the row's key or aliases")
    return bad


def selfcheck():
    assert bare("court_timer[p]?") == "court_timer" and bare("a") == "a"
    r = "DS:00FC 12 n t settled 00FB-0107 00FB dc8:x".replace(" ", "\t").split("\t")
    assert row_keys(r) == {0xFC, 0xFB}
    r[6] = "dc6:03C4/court_timer[p]? dc5:03C6"
    assert row_keys(r) == {0xFC, 0x3C4, 0x3C6}
    print("check_globals self-check ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selfcheck"]:
        selfcheck()
        sys.exit(0)
    out = check(sys.argv[1] if len(sys.argv) > 1 else ".")
    print("\n".join(out) if out else "check_globals ok")
    sys.exit(1 if out else 0)
