import ast
import io
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tokenize

LIST = "tools/public-files.txt"
STAMP = "EXPORTED_FROM"
MARK = "\x00"
VERBATIM_NAMES = ("Cargo.lock", "LICENSE")
MARKDOWN = ("README.md",)
BINARY = (".png", ".bin", ".rec", ".cmr")
PRIVATE = ("spec/catalogue/ru.tsv", "spec/catalogue/context-ru.tsv", "tools/check_faults.py",
           "tools/check_globals.py", "tools/check_addresses.py", "tools/check_ci.py", "tools/regen.sh",
           "tools/annotate.py", "tools/disasm.py", "tools/unlzexe.py",
           "remake/komersant/tests/screens.tsv", "re/image.bin", "original/**")
REF = re.compile(r"(?<![A-Za-z0-9])(?:(?i:kom|pr|dr|hunt)[-_ ]?\d+|R\d+|r\d{2,}|TR\d+|G\d+|GS\d+|OR\d+)(?![0-9])"
                 r"|_r\d+(?![0-9A-Za-z])")
ALLOWED_REF = "R2-D2"
USAGE = """usage: export.py COMMIT DIR [REPO]   builds DIR from COMMIT's objects in REPO (default `.`) by the allow-list at COMMIT's
       tools/public-files.txt, strips comments, writes EXPORTED_FROM (COMMIT's full ID), then checks the result and exits 1
       with a list of faults. DIR must be missing or an empty folder, outside every git checkout.
       export.py --selfcheck   plants each case of its self-check list in scratch repositories and lists every case that
       came out wrong."""
TAINT = "a `#` after a blank on a line that opens ${…} or a quoted $(…)"
QUOTED_HASH = {
    "tools/check_arch.sh": 1,
}


class Refused(Exception):
    pass


def matches(pattern, path):
    if pattern.endswith("/**"):
        return path.startswith(pattern[:-2])
    return re.fullmatch(re.escape(pattern).replace(r"\*", "[^/]*"), path) is not None


def is_public(listing, path):
    lines = [l.strip() for l in listing.splitlines() if l.strip() and not l.strip().startswith("#")]
    return any(matches(l, path) for l in lines if not l.startswith("!")) and not any(
        matches(l[1:], path) for l in lines if l.startswith("!"))


def kind_of(path):
    name = path.rsplit("/", 1)[-1]
    ext = os.path.splitext(name)[1].lower()
    if name in VERBATIM_NAMES:
        return "verbatim"
    if ext == ".md":
        if path not in MARKDOWN:
            raise Refused(f"{path}: only README.md is exported of the Markdown files")
        return "markdown"
    if ext in BINARY:
        return "binary"
    if name in (".gitignore", ".gitattributes") or ext in (".txt", ".tsv"):
        return "hashlines"
    kinds = {".rs": "rust", ".py": "python", ".sh": "sh", ".toml": "toml", ".yml": "yaml", ".yaml": "yaml", ".bat": "batch"}
    if ext not in kinds:
        raise Refused(f"{path}: no stripping rule for this file type")
    return kinds[ext]


def tidy(text):
    out = []
    for line in text.split("\n"):
        if MARK not in line:
            out.append(line)
            continue
        body = line.lstrip(" \t")
        indent = line[:len(line) - len(body)]
        body = re.sub(r"[ \t\x00]*\x00[ \t\x00]*", " ", body).strip()
        if body:
            out.append(indent + body)
    return "\n".join(out)


def strip_rust(src):
    if MARK in src:
        raise Refused(f"line {src.count(chr(10), 0, src.index(MARK)) + 1}: a NUL character")
    out, i, n = [], 0, len(src)

    def refuse(at, what):
        raise Refused(f"line {src.count(chr(10), 0, at) + 1}: {what}")

    def ident_before(k):
        return k > 0 and (src[k - 1].isalnum() or src[k - 1] == "_")

    while i < n:
        ch, nx = src[i], src[i + 1:i + 2]
        if ch == "/" and nx == "/":
            j = src.find("\n", i)
            i = n if j < 0 else j
            out.append(MARK)
        elif ch == "/" and nx == "*":
            depth, j = 0, i
            while True:
                if j >= n:
                    refuse(i, "an unterminated block comment")
                two = src[j:j + 2]
                if two == "/*":
                    depth, j = depth + 1, j + 2
                elif two == "*/":
                    depth, j = depth - 1, j + 2
                    if depth == 0:
                        break
                else:
                    j += 1
            out.append(MARK)
            i = j
        elif not ident_before(i) and (ch == "r" and nx in ('"', "#") or ch in "bc" and nx == "r" and src[i + 2:i + 3] in ('"', "#")):
            k = i + 1 if ch == "r" else i + 2
            h = len(src[k:]) - len(src[k:].lstrip("#"))
            if src[k + h:k + h + 1] != '"':
                out.append(src[i:k])
                i = k
                continue
            end = '"' + "#" * h
            e = src.find(end, k + h + 1)
            if e < 0:
                refuse(i, "an unterminated raw string")
            out.append(src[i:e + len(end)])
            i = e + len(end)
        elif ch == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            if j >= n:
                refuse(i, "an unterminated string")
            out.append(src[i:j + 1])
            i = j + 1
        elif ch == "'" and nx == "\\":
            j = i + 3
            if src[i + 2:i + 3] == "u":
                j = src.find("}", i) + 1
            elif src[i + 2:i + 3] == "x":
                j = i + 5
            if j <= 0 or src[j:j + 1] != "'":
                refuse(i, f"a char literal it cannot read: {src[i:i + 12]!r}")
            out.append(src[i:j + 1])
            i = j + 1
        elif ch == "'" and src[i + 2:i + 3] == "'" and nx not in ("", "\n"):
            out.append(src[i:i + 3])
            i += 3
        else:
            out.append(ch)
            i += 1
    return tidy("".join(out))


def bare_strings(tree):
    for node in ast.walk(tree):
        for field in ("body", "orelse", "finalbody"):
            body = getattr(node, field, None)
            if isinstance(body, list):
                for s in body:
                    if isinstance(s, ast.Expr) and isinstance(s.value, ast.Constant) and isinstance(s.value.value, str):
                        yield s, body


