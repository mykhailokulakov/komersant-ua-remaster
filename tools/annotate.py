"""Annotated disassembly of one segment of the unpacked Komersant image.

usage: annotate.py SEGMENT_HEX > re/asm/SEG.asm
       annotate.py --selfcheck
       annotate.py --procs > re/procs.tsv   (procedure map and DailyEvents split points)
Reads re/image.bin, re/segments.tsv, re/symbols.tsv (relative to repo root). It does not read re/globals.tsv: a DS operand prints as raw `ds:XXXX`.
Inline Pascal string literals (referenced as `mov di,ofs / push cs / push di`)
are emitted as data, not decoded as instructions; so are the known data regions (DATA_FROM).
"""
import re, sys, pathlib, capstone

ROOT = pathlib.Path(__file__).resolve().parent.parent
IMAGE = (ROOT / 're/image.bin').read_bytes()
DS_BASE = 0x16290


def load_tsv(name):
    rows = []
    for line in (ROOT / 're' / name).read_text().splitlines():
        if line.strip() and not line.startswith('#'):
            rows.append(line.split('\t'))
    return rows


SEGMENTS = {int(r[0], 16): (int(r[1], 16), int(r[2], 16), r[3]) for r in load_tsv('segments.tsv')}
SYMBOLS = {r[0].lower(): r[1] for r in load_tsv('symbols.tsv')}


def pascal_string(addr):
    n = IMAGE[addr]
    return IMAGE[addr + 1:addr + 1 + n].decode('cp866', 'replace')


SET_ROUTINES = (0x0530, 0x055a, 0x0569, 0x05be, 0x05de, 0x05ff)  # System.Set* offsets in 1462 (re/symbols.tsv)


def is_set_call(at):
    """`lcall 1462:Set*` at linear address `at`."""
    b = IMAGE[at:at + 5]
    return len(b) == 5 and b[0] == 0x9a and b[3:5] == b'\x62\x14' and int.from_bytes(b[1:3], 'little') in SET_ROUTINES


def literal_sites(seg, start, end):
    """Inline literals referenced from code in this segment: {addr: [(site, is Set* operand)]}.
    The operand is a Set* argument when the call follows the push, or `mov ax,imm16 / push ax` (SetLoad's length) does."""
    found = {}
    for m in re.finditer(rb'\xbf(..)\x0e\x57', IMAGE[start:end + 1], re.S):
        addr = seg * 16 + int.from_bytes(m.group(1), 'little')
        if start <= addr <= end:
            site = start + m.start()
            is_set = is_set_call(site + 5) or (IMAGE[site + 5] == 0xb8 and IMAGE[site + 8] == 0x50 and is_set_call(site + 9))
            found.setdefault(addr, []).append((site, is_set))
    return found


def literal_ranges(seg, start, end):
    """{addr: (length, is a Pascal set)}; R12/R16: a literal any use of which is a System.Set* operand is a set, not text."""
    return {a: (IMAGE[a] + 1, any(s for _, s in sites)) for a, sites in literal_sites(seg, start, end).items()}


def unit_prefix(seg):
    """The unit prefix symbols.tsv uses for this segment (`Crt`, `System`, `U13F2`, ...), else segments.tsv's name."""
    for key, name in SYMBOLS.items():
        if key.startswith(f'{seg:04x}:') and '.' in name:
            return name.split('.')[0]
    return SEGMENTS.get(seg, (0, 0, f'SEG{seg:04X}'))[2]


def qualify(seg, name):
    """H1: prefix the unit only when the name has none."""
    return name if '.' in name else f'{unit_prefix(seg)}.{name}'


def proc_name(seg, linear):
    """A symbols.tsv name, or `proc_XXXX` for an unnamed routine, always with the unit prefix once."""
    return qualify(seg, SYMBOLS.get(f'{seg:04x}:{linear - seg * 16:04x}') or f'proc_{linear - seg * 16:04x}')


def far_name(seg, off):
    return proc_name(seg, seg * 16 + off)


