"""Fault-list check (KOM-80 C1, R18): every spec item marked "fault of the original (R18)" is named, by spec and ID, in
spec/departures.md "Not departures".

usage: check_faults.py [REPO]   exits 1 and lists each missing spec ID; `--selfcheck` runs the asserts.
An item is a list entry at column 0 under a "Faults" heading (`- F-1:`, `- **F4.`, `- **Fault 1.`, `1. **`); its ID is the
number in its label (F-1, F1, CF1 and Fault 1 all key as that number). A marked item under such a heading whose label gives
no ID is an error. Runs of whitespace are collapsed first, so a marker wrapped over two lines still counts.
departures.md names `` `spec.md` `` followed by F-n / CFn, `F1 to F3`, `faults 3 to 5` or `faults 1 and 2`; only the IDs in
the same sentence as the stem count (parenthetical text is dropped first, so "(hunt 8 F5)" credits nothing).
Every "fault of the original (R18)" marker in spec/*.md counts: outside a column-0 item under a Faults heading, or in an indented
list entry, it is an error (KOM-89 F2). Known limit: F1, F-1 and CF1 share one key; an unmarked fault is not seen.
"""
import glob
import os
import re
import shutil
import sys
import tempfile

MARK = re.compile(r"fault of the original \(R18\)", re.I)
LABEL = re.compile(r"^(?:[-*]\s+(?:\*\*)?(?:C?F-?|Fault\s+)(\d+)\b|(\d+)\.\s)")
ITEM = re.compile(r"^(?:[-*]\s|\d+\.\s)")  # any column-0 list entry


INDENTED = re.compile(r"^(\s+)(?:[-*]\s|\d+\.\s)")  # a list entry that is not at column 0


def spec_faults(text, errors=None):
    """IDs of the marked items under a Faults heading. Every marker in the file counts: a marked block that is not a
    column-0 item under a Faults heading, or has no ID, is appended to `errors` as (line, reason). An indented list entry
    and the lines indented deeper than it are a block of their own; a marker there is an error, not credit to the item above."""
    ids, cur, buf, in_faults, start, top = set(), None, "", False, 0, True
    sub, sub_at, sub_start = "", None, 0  # the open indented entry: its text, indent, first line

    def marked(t):
        return bool(MARK.search(re.sub(r"\s+", " ", t)))

    def end_sub():
        nonlocal sub, sub_at
        if sub_at is not None and marked(sub) and errors is not None:
            errors.append((sub_start, "marked fault in an indented list entry (make it a column-0 item under a Faults heading)"))
        sub, sub_at = "", None

    for n, line in enumerate(text.split("\n") + ["## end"], 1):
        head = line.startswith("#")
        m = None if head else LABEL.match(line)
        item = not head and bool(ITEM.match(line))
        ind = INDENTED.match(line)
        if head or item:
            end_sub()
            if marked(buf):
                if not (in_faults and top):
                    errors is None or errors.append((start, "marked fault outside a column-0 item under a Faults heading"))
                elif cur is not None:
                    ids.add(cur)
                elif errors is not None:
                    errors.append((start, "marked fault item with no ID (label it F-n)"))
            cur, buf, start, top = None, "", n, item
            if head:
                in_faults = "fault" in line.lower()
            elif item:
                cur = int(m.group(1) or m.group(2)) if m else None
        elif ind and (sub_at is None or len(ind.group(1)) <= sub_at):
            end_sub()
            sub_at, sub_start = len(ind.group(1)), n
        elif sub_at is not None and line.strip() and len(line) - len(line.lstrip()) <= sub_at:
            end_sub()
        if sub_at is not None:
            sub += line + " "
        else:
            buf += line + " "
    return ids


def named(text):
    """{(spec stem, number)} named in the Not departures section, up to the next heading of any level."""
    sec = re.search(r"^## Not departures.*?(?=^#+ |\Z)", text, re.S | re.M).group(0)
    while True:  # drop parenthetical text, innermost first
        sec, k = re.subn(r"\([^()]*\)", " ", sec)
        if not k:
            break
    parts = re.split(r"`([a-z-]+)\.md`", sec)  # [pre, stem, span, stem, span, ...]
    out = set()
    for stem, span in zip(parts[1::2], parts[2::2]):
        span = re.split(r"\.(?:\s|$)", span)[0]  # same sentence only
        for m in re.finditer(r"\bC?F-?(\d+)\b(?:\s+to\s+C?F-?(\d+)\b)?", span):
            out.update((stem, n) for n in range(int(m.group(1)), int(m.group(2) or m.group(1)) + 1))
        for m in re.finditer(r"\bfaults?\s+(\d+)(?:\s+(to|and)\s+(\d+))?", span):
            a, op, b = int(m.group(1)), m.group(2), m.group(3)
            out.update((stem, n) for n in ([a, int(b)] if op == "and" else range(a, int(b or a) + 1)))
    return out


def check(repo):
    have = named(open(f"{repo}/spec/departures.md", encoding="utf-8").read())
    miss = []
    for f in sorted(glob.glob(f"{repo}/spec/*.md")):
        stem = os.path.basename(f)[:-3]
        if stem != "departures":
            bad = []
            ids = spec_faults(open(f, encoding="utf-8").read(), bad)
            miss += [f"{stem}.md:{n}: {why}" for n, why in bad]
            miss += [f"{stem}.md fault {n}: not named in spec/departures.md" for n in sorted(ids - {k for s, k in have if s == stem})]
    return miss