def strip_python(src):
    lines = src.splitlines(keepends=True)
    try:
        tree = ast.parse(src)
        tokens = list(tokenize.generate_tokens(io.StringIO(src).readline))
    except (SyntaxError, tokenize.TokenError) as e:
        raise Refused(f"does not parse: {e}")
    for t in tokens:
        (r, c), text = t.start, t.string
        if t.type == tokenize.COMMENT and not (r == 1 and c == 0 and text.startswith("#!")):
            end = "\n" if lines[r - 1].endswith("\n") else ""
            lines[r - 1] = lines[r - 1][:c].rstrip() + end
            if not lines[r - 1].strip():
                lines[r - 1] = MARK
    emptied = set()
    for s, body in bare_strings(tree):
        first, last = lines[s.lineno - 1], lines[s.end_lineno - 1]
        if first[:s.col_offset].strip() or last[s.end_col_offset:].strip() not in ("", MARK):
            raise Refused(f"line {s.lineno}: a bare string shares its line with code")
        for k in range(s.lineno - 1, s.end_lineno):
            lines[k] = MARK
        if all(isinstance(x, ast.Expr) and isinstance(x.value, ast.Constant) and isinstance(x.value.value, str) for x in body):
            if id(body) not in emptied:
                emptied.add(id(body))
                lines[s.lineno - 1] = " " * s.col_offset + "pass\n"
    out = "".join(l for l in lines if l != MARK)
    try:
        ast.parse(out)
    except SyntaxError as e:
        raise Refused(f"stripped, it no longer parses: {e}")
    return out


def strip_sh_lines(lines, shebang, first=1):
    out, quote = [], None
    braces, quoted_braces, opened, quoted_subs, taint = 0, 0, {}, [], False
    i = 0
    while i < len(lines):
        n0 = n = first + i

        def refuse(what):
            raise Refused(f"line {n}: {what}")

        if shebang and i == 0 and lines[0].startswith("#!"):
            out.append(lines[0])
            i += 1
            continue
        group = [lines[i]]
        i += 1
        while i < len(lines) and continues(group[-1]):
            group.append(lines[i])
            i += 1
        joins = [0]
        for g in group[:-1]:
            joins.append(joins[-1] + len(g) - 2)
        line = "".join(g[:-2] for g in group[:-1]) + group[-1]
        if not (quote or braces or quoted_braces or quoted_subs):
            taint = False
        k, cut = 0, None
        while k < len(line):
            ch = line[k]
            while n - n0 + 1 < len(joins) and joins[n - n0 + 1] <= k:
                n += 1
                if quote == "'" and joins[n - n0] == k:
                    refuse("a backslash-newline inside single quotes, which this lexer does not read")
            _, qbase, bbase = quoted_subs[-1] if quoted_subs else (0, 0, 0)
            if taint and ch == "#" and (k == 0 or line[k - 1] in " \t"):
                refuse(f"{TAINT}, which this lexer does not read")
            if quote == "'":
                quote = None if ch == "'" else quote
            elif quote == '"':
                if ch == "\\":
                    k += 1
                elif ch == "$" and line[k + 1:k + 2] == "{":
                    quoted_braces += 1
                    taint = True
                    k += 1
                elif ch == "$" and line[k + 1:k + 2] == "(":
                    if not quoted_subs:
                        opened["qsub"] = n
                    quoted_subs.append([0, quoted_braces, braces])
                    quote, taint = None, True
                    k += 1
                elif ch == "}" and quoted_braces > qbase:
                    quoted_braces -= 1
                elif ch == '"' and quoted_braces > qbase:
                    refuse("a quote inside a quoted ${…}, which this lexer does not read")
                elif ch == '"':
                    quote = None
                elif ch == "`":
                    refuse("a backquote, which this lexer does not read")
            elif ch == "\\":
                if line[k + 1:k + 2] in ("", " ", "\t", "#"):
                    refuse("a backslash before a blank or a `#`, which this lexer does not read")
                k += 1
            elif ch == "$" and line[k + 1:k + 2] == "'":
                refuse("a $'…' string, which this lexer does not read")
            elif ch == "$" and line[k + 1:k + 2] == "{":
                braces += 1
                opened.setdefault(braces, n)
                taint = True
                k += 1
            elif ch == "}" and braces > bbase:
                opened.pop(braces, None)
                braces -= 1
            elif ch in "()" and quoted_subs and braces > bbase:
                refuse(f"a `{ch}` inside ${{…}} inside a quoted $(…), which this lexer does not read")
            elif ch == "(" and quoted_subs:
                quoted_subs[-1][0] += 1
            elif ch == ")" and quoted_subs:
                if quoted_subs[-1][0]:
                    quoted_subs[-1][0] -= 1
                else:
                    quoted_subs.pop()
                    quote = '"'
            elif quoted_subs and re.match(r"case([ \t\n\\]|$)", line[k:]) and (k == 0 or line[k - 1] in " \t;&|("):
                refuse("the word `case` inside a quoted $(…): a pattern's `)` would close it early, which this lexer does "
                       "not read; rewrite the line")
            elif ch in "'\"":
                quote = ch
                opened["quote"] = n
            elif ch == "`":
                refuse("a backquote, which this lexer does not read")
            elif ch == "#":
                prev = line[k - 1] if k else " "
                if prev in " \t":
                    cut = k
                    break
                if prev in ";&|()<>":
                    refuse(f"a `#` after {prev!r}, which this lexer does not read")
            elif line.startswith("<<<", k):
                k += 2
            elif line.startswith("<<", k):
                refuse("a here-document, which the export refuses whatever its form")
            k += 1
        if cut is not None and cut < joins[-1]:
            refuse("a comment that ends in a backslash-newline, which this lexer does not read")
        out += group[:-1]
        if cut is None:
            out.append(group[-1])
        else:
            kept = group[-1][:cut - joins[-1]].rstrip()
            if kept.strip():
                out.append(kept + ("\n" if line.endswith("\n") else ""))
            elif len(group) > 1:
                refuse("a `#` after a line continuation, which this lexer does not read")
    if quote:
        raise Refused(f"line {opened['quote']}: an unterminated quote")
    if braces:
        raise Refused(f"line {opened[1]}: an unterminated ${{…}}")
    if quoted_subs:
        raise Refused(f"line {opened['qsub']}: an unterminated quoted $(…)")
    return out


def continues(line):
    body = line[:-1] if line.endswith("\n") else None
    return body is not None and (len(body) - len(body.rstrip("\\"))) % 2 == 1


def strip_sh(src):
    return "".join(strip_sh_lines(src.splitlines(keepends=True), shebang=True))