def ds_note(off):
    addr = DS_BASE + off
    if addr < len(IMAGE) and 0 < IMAGE[addr] < 80:
        s = pascal_string(addr)
        if sum(c.isalpha() for c in s) >= max(2, len(s) // 2):
            return f'"{s}"'
    return None


def operand_note(ins):
    """DS note of an instruction's operand: `[0xNNNN]` is a variable; `mov di|si, imm` before `push ds` and `add di, imm` are string
    or table addresses. Any other immediate (ax, a compare, a call argument) is a number, not text."""
    m = re.search(r'\[0x([0-9a-f]+)\]', ins.op_str)
    if m:
        off = int(m.group(1), 16)
        return ds_note(off) or f'ds:{off:04x}'
    m = re.fullmatch(r'(di|si), 0x([0-9a-f]+)', ins.op_str)
    if m and int(m.group(2), 16) > 0x100 and (ins.mnemonic == 'add' and m.group(1) == 'di' or ins.mnemonic == 'mov' and IMAGE[ins.address + ins.size] == 0x1e):
        return ds_note(int(m.group(2), 16))
    return None


CODE_SEGS = (0x0000, 0x05d0, 0x0ab6, 0x0db6, 0x13f2)  # the segments regen.sh lists
DATA_FROM = {0x0ab6: 0x205b}  # F3: text-screen image to the segment's end, not code
ARM_PROC = (0x05d0, 0x19ce, 0x0ab59)  # F12: proc_19ce, linear address of its epilogue
SPLITS = (0x07ef5, 0x09740)  # arm starts in proc_19ce where DC5|DC6 and DC6|DC7 meet (listing lines 2078 and 4474; no jump crosses them)


def code_end(seg):
    start, end, _ = SEGMENTS[seg]
    return seg * 16 + DATA_FROM[seg] - 1 if seg in DATA_FROM else end


SIXTEEN_BIT = {'cwde': 'cbw', 'cdq': 'cwd'}  # capstone names the 16-bit 98 and 99 by their 32-bit forms (Hunt 13 F1)


def walk(seg, breaks=()):
    """A string literal that swallows a known procedure start is a false match and is dropped.
    Yield ('str', addr, len), ('zeros', addr, n), ('data', addr, n) or ('ins', ins) over a segment."""
    start, end, _ = SEGMENTS[seg]
    cend = code_end(seg)
    literals = {a: v for a, v in literal_ranges(seg, start, cend).items()
                if not any(a < b < a + v[0] for b in breaks)}
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_16)
    md.skipdata = True
    pc = start
    while pc <= cend:
        if pc in literals:
            n, is_set = literals[pc]
            yield 'set' if is_set else 'str', pc, n
            pc += n
            continue
        if IMAGE[pc] == 0 and IMAGE[pc:pc + 2] == b'\0\0':
            run = pc
            while run <= cend and IMAGE[run] == 0:
                run += 1
            yield 'zeros', pc, run - pc
            pc = run
            continue
        nxt = min([a for a in list(literals) + list(breaks) if a > pc] + [cend + 1])
        for ins in md.disasm(IMAGE[pc:nxt], pc):
            yield 'ins', ins
            pc = ins.address + ins.size
        pc = max(pc, nxt)
    if cend < end:
        yield 'data', cend + 1, end - cend


def is_prologue(ins):
    return IMAGE[ins.address:ins.address + 3] == b'\x55\x89\xe5'


def call_target(ins, seg):
    """(segment, linear address) of a near or far call, else None."""
    if ins.mnemonic == 'lcall' and len(ins.bytes) == 5:
        o, s = int.from_bytes(ins.bytes[1:3], 'little'), int.from_bytes(ins.bytes[3:5], 'little')
        return s, s * 16 + o
    if ins.mnemonic == 'call' and ins.op_str.startswith('0x'):
        return seg, int(ins.op_str, 16)


def find_procs():
    """{seg: {linear addr: {how found}}} from prologues and near and far call targets.
    Repeats with the found starts as breaks until the map stops changing."""
    known = {seg: () for seg in CODE_SEGS}
    while True:
        procs = {seg: {} for seg in CODE_SEGS}
        for seg in CODE_SEGS:
            for kind, *rest in walk(seg, known[seg]):
                if kind != 'ins':
                    continue
                ins = rest[0]
                if is_prologue(ins):
                    procs[seg].setdefault(ins.address, set()).add('prologue')
                t = call_target(ins, seg)
                if t and t[0] in procs and SEGMENTS[t[0]][0] <= t[1] <= code_end(t[0]):
                    procs[t[0]].setdefault(t[1], set()).add('near call' if t[0] == seg else 'far call')
        if {s: tuple(p) for s, p in procs.items()} == known:
            return procs
        known = {s: tuple(p) for s, p in procs.items()}


def arm_starts():
    """Linear addresses of the instructions after a jmp to proc_19ce's epilogue."""
    seg, off, epilogue = ARM_PROC
    lo = seg * 16 + off
    starts, after_exit = [], False
    for kind, *rest in walk(seg):
        if kind != 'ins' or rest[0].address < lo:
            continue
        ins = rest[0]
        if after_exit:
            starts.append(ins.address)
        after_exit = ins.mnemonic == 'jmp' and ins.op_str == hex(epilogue)
        if ins.address == epilogue:
            break
    return starts