def planted(repo, spec, edit):
    """check() on a scratch copy of repo/spec with `edit(text)` applied to spec/<spec>.md."""
    with tempfile.TemporaryDirectory() as d:
        shutil.copytree(f"{repo}/spec", f"{d}/spec", ignore=shutil.ignore_patterns("stand", "catalogue"))
        f = f"{d}/spec/{spec}.md"
        text = open(f, encoding="utf-8").read()
        new = edit(text)
        assert new != text, f"plant did not change {spec}.md"
        open(f, "w", encoding="utf-8").write(new)
        return check(d)


def selfcheck(repo="."):
    t = "## Faults of the original\n- F-1: fault of the original (R18), x\n- **F2. y** Fault of the original (R18)\n  more\n- F-3: none\n1. **z** fault of the original (R18)\n- **Fault 4.** a Fault of the\n  original\n  (R18)\n## Other\n7. fault of the original (R18)\n"
    assert spec_faults(t) == {1, 2, 1, 4}, spec_faults(t)
    e = []
    spec_faults("## Faults\n- **Planted.** Fault of the original (R18)\n", e)
    assert e == [(2, "marked fault item with no ID (label it F-n)")], e
    d = "## Not departures: x\nA `a.md` F-1 and CF3 (0DB6:2F10), `b.md` faults 3 to 5, F1 to F2; `c.md` faults 1 and 2. Added (hunt 8 F5): `z.md` F9\n## Next\n`z.md` F9\n"
    assert named(d) == {("a", 1), ("a", 3), ("b", 3), ("b", 4), ("b", 5), ("b", 1), ("b", 2), ("c", 1), ("c", 2), ("z", 9)}, named(d)  # z F9 after the dated sentence stem counts; the one under the next heading does not
    assert check(repo) == [], check(repo)
    # the hunter's three plants (hunt 9 F1), each must turn the check red naming spec and ID
    out = planted(repo, "departures", lambda s: s.replace("`races.md` F3 and ", "", 1))
    assert out == ["races.md fault 3: not named in spec/departures.md"], out  # plant A
    out = planted(repo, "bankruptcy", lambda s: s.replace("## Faults of the original\n", "## Faults of the original\n5. **Planted.** x. Fault of the original (R18), reproduced.\n", 1))
    assert out == ["bankruptcy.md fault 5: not named in spec/departures.md"], out  # plant B
    out = planted(repo, "races", lambda s: s.replace("- **F1.", "- **Fault 1.", 1))
    assert out == [], out  # relabelled alone stays named: only the departures edit below makes it red
    def c(s):
        return s.replace("`races.md` F1 and F2; ", "", 1)
    with tempfile.TemporaryDirectory() as d2:
        shutil.copytree(f"{repo}/spec", f"{d2}/spec", ignore=shutil.ignore_patterns("stand", "catalogue"))
        for sp, fn in (("races", lambda s: s.replace("- **F1.", "- **Fault 1.", 1)), ("departures", c)):
            f = f"{d2}/spec/{sp}.md"
            s = open(f, encoding="utf-8").read()
            assert fn(s) != s, sp
            open(f, "w", encoding="utf-8").write(fn(s))
        out = check(d2)
        assert out == ["races.md fault 1: not named in spec/departures.md", "races.md fault 2: not named in spec/departures.md"], out  # plant C
    # hunt 10 F2: the three plants that used to pass (each on a scratch copy, each red)
    out = planted(repo, "bank", lambda s: s.replace("\n\n## Open questions", "\n  - **F-5:** x fault of the original (R18)\n\n## Open questions", 1))
    assert any("indented list entry" in o for o in out), out  # plant FA (an indented marked entry under F-4)
    out = planted(repo, "bank", lambda s: s.replace("\n## Screens and texts", "\n25. Planted rule. Fault of the original (R18), reproduced.\n\n## Screens and texts", 1))
    assert any("outside a column-0 item" in o for o in out), out  # plant FB (a marked rule)
    out = planted(repo, "bank", lambda s: s + "\n## Bugs of the original\n\n- **F9.** x Fault of the original (R18)\n")
    assert any("outside a column-0 item" in o for o in out), out  # plant FC (a heading without \"fault\")
    assert spec_faults("## Faults\n- F-1: fault of the original (R18)\n  - **F-2:** a\n    b fault of the original (R18)\n") == {1}
    # hunt 31 F1: a departure appended after Not departures names nothing for the fault list
    out = planted(repo, "departures", lambda s: s.replace("`races.md` F3 and ", "", 1) + "\n### Planted departure\n`races.md` F3 is a departure.\n")
    assert out == ["races.md fault 3: not named in spec/departures.md"], out  # plant D
    for h in ("#", "####"):  # PR-259 QUAL 3: any heading level ends the section
        out = planted(repo, "departures", lambda s: s.replace("`races.md` F3 and ", "", 1) + f"\n{h} Planted heading\n`races.md` F3 is a departure.\n")
        assert out == ["races.md fault 3: not named in spec/departures.md"], (h, out)  # plants E and F
    print("check_faults self-check ok")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--selfcheck"]:
        selfcheck(sys.argv[2] if len(sys.argv) > 2 else ".")
        sys.exit(0)
    out = check(sys.argv[1] if len(sys.argv) > 1 else ".")
    print("\n".join(out) if out else "check_faults ok")
    sys.exit(1 if out else 0)