def strip_toml(src):
    out, state, opened = [], None, 0
    for n, line in enumerate(src.splitlines(keepends=True), 1):
        k, cut = 0, None
        while k < len(line):
            if state:
                if state == '"""' and line[k] == "\\":
                    k += 2
                    continue
                if line.startswith(state, k):
                    k += 3
                    state = None
                    continue
                k += 1
                continue
            ch = line[k]
            if line.startswith('"""', k) or line.startswith("'''", k):
                state, opened = line[k:k + 3], n
                k += 3
                continue
            if ch in "\"'":
                j = k + 1
                while j < len(line) and line[j] != ch and line[j] != "\n":
                    j += 2 if ch == '"' and line[j] == "\\" else 1
                if j >= len(line) or line[j] != ch:
                    raise Refused(f"line {n}: an unterminated string")
                k = j + 1
                continue
            if ch == "#":
                cut = k
                break
            k += 1
        if cut is None:
            out.append(line)
        elif line[:cut].strip():
            out.append(line[:cut].rstrip() + ("\n" if line.endswith("\n") else ""))
    if state:
        raise Refused(f"line {opened}: an unterminated multi-line string")
    return "".join(out)


def strip_yaml_line(line, n):
    k, value_start, depth = len(line) - len(line.lstrip(" ")), True, 0
    while k < len(line):
        ch = line[k]
        if ch in "'\"" and value_start:
            j = k + 1
            while j < len(line) and line[j] != "\n":
                if ch == '"' and line[j] == "\\":
                    j += 2
                    continue
                if line[j] == ch:
                    if ch == "'" and line[j + 1:j + 2] == "'":
                        j += 2
                        continue
                    break
                j += 1
            if j >= len(line) or line[j] != ch:
                raise Refused(f"line {n}: a quoted scalar that does not close on its line")
            k, value_start = j + 1, False
            continue
        if ch == "#" and (k == 0 or line[k - 1] in " \t"):
            line = line[:k].rstrip() + "\n"
            break
        if ch in "[{":
            depth += 1
        elif ch in "]}":
            depth -= 1
        if ch in "[{,":
            value_start = True
        elif ch in ":-" and line[k + 1:k + 2] in (" ", "\n", ""):
            value_start = True
        elif ch != " ":
            value_start = False
        k += 1
    if depth:
        raise Refused(f"line {n}: a flow collection that does not close on its line")
    return line if line.strip() else None


def strip_yaml(src):
    lines = src.splitlines(keepends=True)
    out, i = [], 0
    while i < len(lines):
        n = i + 1
        line = strip_yaml_line(lines[i], n)
        i += 1
        if line is None:
            continue
        out.append(line)
        body = line.rstrip()
        if not re.search(r"(^|[\s:-])[|>][-+0-9]*$", body):
            continue
        m = re.fullmatch(r"( *)(- )?([A-Za-z_][A-Za-z0-9_-]*): \|", body)
        if not m:
            raise Refused(f"line {n}: a block scalar header it does not read, only `key: |`: {body.strip()!r}")
        indent, block = len(m.group(1)) + (2 if m.group(2) else 0), []
        while i < len(lines) and (not lines[i].strip() or len(lines[i]) - len(lines[i].lstrip(" ")) > indent):
            block.append(lines[i])
            i += 1
        if m.group(3) == "run":
            ind = min((len(b) - len(b.lstrip(" ")) for b in block if b.strip()), default=0)
            block = strip_sh_lines([b[ind:] if b.strip() else b for b in block], shebang=False, first=n + 1)
            block = [" " * ind + b if b.strip() else b for b in block]
            if not any(b.strip() for b in block):
                raise Refused(f"line {n}: a run block left empty")
        elif any("#" in b for b in block):
            raise Refused(f"line {n}: a `#` in the {m.group(3)!r} block, which is no shell")
        out.extend(block)
    return "".join(out)


def strip_hashlines(src):
    return "".join(l for l in src.splitlines(keepends=True) if not l.startswith("#"))


def strip_batch(src):
    for n, line in enumerate(src.splitlines(), 1):
        if re.search(r"(?i)\brem\b|::|%=|^\s*@?\s*:", line):
            raise Refused(f"line {n}: a batch comment (`rem`, `::`, a `:` label or `%=`), which the export refuses")
    return src


def strip_markdown(src):
    for n, line in enumerate(src.splitlines(), 1):
        if "<!--" in line:
            raise Refused(f"line {n}: an HTML comment")
        if re.match(r" {0,3}\[[^\]]*\]:[ \t]*#", line):
            raise Refused(f"line {n}: a link definition to `#`, the Markdown comment idiom")
    return src


STRIP = {"rust": strip_rust, "python": strip_python, "sh": strip_sh, "toml": strip_toml, "yaml": strip_yaml,
         "hashlines": strip_hashlines, "batch": strip_batch, "markdown": strip_markdown, "verbatim": lambda s: s}


def git(repo, *args):
    return subprocess.run(["git", "-C", repo, *args], check=True, capture_output=True).stdout


def public_entries(repo, commit):
    listing = git(repo, "show", f"{commit}:{LIST}").decode()
    out = []
    for entry in git(repo, "ls-tree", "-r", "-z", commit).split(b"\0"):
        if not entry:
            continue
        meta, path = entry.decode().split("\t", 1)
        mode, kind, blob = meta.split()
        if is_public(listing, path):
            if any(matches(p, path) for p in PRIVATE):
                raise Refused(f"{path}: a private file, which is never exported")
            if kind != "blob" or mode not in ("100644", "100755"):
                raise Refused(f"{path}: mode {mode} {kind}, only plain files and executables are exported")
            out.append((mode, blob, path))
    return out


def check_target(dest):
    tree = os.path.realpath(dest)
    while True:
        if os.path.lexists(os.path.join(tree, ".git")):
            raise Refused(f"{dest}: is the git checkout {tree} or inside it")
        if os.path.dirname(tree) == tree:
            break
        tree = os.path.dirname(tree)
    if os.path.lexists(dest) and (os.path.islink(dest) or not os.path.isdir(dest) or os.listdir(dest)):
        raise Refused(f"{dest}: not an empty folder")


def export(repo, commit, dest):
    full = git(repo, "rev-parse", "--verify", f"{commit}^{{commit}}").decode().strip()
    entries = public_entries(repo, full)
    check_target(dest)
    tree = []
    for mode, blob, path in entries:
        data = git(repo, "cat-file", "blob", blob)
        kind = kind_of(path)
        if kind != "binary":
            try:
                data = STRIP[kind](data.decode("utf-8")).encode("utf-8")
            except UnicodeDecodeError as e:
                line = data.count(b"\n", 0, e.start) + 1
                raise Refused(f"{path}: line {line}: not UTF-8 text")
            except Refused as e:
                raise Refused(f"{path}: {e}")
        tree.append((mode, path, data))
    os.makedirs(dest, exist_ok=True)
    for mode, path, data in tree:
        target = os.path.join(dest, path)
        os.makedirs(os.path.dirname(target) or dest, exist_ok=True)
        with open(target, "wb") as f:
            f.write(data)
        os.chmod(target, 0o755 if mode == "100755" else 0o644)
    with open(os.path.join(dest, STAMP), "w") as f:
        f.write(full + "\n")
    return full, entries