def write_procs():
    procs, arms = find_procs(), arm_starts()
    assert all(s in arms for s in SPLITS), 'split point is not an arm start'
    print('# kind\tseg\toff\tlinear\tname\tfound by (derived by tools/annotate.py --procs)')
    for seg in CODE_SEGS:
        for a, how in sorted(procs[seg].items()):
            print(f'proc\t{seg:04x}\t{a - seg * 16:04x}\t{a:05x}\t{proc_name(seg, a)}\t{", ".join(sorted(how))}')
    for a in SPLITS:
        seg = ARM_PROC[0]
        print(f'split\t{seg:04x}\t{a - seg * 16:04x}\t{a:05x}\t{proc_name(seg, seg * 16 + ARM_PROC[1])}\tarm start')


def main(seg):
    start, end, unit = SEGMENTS[seg]
    procs = find_procs()[seg]
    arms = set(arm_starts()) if seg == ARM_PROC[0] else set()
    sets = {a for a, v in literal_ranges(seg, start, code_end(seg)).items() if v[1]}
    for kind, *rest in walk(seg, procs):
        if kind == 'str':
            pc = rest[0]
            print(f'{pc:05x}  str_{pc - seg * 16:04x}: db "{pascal_string(pc)}"')
        elif kind == 'set':
            pc = rest[0]
            print(f'{pc:05x}  set_{pc - seg * 16:04x}: db ' + ', '.join(f'0x{b:02x}' for b in IMAGE[pc:pc + rest[1]]))
        elif kind == 'zeros':
            print(f'{rest[0]:05x}  db 0 x {rest[1]}')
        elif kind == 'data':
            print(f'\n; ---------------- data, not code ({rest[1]} bytes)')
            for a in range(rest[0], rest[0] + rest[1], 16):
                print(f'{a:05x}  db ' + ', '.join(f'0x{b:02x}' for b in IMAGE[a:min(a + 16, rest[0] + rest[1])]))
        else:
            ins = rest[0]
            if ins.address in procs:
                print(f'\n; ---------------- {proc_name(seg, ins.address)}')
            if ins.address in arms:
                print(f'; ---- arm start{"  (split point)" if ins.address in SPLITS else ""}')
            text = f'{SIXTEEN_BIT.get(ins.mnemonic, ins.mnemonic)} {ins.op_str}'
            note = None
            t = call_target(ins, seg)
            if t and ins.mnemonic == 'lcall':
                text = f'lcall {far_name(t[0], t[1] - t[0] * 16)}'
            elif t:
                text = f'call {proc_name(seg, t[1])}'
            elif ins.bytes[:1] == b'\xbf' and IMAGE[ins.address + 3:ins.address + 5] == b'\x0e\x57':
                addr = seg * 16 + int.from_bytes(ins.bytes[1:3], 'little')
                note = f'set_{addr - seg * 16:04x}' if addr in sets else f'"{pascal_string(addr)}"'
            else:
                note = operand_note(ins)
            print(f'{ins.address:05x}  {text}' + (f'    ; {note}' if note else ''))


def selfcheck():
    """05D0:0CF7 is a set (the catalogue's example: one site reads it as an empty string, another passes it to System.SetIn)."""
    addr = 0x05d0 * 16 + 0x0cf7
    walked = [(k, r[0]) for k, *r in walk(0x05d0) if k in ('set', 'str')]
    assert ('set', addr) in walked and ('str', addr) not in walked, 'Set* operand listed as text'
    assert proc_name(0x13f2, 0x13f2b) == 'U13F2.Intr' and far_name(0x1400, 0x0001) == 'Crt.proc_0001', 'doubled or wrong prefix'
    assert qualify(0x0db6, 'ComputeScore') == 'U0DB6.ComputeScore' and qualify(0x0db6, 'U0DB6.ComputeScore') == 'U0DB6.ComputeScore', 'prefix rule'
    for addr in (0x00211, 0x10187):  # a frame size (mov ax, 0x208) and a tone (mov ax, 0x190) are numbers
        ins = next(capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_16).disasm(IMAGE[addr:addr + 8], addr))
        assert ins.mnemonic == 'mov' and operand_note(ins) is None, f'numeric immediate at {addr:05x} carries a string note'
    print('annotate self-check ok: 05D0:0CF7 is set_0cf7')


if __name__ == '__main__':
    if sys.argv[1] == '--selfcheck':
        selfcheck()
    elif sys.argv[1] == '--procs':
        write_procs()
    else:
        main(int(sys.argv[1], 16))
