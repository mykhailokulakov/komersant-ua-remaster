"""Disassemble a 16-bit range of the unpacked image: disasm.py IMAGE START END [--data FIRST-END ...] [--entries SYMBOLS SEG]

--data FIRST-END   (hex, linear, END excluded) a table inside the code; printed as db rows, decoding resumes after it.
--entries SYMBOLS SEG   every `SEG:OFFSET` row of the symbols file is a start of decoding.
Decoding is recursive descent from the entries, so data between routines is never decoded as code. The run fails (exit 1, nothing
printed) when a path reaches an undecodable byte or declared data, overlaps another instruction, or a near jump or call inside the
range lands on a byte that is not a listed instruction (Hunt 13 F1).
disasm.py --selfcheck [IMAGE]   asserts a known instruction at a known address.
"""
import sys, capstone

# GetTime's AH=2Ch call in the Turbo Pascal runtime (DR-1 F11)
KNOWN = (0x154f6, 'b42c', 'mov ah, 0x2c')
NEAR_BRANCH = {'call', 'jmp', 'loop', 'jcxz'} | {f'j{c}' for c in 'o no b ae e ne be a s ns p np l ge le g'.split()} - {'jno'}
SIXTEEN_BIT = {'cwde': 'cbw', 'cdq': 'cwd'}  # capstone names the 16-bit 98 and 99 by their 32-bit forms


def mnemonic(ins):
    return SIXTEEN_BIT.get(ins.mnemonic, ins.mnemonic)


STOPS = {'ret', 'retf', 'iret', 'jmp', 'hlt'}


def disasm(img, start, end, data=(), entries=()):
    """Recursive descent from `entries` (and `start`): follows jumps and calls, stops at ret/jmp. Bytes that no path reaches, and
    the declared `data` ranges, print as db rows. A path that runs into data, off the range or into the middle of another
    instruction, or an undecodable byte, fails the run."""
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_16)
    insns, owner, targets, work = {}, {}, set(), [start] + [e for e in entries if start <= e < end]
    in_data = lambda a: any(r[0] <= a < r[1] for r in data)
    while work:
        pc = work.pop()
        while start <= pc < end and pc not in insns:
            ins = next(md.disasm(img[pc:min(pc + 15, end)], pc), None)
            if ins is None or in_data(pc) or any(a in owner for a in range(pc, pc + ins.size)):
                sys.exit(f'disasm: cannot decode or overlaps at {pc:05x} ({img[pc:pc + 4].hex()})')
            insns[pc] = ins
            owner.update({a: pc for a in range(pc, pc + ins.size)})
            if ins.mnemonic in NEAR_BRANCH and ins.op_str.startswith('0x') and ins.bytes[0] != 0xff:
                targets.add(int(ins.op_str, 16))
                work.append(int(ins.op_str, 16))
            pc += ins.size
            if ins.mnemonic in STOPS:
                break
    mid = sorted(t for t in targets if start <= t < end and t not in insns)
    if mid:
        sys.exit('disasm: branch targets that are not an instruction start: ' + ' '.join(f'{t:05x}' for t in mid))
    rows, pc = [], start
    while pc < end:
        if pc in insns:
            ins = insns[pc]
            rows.append(f'{pc:05x}  {ins.bytes.hex():<14} {mnemonic(ins)} {ins.op_str}')
            pc += ins.size
            continue
        n = 1
        while pc + n < end and pc + n not in insns and n < 6 and pc + n not in owner:
            n += 1
        rows.append(f'{pc:05x}  {img[pc:pc + n].hex():<14} db ' + ', '.join(f'0x{b:02x}' for b in img[pc:pc + n]))
        pc += n
    return rows


def selfcheck(img, known=KNOWN):
    addr, raw, text = known
    ins = next(capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_16).disasm(img[addr:addr + 4], addr))
    got = f'{ins.address:05x}  {ins.bytes.hex():<14} {mnemonic(ins)} {ins.op_str}'
    want = f'{addr:05x}  {raw:<14} {text}'
    assert got == want, f'disasm self-check failed: got {got!r}, want {want!r}'
    print('disasm self-check ok:', got)


def parse_args(argv):
    img, start, end = open(argv[0], 'rb').read(), int(argv[1], 16), int(argv[2], 16)
    data, entries, i = [], [], 3
    while i < len(argv):
        if argv[i] == '--data':
            data.append(tuple(int(x, 16) for x in argv[i + 1].split('-')))
            i += 2
        elif argv[i] == '--entries':
            sym, seg = argv[i + 1], argv[i + 2]
            for line in open(sym, encoding='utf-8'):
                a = line.split('\t')[0]
                if a.startswith(seg + ':'):
                    entries.append(int(seg, 16) * 16 + int(a[5:], 16))
            i += 3
        else:
            sys.exit(f'disasm: unknown argument {argv[i]}')
    return img, start, end, data, entries


if __name__ == '__main__':
    if sys.argv[1] == '--selfcheck':
        selfcheck(open(sys.argv[2] if len(sys.argv) > 2 else 're/image.bin', 'rb').read())
    else:
        print('\n'.join(disasm(*parse_args(sys.argv[1:]))))