def refs(text):
    text = re.sub(r"\\[tnr]", "  ", text)
    for m in REF.finditer(text):
        if not text.startswith(ALLOWED_REF, m.start()):
            yield m.group(0)


def faults(repo, full, entries, dest, quoted_hash=None, exec_bits=os.name != "nt"):
    quoted_hash = QUOTED_HASH if quoted_hash is None else quoted_hash
    out = []
    want = {p: m for m, _, p in entries}
    want[STAMP] = "100644"
    seen = {}
    for root, dirs, files in os.walk(dest):
        dirs[:] = [d for d in dirs if not (root == dest and d == ".git")]
        for name in files + [d for d in dirs if os.path.islink(os.path.join(root, d))]:
            p = os.path.join(root, name)
            rel = os.path.relpath(p, dest).replace(os.sep, "/")
            if os.path.islink(p):
                out.append(f"{rel}: a link")
                continue
            seen[rel] = "100755" if os.stat(p).st_mode & 0o100 else "100644"
    out += [f"{p}: not on the allow-list" for p in sorted(set(seen) - set(want))]
    out += [f"{p}: missing from the export" for p in sorted(set(want) - set(seen))]
    out += [f"{p}: mode {seen[p]}, the commit has {want[p]}" for p in sorted(set(seen) & set(want))
            if exec_bits and seen[p] != want[p]]
    hashes = {}
    for rel in sorted(set(seen) & set(want)):
        out += [f"{rel}: a tracker reference in the path: {r}" for r in refs(rel)]
        if rel != STAMP and kind_of(rel) == "binary":
            continue
        with open(os.path.join(dest, rel), encoding="utf-8") as f:
            text = f.read()
        for n, line in enumerate(text.splitlines(), 1):
            out += [f"{rel}:{n}: a tracker reference: {r}" for r in refs(line)]
        if rel == STAMP:
            continue
        kind = kind_of(rel)
        private = git(repo, "show", f"{full}:{rel}").decode("utf-8")
        if kind == "python":
            out += python_faults(rel, private, text)
        elif kind == "hashlines":
            out += [f"{rel}:{n}: a `#` line" for n, line in enumerate(text.splitlines(), 1) if line.startswith("#")]
        elif kind in ("sh", "yaml"):
            lines = [(n, l) for n, l in enumerate(text.splitlines(), 1) if not (kind == "sh" and n == 1 and l.startswith("#!"))]
            hits = [n for n, l in lines if any(c == "#" and (k == 0 or l[k - 1] in " \t") for k, c in enumerate(l))]
            if len(hits) != quoted_hash.get(rel, 0):
                out += [f"{rel}:{n}: a `#` that could start a comment" for n in hits]
                if rel in quoted_hash:
                    out.append(f"{rel}: {len(hits)} such `#`, the allowance is {quoted_hash[rel]}")
            hashes[rel] = True
            if kind == "sh" and subprocess.run(["sh", "-n", os.path.join(dest, rel)], capture_output=True).returncode:
                out.append(f"{rel}: sh -n fails")
    out += [f"{rel}: in the quoted-`#` allowance but not exported" for rel in quoted_hash if rel not in hashes]
    return out


class NoBareStrings(ast.NodeTransformer):
    def generic_visit(self, node):
        super().generic_visit(node)
        for field in ("body", "orelse", "finalbody"):
            body = getattr(node, field, None)
            if isinstance(body, list) and body and all(isinstance(s, ast.stmt) for s in body):
                kept = [s for s in body if not (isinstance(s, ast.Expr) and isinstance(s.value, ast.Constant)
                                                and isinstance(s.value.value, str))]
                setattr(node, field, kept or [ast.Pass()])
        return node


def python_faults(rel, private, public):
    out = []
    try:
        tokens = list(tokenize.generate_tokens(io.StringIO(public).readline))
        same = ast.dump(NoBareStrings().visit(ast.parse(private))) == ast.dump(ast.parse(public))
    except (SyntaxError, tokenize.TokenError) as e:
        return [f"{rel}: does not parse: {e}"]
    out += [f"{rel}:{t.start[0]}: a comment" for t in tokens
            if t.type == tokenize.COMMENT and not (t.start == (1, 0) and t.string.startswith("#!"))]
    if not same:
        out.append(f"{rel}: its syntax tree differs from the source's without the bare strings")
    return out


