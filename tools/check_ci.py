"""CI sync check (KOM-313, KOM-315): docs/rules/build-process.md § Checks and .github/workflows/checks.yml run the same checks.

Every § Checks command (its `  # comment` removed) is a `run:` line of the workflow, byte for byte, and every check-like `run:`
line of the workflow is a § Checks command. `cargo test --workspace` is the one exception: it is the workflow's test commands
(TEST_SPLIT), and stand's two shards must be a name filter and its exact `--skip` complement, so no stand test falls between.

usage: check_ci.py [REPO]   exits 1 and lists each difference; `--selfcheck` plants faults in a scratch copy and needs each red.
"""
import os
import re
import shutil
import sys
import tempfile

BP = "docs/rules/build-process.md"
WF = ".github/workflows/checks.yml"
EARLY = "sigkill_of_stand_in_the_first_moments_leaves_nothing"
TEST_SPLIT = [
    "cargo test -p stand -- feed seed gap --skip " + EARLY,
    "cargo test -p stand -- --skip feed --skip seed --skip gap --skip " + EARLY,
    "cargo test --workspace --exclude stand --exclude komersant",
    "cargo test -p komersant",
    "cargo test -p stand --test early_kill",
]
# a workflow line that starts so is a check, and must be in § Checks (setup lines such as `cargo fetch` are not)
CHECKY = re.compile(r"^(awk |tools/|\.venv/bin/python -I (tools|remake)/|cargo run |cargo test (?!--no-run))")


def section_commands(text):
    """The § Checks code-block lines, comments removed."""
    sec = text.split("\n## Checks\n", 1)[1].split("\n## ", 1)[0]
    cmds = []
    for block in re.findall(r"```\n(.*?)```", sec, re.S):
        cmds += [re.sub(r"\s+# .*$", "", l).rstrip() for l in block.splitlines() if l.strip()]
    return cmds


def workflow_commands(text):
    """Every command line of the workflow's `run:` steps; `${{ matrix.cmd }}` is each matrix `cmd:`, split at ` && `."""
    lines, cmds, i = text.splitlines(), [], 0
    while i < len(lines):
        m = re.match(r"^(\s*(?:- )?)run: (.*)$", lines[i])
        i += 1
        if not m:
            continue
        body = m.group(2)
        if re.fullmatch(r"(&\w+ )?[|>]", body):
            ind = len(m.group(1))  # the block is indented deeper than `run:`
            while i < len(lines) and (not lines[i].strip() or len(lines[i]) - len(lines[i].lstrip()) > ind):
                if lines[i].strip():
                    cmds.append(lines[i].strip())
                i += 1
        elif body == "${{ matrix.cmd }}":
            for l in lines:
                c = re.match(r"^\s*cmd: (.*)$", l)
                if c:
                    cmds += c.group(1).split(" && ")
        elif not body.startswith("*"):
            cmds.append(body)
    return cmds


def check(root):
    bp = open(os.path.join(root, BP), encoding="utf-8").read()
    wf = open(os.path.join(root, WF), encoding="utf-8").read()
    want, have = section_commands(bp), workflow_commands(wf)
    bad = []
    if "cargo test --workspace" not in want:
        bad.append("§ Checks: no `cargo test --workspace`")
    for c in want:
        if c == "cargo test --workspace":
            bad += [f"workflow: no step runs `{t}` (part of cargo test --workspace)" for t in TEST_SPLIT if t not in have]
        elif c not in have:
            bad.append(f"workflow: no step runs § Checks command `{c[:100]}`")
    for c in have:
        if CHECKY.match(c) and c not in want and c not in TEST_SPLIT:
            bad.append(f"§ Checks: no command for workflow step `{c[:100]}`")
    a, b = TEST_SPLIT[0].split(" -- ")[1].split(), TEST_SPLIT[1].split(" -- ")[1].split()
    filters = a[: a.index("--skip")]
    if b[0::2] != ["--skip"] * (len(b) // 2) or b[1::2] != filters + [EARLY]:
        bad.append("TEST_SPLIT: stand's two shards are not a filter and its --skip complement")
    return bad


def selfcheck():
    src = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    with tempfile.TemporaryDirectory() as d:
        for f in (BP, WF):
            os.makedirs(os.path.join(d, os.path.dirname(f)), exist_ok=True)
            shutil.copy(os.path.join(src, f), os.path.join(d, f))
        assert check(d) == [], check(d)

        def planted(f, old, new, needle):
            p = os.path.join(d, f)
            text = open(p, encoding="utf-8").read()
            assert old in text, f"plant target {old!r} not in {f}"
            open(p, "w", encoding="utf-8").write(text.replace(old, new, 1))
            out = check(d)
            open(p, "w", encoding="utf-8").write(text)
            assert any(needle in o for o in out), f"{needle!r} not reported for {old!r} -> {new!r}: {out}"

        planted(WF, "run: tools/check_arch.sh 4\n", "run: true\n", "no step runs § Checks command `tools/check_arch.sh 4`")
        planted(BP, "tools/check_arch.sh 6   #", "tools/check_arch.sh 6\ntools/check_arch.sh 7   #", "check_arch.sh 7")
        planted(WF, "run: tools/check_arch.sh 5\n", "run: tools/check_arch.sh 5\n      - run: tools/check_arch.sh 9\n", "no command for workflow step `tools/check_arch.sh 9`")
        planted(WF, " ", " ", "§ Checks command `awk")  # the glossary awk's no-break space
        planted(WF, "cargo test -p komersant\n", "cargo test -p komersant --lib\n", "`cargo test -p komersant`")
        planted(WF, "--skip seed --skip gap", "--skip seed", "`cargo test -p stand -- --skip feed")
    global TEST_SPLIT
    keep = TEST_SPLIT
    TEST_SPLIT = [keep[0], keep[1].replace(" --skip gap", ""), *keep[2:]]
    assert "TEST_SPLIT: stand's two shards are not a filter and its --skip complement" in check(src)
    TEST_SPLIT = keep
    print("check_ci self-check ok")


if __name__ == "__main__":
    if sys.argv[1:] == ["--selfcheck"]:
        selfcheck()
        sys.exit(0)
    out = check(sys.argv[1] if len(sys.argv) > 1 else ".")
    print("\n".join(out) if out else "check_ci ok")
    sys.exit(1 if out else 0)