def selfcheck():
    bad = []
    posix = os.name != "nt"

    def expect(label, got, want):
        if got != want:
            bad.append(f"{label}: got {got!r}, want {want!r}")

    def plant(files, executable=(), links=()):
        repo = tempfile.mkdtemp(prefix="export-selfcheck-")
        subprocess.run(["git", "init", "-q", repo], check=True)
        for path, text in files.items():
            os.makedirs(os.path.join(repo, os.path.dirname(path)), exist_ok=True)
            with open(os.path.join(repo, path), "wb") as f:
                f.write(text if isinstance(text, bytes) else text.encode("utf-8"))
            if path in executable:
                os.chmod(os.path.join(repo, path), 0o755)
        for path, to in links:
            os.symlink(to, os.path.join(repo, path))
        subprocess.run(["git", "-C", repo, "add", "-A"], check=True)
        for path in executable:
            subprocess.run(["git", "-C", repo, "update-index", "--chmod=+x", path], check=True)
        subprocess.run(["git", "-C", repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "t"], check=True)
        return repo

    def rmtree(d):
        def again(f, p, _):
            os.chmod(p, 0o700)
            f(p)
        shutil.rmtree(d, **({"onexc": again} if sys.version_info >= (3, 12) else {"onerror": again}))

    def run(files, quoted=None, tamper=None, executable=(), exec_bits=posix):
        repo, dest = plant(files, executable), tempfile.mkdtemp(prefix="export-selfcheck-out-")
        try:
            full, entries = export(repo, "HEAD", dest)
            out = {p: open(os.path.join(dest, p), encoding="utf-8").read() for _, _, p in entries}
            modes = {p: os.stat(os.path.join(dest, p)).st_mode & 0o777 for _, _, p in entries}
            if tamper:
                tamper(dest)
            return out, modes, faults(repo, full, entries, dest, quoted or {}, exec_bits)
        finally:
            rmtree(repo)
            rmtree(dest)

    def refused(label, files, why, links=()):
        repo, dest = plant(files, links=links), tempfile.mkdtemp(prefix="export-selfcheck-out-")
        try:
            export(repo, "HEAD", dest)
            bad.append(f"{label}: not refused, want {why!r}")
        except Refused as e:
            if why not in str(e):
                bad.append(f"{label}: refused as {e}, want {why!r}")
            expect(f"{label}: nothing written", os.listdir(dest), [])
        finally:
            rmtree(repo)
            rmtree(dest)

    def stripped(strip, src):
        try:
            return strip(src)
        except Refused as e:
            return f"refused: {e}"

    listing = "# header\ntools/public-files.txt\nREADME.md\na/**\n!a/private.rs\n"
    rust = ('//! inner doc\n/// outer doc\nfn f<\'a>(x: &\'a str) -> &\'a str {\n    // SAFETY: a planted line\n'
            '    let s = "// not a comment /* nor this */";\n    let r = br#"raw " // kept"#;\n    let c = \'\\\'\';\n'
            '    let q = \'"\'; let t = 1 /* a /* nested */ block */ + 2;\n    /** block doc */\n    x // trailing\n}\n')
    python = ('#!/usr/bin/env python3\n"""Module doc."""\nimport sys  # why\n\n\ndef g():\n    """Only a docstring."""\n\n\n'
              'def h():\n    """Doc."""\n    return "# not a comment"\n')
    sh = ("#!/bin/sh\n# a comment\nx=${pair#*=}\necho '#' \"#\" $# \"a\\\"b\" \\$x\necho 'a\n# quoted text\nb'\n"
          "ls \\\n  -l  # after a continuation\n")
    toml = '# head\n[package]\nname = "a#b"  # trailing\ns = """\n# inside\n"""\nl = \'x#y\'\n'
    yaml = ("# head\non:\n  push:\n    paths: [\"a # b\"]\njobs:\n  a:\n    steps:\n      - uses: x@1 # v1\n      - run: |\n"
            "          # a shell comment\n          echo \"#\" ${a#b}\n          x=1  # trailing\n      - with:\n          path: |\n            a/b\n")
    BAT = '@echo off\nchcp 65001 >nul\nif "%s%"=="0" exit /b 0\necho Remark: «x» & set /p _=\n'
    files = {"tools/public-files.txt": listing, "README.md": "# Title\n", "a/x.rs": rust, "a/x.py": python, "a/x.sh": sh,
             "a/x.toml": toml, "a/x.yml": yaml, "a/v.txt": "# header\n1 2\n", "a/t.tsv": "id\tx\n# note\nr\t1\n",
             "a/.gitignore": "# why\ntarget/\n", "a/.gitattributes": "# why\n* -text\n", "a/x.bat": BAT, "a/LICENSE": "MIT\n", "a/Cargo.lock": "# cargo's header\nversion = 4\n", "a/p.png": "png", "a/private.rs": "fn p() {}\n"}

    out, modes, found = run(files, executable=("a/x.sh",))
    expect("the second scan names the quoted `#`", found,
           ["a/x.sh:5: a `#` that could start a comment", "a/x.yml:3: a `#` that could start a comment"])
    expect("a `!` line keeps a file private", "a/private.rs" in out, False)
    expect("rust", out["a/x.rs"], "fn f<'a>(x: &'a str) -> &'a str {\n    let s = \"// not a comment /* nor this */\";\n"
           "    let r = br#\"raw \" // kept\"#;\n    let c = '\\'';\n    let q = '\"'; let t = 1 + 2;\n    x\n}\n")
    expect("python", out["a/x.py"], "#!/usr/bin/env python3\nimport sys\n\n\ndef g():\n    pass\n\n\ndef h():\n    return \"# not a comment\"\n")
    expect("sh", out["a/x.sh"], "#!/bin/sh\nx=${pair#*=}\necho '#' \"#\" $# \"a\\\"b\" \\$x\necho 'a\n# quoted text\nb'\nls \\\n  -l\n")
    expect("toml", out["a/x.toml"], "[package]\nname = \"a#b\"\ns = \"\"\"\n# inside\n\"\"\"\nl = 'x#y'\n")
    expect("yaml", out["a/x.yml"], "on:\n  push:\n    paths: [\"a # b\"]\njobs:\n  a:\n    steps:\n      - uses: x@1\n      - run: |\n"
           "          echo \"#\" ${a#b}\n          x=1\n      - with:\n          path: |\n            a/b\n")
    expect("txt, tsv, .gitignore, .gitattributes", (out["a/v.txt"], out["a/t.tsv"], out["a/.gitignore"], out["a/.gitattributes"]),
           ("1 2\n", "id\tx\nr\t1\n", "target/\n", "* -text\n"))
    expect("bat, byte for byte", out["a/x.bat"], BAT)
    expect("verbatim and binary", (out["README.md"], out["a/LICENSE"], out["a/Cargo.lock"], out["a/p.png"]),
           ("# Title\n", "MIT\n", "# cargo's header\nversion = 4\n", "png"))
    expect("the list's own `#` lines", out["tools/public-files.txt"], "tools/public-files.txt\nREADME.md\na/**\n!a/private.rs\n")
    if posix:
        expect("modes", (modes["a/x.sh"], modes["a/x.rs"]), (0o755, 0o644))

    expect("rust '\\u{…}' and '\\x..'", stripped(strip_rust, "let u = '\\u{2F}'; // a\nlet h = '\\x2F'; // b\n"),
           "let u = '\\u{2F}';\nlet h = '\\x2F';\n")
    expect("rust cr#", stripped(strip_rust, 'let c = cr#"x " // kept"#; // gone\n'), 'let c = cr#"x " // kept"#;\n')
    expect("toml '''", stripped(strip_toml, "m = '''\n# kept\n'''\n"), "m = '''\n# kept\n'''\n")
    expect("sh ${#v}, $# and { …; }, the comment on the next line", stripped(strip_sh, 'echo ${#v} $#\nf() { x; } # c\n'),
           'echo ${#v} $#\nf() { x; }\n')
    kept = ('cd "$(dirname "$0")/x"\ny="$(echo "$(date)")" "$((1+2))"\nz="$(printf %s "a"\n  "b")"\n'
            'x="$( (echo a); echo \'b" c\' )"\ncat <<< "a #b"\necho "a << b"\n')
    expect("sh quoted $(…): nested, $((…)), over two lines, a ( … ) inside; a here-string; a quoted <<", stripped(strip_sh, kept + "w=1 # e\n"),
           kept + "w=1\n")

    expect("allowance met", run(files, {"a/x.sh": 1, "a/x.yml": 1})[2], [])
    expect("allowance off", run(files, {"a/x.sh": 2, "a/gone.sh": 1})[2],
           ["a/x.sh:5: a `#` that could start a comment", "a/x.sh: 1 such `#`, the allowance is 2",
            "a/x.yml:3: a `#` that could start a comment", "a/gone.sh: in the quoted-`#` allowance but not exported"])
    files = {**files, "a/x.sh": sh.replace("# quoted text", "quoted text"), "a/x.yml": yaml.replace("a # b", "a b")}
    expect("clean", run(files)[2], [])

    def no_bit(dest):
        os.chmod(os.path.join(dest, "a/x.sh"), 0o644)
    expect("no execute bits", run(files, tamper=no_bit, executable=("a/x.sh",), exec_bits=False)[2], [])
    if posix:
        expect("execute bits", run(files, tamper=no_bit, executable=("a/x.sh",), exec_bits=True)[2],
               ["a/x.sh: mode 100644, the commit has 100755"])

    forms = ["KO" + "M-7", "KO" + "M 7", "KO" + "M7", "ko" + "m_7", "P" + "R-1", "D" + "R 5", "R" + "9", "r" + "12", "TR" + "5",
             "G" + "6", "G" + "S2", "OR" + "3", "Hu" + "nt 4", "hu" + "nt-4", "_r" + "12"]
    text = "".join(f'const C{i}: &str = "x {f} y";\n' for i, f in enumerate(forms)) + 'const N: &str = "R2-D2";\n'
    found = run({**files, "a/y.rs": text, "a/" + forms[0] + ".txt": "x\n"})[2]
    expect("escapes before a reference", list(refs("a\\t" + forms[0] + " b\\n" + forms[4] + " c\\r" + forms[8])),
           [forms[0], forms[4], forms[8]])
    expect("references", found, [f"a/{forms[0]}.txt: a tracker reference in the path: {forms[0]}"]
           + [f"a/y.rs:{i + 1}: a tracker reference: {f}" for i, f in enumerate(forms)])

    def tamper(dest):
        with open(os.path.join(dest, "a/extra.txt"), "w") as f:
            f.write("x\n")
        os.remove(os.path.join(dest, "a/v.txt"))
        os.chmod(os.path.join(dest, "a/x.rs"), 0o755)
        os.symlink("x.rs", os.path.join(dest, "a/link.rs"))
        with open(os.path.join(dest, "a/t.tsv"), "a") as f:
            f.write("# left\n")
        with open(os.path.join(dest, "a/x.py"), "a") as f:
            f.write("y = 2  # left\n")
    expect("the tree checks", sorted(run(files, tamper=tamper)[2]), sorted([
        "a/link.rs: a link", "a/extra.txt: not on the allow-list", "a/v.txt: missing from the export",
        "a/x.py:11: a comment", "a/t.tsv:3: a `#` line", "a/x.py: its syntax tree differs from the source's without the bare strings"]
        + ["a/x.rs: mode 100755, the commit has 100644"] * posix))
    expect("sh -n", run({**files, "a/bad.sh": "if true; then\n"})[2], ["a/bad.sh: sh -n fails"])

    HEREDOC = "a here-document, which the export refuses"
    SUBS = [
        ("`#` in a quoted $(…)", 'x=1\necho "$(echo x #y)" done\n', 2, TAINT),
        ("`#` in a quoted $(…), two lines", 'x="$(echo a #b\nc)"\n', 1, TAINT),
        ("quoted `#` in a quoted $(…)", 'echo "$(echo "x #y")" done\n', 1, TAINT),
        ("quoted `#` in a quoted $(…), two lines", 'x="$(echo "a #b\nc")"\n', 1, TAINT),
        ("`#` on a continued line", 'x="$(echo a)" \\\n  y #b\n', 2, TAINT),
        ("`#` after the quoted $(…) closes", 'x="$(echo a)" #b\n', 1, TAINT),
        ("`}` in a quoted $(…)'s own quote", 'x="${v:-$(echo "}")"a #b\nc"}"\necho "$x"\n', 1, "a quote inside a quoted ${…}"),
        ("`)` in ${…} in a quoted $(…)", 'v="q)"\nx="$(echo ${v%)} "x }" "a #b\n" )"\necho "$x"\n', 2,
         "a `)` inside ${…} inside a quoted $(…)"),
        ("`)` in ${…} in a subshell in a quoted $(…)", 'x="$( (echo ${v%)}); echo "a #b\nc" )"\n', 1,
         "a `)` inside ${…} inside a quoted $(…)"),
        ("`)` in ${…} before a `}`", 'x="$(echo ${v%)} "}" "a #b\nc")"\n', 1, "a `)` inside ${…} inside a quoted $(…)"),
        ("case in a quoted $(…)", 'x="$(case $y in a) echo "b #c";; esac)"\n', 1, "the word `case` inside a quoted $(…)"),
        ("case and a continuation in a quoted $(…)", 'y=a\nx="$(case\\\n $y in a) echo "b #c\nd";; esac)"\necho "$x"\n', 2,
         "the word `case` inside a quoted $(…)"),
        ("`$\\` before `(`", 'x="$\\\n(echo "a #b\nc")"\n', 2, TAINT),
        ("`$\\` before `{`", 'echo $\\\n{v:-a #b\n}\n', 2, TAINT),
        ("`${\\` in a quote", 'echo "${\\\nv:- #b}"\n', 2, TAINT),
        ("`cas\\e` in a quoted $(…)", 'x="$(cas\\\ne $y in a) echo "b #c";; esac)"\n', 1, "the word `case` inside a quoted $(…)"),
        ("`ca\\se` in a quoted $(…)", 'y=a\nx="$(ca\\\nse $y in a) echo "b\nc #f";; esac)"\n: ";; esac)"\necho "$x"\n', 2,
         "the word `case` inside a quoted $(…)"),
        ("`#` on the next line of an open ${…}", 'echo ${v:-a\nb #c\n}\n', 2, TAINT),
        ("`#` after a `}` in a quoted $(…) in ${…}", 'echo ${a:-"$(echo })"\nb #c\n}\n', 2, TAINT),
        ("`#` at a line's start in an open ${…}", 'echo ${v:-a\n#b\n}\n', 2, TAINT),
        ("here-document, a body line ending in a backslash", 'x=1\ncat <<EOF\na\\\nEOF\nx #y\nEOF\n', 2, HEREDOC),
        ("here-document, a quoted delimiter", "cat <<'EOF'\nx #y\nEOF\n", 1, HEREDOC),
        ("here-document, a double-quoted delimiter", 'cat << "EOF"\nx #y\nEOF\n', 1, HEREDOC),
        ("here-document, <<-", "cat <<-EOF\n\tx #y\n\tEOF\n", 1, HEREDOC),
        ("here-document in a quoted $(…)", 'h="$(cat <<EOF\na #b\nEOF\n)"\n', 1, HEREDOC),
    ]
    cases = [
        ("an unknown type", "a/x.c", "int x;\n", "a/x.c: no stripping rule"),
        ("a .md other than README.md", "a/notes.md", "# n\n", "a/notes.md: only README.md"),
        ("an HTML comment in README.md", "README.md", "# T\n<!-- x -->\n", "README.md: line 2: an HTML comment"),
        ("rust string", "a/z.rs", 'fn a() {}\nlet s = "open;\n', "a/z.rs: line 2: an unterminated string"),
        ("rust block comment", "a/z.rs", "/* open\n", "a/z.rs: line 1: an unterminated block comment"),
        ("rust raw string", "a/z.rs", 'let s = r#"open\n', "a/z.rs: line 1: an unterminated raw string"),
        ("rust char literal", "a/z.rs", "let c = '\\q;\n", "a/z.rs: line 1: a char literal"),
        ("rust NUL", "a/z.rs", "fn a() {}\nlet c = '\x00';\n", "a/z.rs: line 2: a NUL character"),
        ("not UTF-8", "a/z.rs", b"fn a() {}\n// \xff\n", "a/z.rs: line 2: not UTF-8"),
        ("a `[//]: #` comment in README.md", "README.md", "# T\n\n[//]: # (x)\n", "README.md: line 3: a link definition to `#`"),
        ("sh backquote", "a/z.sh", "echo `date`\n", "a/z.sh: line 1: a backquote"),
        ("sh backquote in quotes", "a/z.sh", 'x=1\necho "`date`"\n', "a/z.sh: line 2: a backquote"),
        *[(f"sh `#` after {c!r}", "a/z.sh", f"x=1\na{c}# c\n", f"a/z.sh: line 2: a `#` after {c!r}") for c in ";&|()<>"],
        ("sh open quote", "a/z.sh", "echo 'open\n", "a/z.sh: line 1: an unterminated quote"),
        ("sh open quote, later", "a/z.sh", "# it's\nx=1\necho 'open\nmore\n", "a/z.sh: line 3: an unterminated quote"),
        ("sh `#` in ${…}", "a/z.sh", "x=1\necho ${N:- #a} done\n", f"a/z.sh: line 2: {TAINT}"),
        ("sh quoted `}` in ${…}", "a/z.sh", 'x=1\necho ${a:-"}" #x}\n', f"a/z.sh: line 2: {TAINT}"),
        ("sh `#` after ${…}", "a/z.sh", "x=1\necho ${a} #x\n", f"a/z.sh: line 2: {TAINT}"),
        ("sh `#` in a quoted ${…}", "a/z.sh", 'echo "${v// #/-}"\n', f"a/z.sh: line 1: {TAINT}"),
        ("sh quote in a quoted ${…}", "a/z.sh", 'x=1\necho "${v:-"a #b"}"\n', "a/z.sh: line 2: a quote inside a quoted ${…}"),
        ("sh open ${…}", "a/z.sh", "x=1\necho ${a\nb\n", "a/z.sh: line 2: an unterminated ${…}"),
        *[(f"sh {label}", "a/z.sh", text, f"a/z.sh: line {n}: {why}") for label, text, n, why in SUBS],
        *[(f"sh case after {c!r} in a quoted $(…)", "a/z.sh", f'x="$(true{c}case $y in *) ;; esac)"\n',
           "a/z.sh: line 1: the word `case` inside a quoted $(…)") for c in ";&|"],
        ("sh case at a line's start in a quoted $(…)", "a/z.sh", 'x="$(\ncase $y in *) ;; esac)"\n',
         "a/z.sh: line 2: the word `case` inside a quoted $(…)"),
        ("sh case at the end in a quoted $(…)", "a/z.sh", 'x="$(true;case', "a/z.sh: line 1: the word `case` inside"),
        ("sh open quoted $(…)", "a/z.sh", 'x=1\necho "$(date\n', "a/z.sh: line 2: an unterminated quoted $(…)"),
        ("sh backslash-newline in single quotes", "a/z.sh", "x=1\necho 'a\\\nb'\n",
         "a/z.sh: line 3: a backslash-newline inside single quotes"),
        ("sh comment ending in a backslash-newline", "a/z.sh", "x=1 # c \\\ny=2\n",
         "a/z.sh: line 1: a comment that ends in a backslash-newline"),
        ("sh open quoted $(…), lines after", "a/z.sh", 'x=1\necho "$(date\nmore\n', "a/z.sh: line 2: an unterminated quoted $(…)"),
        ("sh $'", "a/z.sh", "echo $'a\\'b # c'\n", "a/z.sh: line 1: a $'"),
        ("sh escaped #", "a/z.sh", "echo \\# x\n", "a/z.sh: line 1: a backslash before"),
        ("sh escaped blank", "a/z.sh", "echo a\\ #b\n", "a/z.sh: line 1: a backslash before"),
        ("sh here-document", "a/z.sh", "cat <<$x\n", "a/z.sh: line 1: a here-document"),
        ("sh open here-document", "a/z.sh", "x=1\ncat<<EOF\nx\n", "a/z.sh: line 2: a here-document"),
        ("sh `#` after a continuation", "a/z.sh", "ls \\\n#x\n", "a/z.sh: line 2: a `#` after a line continuation"),
        ("toml string", "a/z.toml", 'a = "open\n', "a/z.toml: line 1: an unterminated string"),
        ("toml multi-line string", "a/z.toml", 'x = 1\na = """\nopen\n', "a/z.toml: line 2: an unterminated multi-line string"),
        ("yaml `#` in a block", "a/z.yml", "a: |\n  # x\n", "a/z.yml: line 1: a `#` in the 'a' block"),
        ("yaml quote", "a/z.yml", "a: 'open\n", "a/z.yml: line 1: a quoted scalar"),
        ("yaml |2", "a/z.yml", "run: |2\n  echo 'x #y'\n", "a/z.yml: line 1: a block scalar header"),
        ("yaml - |", "a/z.yml", "a:\n  - |\n    echo 'x #y'\n", "a/z.yml: line 2: a block scalar header"),
        ("yaml &x |", "a/z.yml", "run: &x |\n  echo 'x #y'\n", "a/z.yml: line 1: a block scalar header"),
        ("yaml >", "a/z.yml", "run: >\n  echo x\n", "a/z.yml: line 1: a block scalar header"),
        ("yaml a.b: |", "a/z.yml", "a.b: |\n  x\n", "a/z.yml: line 1: a block scalar header"),
        ("yaml `#` in ${…}", "a/z.yml", "on: push\nsteps:\n  - run: |\n      x=1\n      echo ${NAME:- #anon} done\n",
         f"a/z.yml: line 5: {TAINT}"),
        *[(f"yaml {label}", "a/z.yml", "on: push\nsteps:\n  - run: |\n" + "".join("      " + l for l in text.splitlines(True)),
           f"a/z.yml: line {n + 3}: {why}") for label, text, n, why in SUBS],
        ("yaml empty run", "a/z.yml", "run: |\n  # only\n", "a/z.yml: line 1: a run block left empty"),
        ("yaml open bracket", "a/z.yml", "a: [b,\n  c]\n", "a/z.yml: line 1: a flow collection"),
        ("python shared line", "a/z.py", 'x = 1; "s"\n', "a/z.py: line 1: a bare string shares its line"),
        ("python shared line, after", "a/z.py", 'y = 0\n"s"; x = 1\n', "a/z.py: line 2: a bare string shares its line"),
        ("python parse", "a/z.py", "def (\n", "a/z.py: does not parse"),
        *[(f"bat {label}", "a/z.bat", f"@echo off\n{text}\n", "a/z.bat: line 2: a batch comment")
          for label, text in (("rem", "rem x"), ("@REM", "@REM x"), ("rem after &", "echo a & rem x"), ("::", ":: x"),
                              ("rem alone", "Rem"), ("label", " @:x note"), ("%= =%", "echo a %= note =%"))],
    ]
    for label, path, text, why in cases:
        refused(label, {**files, path: text}, why)
    refused("a link on the list", files, "a/l.rs: mode 120000", links=[("a/l.rs", "x.rs")])
    for path in ("spec/catalogue/ru.tsv", "spec/catalogue/context-ru.tsv", "tools/check_faults.py", "tools/unlzexe.py",
                 "remake/komersant/tests/screens.tsv", "re/image.bin", "original/GAME.EXE"):
        refused(f"the private {path}", {**files, path: "x\n", "tools/public-files.txt": listing + path + "\n"},
                f"{path}: a private file")

    repo, other, made = plant(files), plant(files), []
    wt = tempfile.mkdtemp(prefix="export-selfcheck-wt-")
    try:
        os.rmdir(wt)
        subprocess.run(["git", "-C", repo, "worktree", "add", "-q", "--detach", wt], check=True)
        sub, other_sub = os.path.join(repo, "sub"), os.path.join(other, "sub")
        full, links = tempfile.mkdtemp(prefix="export-selfcheck-full-"), tempfile.mkdtemp(prefix="export-selfcheck-ln-")
        made += [full, links]
        for d in (sub, other_sub, os.path.join(wt, "sub"), os.path.join(repo, "case")):
            os.makedirs(d)
        with open(os.path.join(full, "keep"), "w") as f:
            f.write("x")
        os.symlink(repo, os.path.join(links, "repo"), target_is_directory=True)
        targets = [("the repository", repo), ("inside it", sub), ("a worktree", wt), ("inside a worktree", os.path.join(wt, "sub")),
                   ("another clone's empty folder", other_sub), ("a link to it", os.path.join(links, "repo", "new"))]
        if os.path.splitdrive(os.getcwd())[0] == os.path.splitdrive(sub)[0]:
            targets.append(("a relative path", os.path.relpath(os.path.join(sub, "new"))))
        if os.path.isdir(os.path.join(repo, "case").swapcase()):
            targets.append(("its empty folder in another case", os.path.join(repo, "case").swapcase()))
        for label, dest in targets + [("not empty", full)]:
            why = "not an empty folder" if dest == full else "is the git checkout"
            try:
                export(repo, "HEAD", dest)
                bad.append(f"target {label}: not refused")
            except Refused as e:
                if why not in str(e):
                    bad.append(f"target {label}: refused as {e}, want {why!r}")
        expect("the private files are untouched", sorted(os.listdir(sub)) + sorted(os.listdir(other_sub))
               + [open(os.path.join(full, "keep")).read()], ["x"])
    finally:
        for d in [repo, other, wt] + made:
            shutil.rmtree(d, ignore_errors=True)

    scratch = tempfile.mkdtemp(prefix="export-selfcheck-self-")
    bad_args = {"export.py": ([], ["x"]),
                "real48.py": ([], ["x"], ["1", "2", "zz"], ["--bytes", "zz"], ["10000", "0", "0"], ["--bytes", "84"])}
    try:
        for name, cases in bad_args.items():
            with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), name), encoding="utf-8") as src:
                text = src.read()
            usage = next((ast.literal_eval(n.value) for n in ast.parse(text).body if isinstance(n, ast.Assign)
                          and [getattr(t, "id", None) for t in n.targets] == ["USAGE"]), None)
            expect(f"{name} has a USAGE string", isinstance(usage, str), True)
            copy = os.path.join(scratch, name)
            with open(copy, "w", encoding="utf-8") as f:
                f.write(strip_python(text))
            for args in cases:
                ran = subprocess.run([sys.executable, "-I", copy] + args, capture_output=True, text=True)
                expect(f"the exported {name}, arguments {args}", (ran.returncode, ran.stdout, ran.stderr),
                       (2, "", f"{usage}\n"))
    finally:
        shutil.rmtree(scratch)

    if bad:
        raise AssertionError("export self-check failed:\n" + "\n".join(bad))
    print("export self-check ok")


def main(argv):
    if argv[1:] == ["--selfcheck"]:
        selfcheck()
        return 0
    if len(argv) not in (3, 4):
        print(USAGE, file=sys.stderr)
        return 2
    repo = argv[3] if len(argv) == 4 else "."
    try:
        full, entries = export(repo, argv[1], argv[2])
    except Refused as e:
        print(f"export: {e}", file=sys.stderr)
        return 1
    found = faults(repo, full, entries, argv[2])
    for f in found:
        print(f)
    if found:
        return 1
    print(f"export ok: {len(entries)} files from {full}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
