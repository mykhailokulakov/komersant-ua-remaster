"""Runs the original SYSTEM Str and Val routines (StrReal 1462:13B8, ValReal 1462:141B, ValLong 1462:1387, with the cores
0FF5..12EE, 1178.. and 0F5D..) in the interpreter of rtl_emu.py and writes str_val_vectors.txt, the expected values of tests/real48_text.rs.

usage: .venv/bin/python -I remake/domain/tests/gen/str_val_emu.py > remake/domain/tests/str_val_vectors.txt   (after tools/regen.sh)
         .venv/bin/python -I remake/domain/tests/gen/str_val_emu.py --check    (the extended loop must reproduce rtl_vectors.txt)
rtl_emu.py is not edited: its `run` loop is re-compiled from its own source with three additions (the overflow flag, the
signed jumps, and a hook for the instructions the Real48 routines never use). Values are executed from the listing, not
recorded on the stand (KOM-95).
"""
import importlib.util
import inspect
import io
import math
import os
import random
import sys
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location('rtl_emu', os.path.join(HERE, 'rtl_emu.py'))
E = importlib.util.module_from_spec(spec)
with redirect_stdout(io.StringIO()):  # rtl_emu has no __main__ guard: importing it runs and prints its own vectors
    spec.loader.exec_module(E)
x86, M16 = E.x86, E.M16

SIGNED = {'jl', 'jle', 'jg', 'jge'}
FLAG_SETTERS = {'cmp', 'sub', 'sbb', 'add', 'adc', 'or', 'test', 'and', 'xor'}
for name, reg in (('ds', x86.X86_REG_DS), ('es', x86.X86_REG_ES), ('ss', x86.X86_REG_SS)):
    E.R16[reg] = name


def signed(v, bits):
    return v - (1 << bits) if v >> (bits - 1) & 1 else v


def cond(name):
    def f(c):
        assert c.prev in FLAG_SETTERS, f'{name} after {c.prev}: the overflow flag is not tracked'
        lt = c.sf != c.of
        return {'jl': lt, 'jle': c.zf or lt, 'jg': not (c.zf or lt), 'jge': not lt}[name]
    return f


E.COND.update({n: cond(n) for n in SIGNED})


def extra(cpu, i, nxt):
    """The instructions of the Str/Val routines that RL1's loop lacks. ES, DS and SS are one array (every buffer is on the stack)."""
    mn, ops, r = i.mnemonic, i.operands, cpu.r
    rep = mn.startswith('rep ')
    base = mn[4:] if rep else mn
    if base in ('stosb', 'stosw', 'movsb'):
        n = r['c'] if rep else 1
        for _ in range(n):
            if base == 'movsb':
                cpu.stack[r['di']] = cpu.stack[r['si']]
                r['si'] = (r['si'] + 1) & M16
                step = 1
            else:
                step = 1 if base == 'stosb' else 2
                cpu.stack[r['di']:r['di'] + step] = (r['a'] & (0xFF if step == 1 else M16)).to_bytes(step, 'little')
            r['di'] = (r['di'] + step) & M16
        if rep:
            r['c'] = 0
    elif mn == 'cld':
        pass
    elif mn == 'lea':
        cpu.put(ops[0], cpu.ea(ops[1])[0])
    elif mn == 'les':
        addr, _ = cpu.ea(ops[1])
        r[E.R16[ops[0].reg]] = int.from_bytes(cpu.stack[addr:addr + 2], 'little')
        r['es'] = int.from_bytes(cpu.stack[addr + 2:addr + 4], 'little')
    elif mn == 'jcxz':
        if r['c'] == 0:
            cpu.pc = ops[0].imm
    elif mn == 'imul' and ops[0].size == 1:
        r['a'] = (signed(r['a'] & 0xFF, 8) * signed(cpu.get(ops[0]), 8)) & M16
    elif mn == 'idiv' and ops[0].size == 1:
        num, den = signed(r['a'], 16), signed(cpu.get(ops[0]), 8)
        q = abs(num) // abs(den) * (1 if (num < 0) == (den < 0) else -1)
        r['a'] = (q & 0xFF) | ((num - q * den) & 0xFF) << 8
    else:
        return False
    return True


src = inspect.getsource(E.run)
for old, new in (
    ("        cpu.pc = nxt\n", "        cpu.pc = nxt\n        cpu.prev, cpu.last = getattr(cpu, 'last', None), mn\n"),
    ("            cpu.szf(t, bits)\n            if mn != 'cmp':",
     "            cpu.szf(t, bits)\n            cpu.of = bool(((x ^ y) & (x ^ t) if mn in ('sub', 'sbb', 'cmp') else ~(x ^ y) & (x ^ t)) >> (bits - 1) & 1)\n"
     "            if mn != 'cmp':"),
    ("            cpu.cf = False\n            cpu.szf(t, bits)", "            cpu.cf = cpu.of = False\n            cpu.szf(t, bits)"),
    ("        else:\n            raise SystemExit(f'emulator: unhandled", "        elif extra(cpu, i, nxt):\n            pass\n        else:\n            raise SystemExit(f'emulator: unhandled"),
    ("limit=20000", "limit=200000"),
):
    assert src.count(old) == 1, old
    src = src.replace(old, new)
ns = dict(vars(E), extra=extra)
exec(src, ns)
E.run = ns['run']  # rtl_emu.call() looks `run` up in its own module


def frame(words):
    cpu = E.Cpu()
    cpu.of = False
    cpu.r.update(ds=0, es=0, ss=0)
    cpu.r['sp'] = 0xE000
    for k, w in enumerate(words):  # [bp+4] upward; the loop's own push supplies the return address
        cpu.stack[0xE000 + 2 * k:0xE002 + 2 * k] = (w & M16).to_bytes(2, 'little')
    return cpu


def word(b, k):
    return int.from_bytes(b[2 * k:2 * k + 2], 'little')


def str_real(x, width, dec, maxlen):
    cpu = frame([0, maxlen, 0xC000, 0, dec, width, word(x, 0), word(x, 1), word(x, 2)])
    end = E.run(cpu, 0x13B8, stop_at=(0xD1,))
    if end == 0xD1:
        return f'E{E.ERR[cpu.r["a"]]}'
    n = cpu.stack[0xC000]
    return bytes(cpu.stack[0xC001:0xC001 + n]).hex()


def val_real(s):
    cpu = frame([0, 0xC100, 0, 0xC200, 0])
    cpu.stack[0xC200] = len(s)
    cpu.stack[0xC201:0xC201 + len(s)] = s
    end = E.run(cpu, 0x141B, stop_at=(0xD1,))
    if end == 0xD1:
        return f'E{E.ERR[cpu.r["a"]]}'
    return f'{E.out(cpu)} {int.from_bytes(cpu.stack[0xC100:0xC102], "little")}'


def val_long(s):
    cpu = frame([0, 0xC100, 0, 0xC200, 0])
    cpu.stack[0xC200] = len(s)
    cpu.stack[0xC201:0xC201 + len(s)] = s
    end = E.run(cpu, 0x1387, stop_at=(0xD1,))
    if end == 0xD1:
        return f'E{E.ERR[cpu.r["a"]]}'
    v = cpu.r['d'] << 16 | cpu.r['a']
    return f'{v - (1 << 32) if v >> 31 else v} {int.from_bytes(cpu.stack[0xC100:0xC102], "little")}'


def real(f):
    if f == 0:
        return bytes(6)
    m, e = math.frexp(abs(f))  # 0.5 <= m < 1
    frac = round((m * 2 - 1) * 2 ** 39)
    e += 0x80
    if frac == 2 ** 39:
        frac, e = 0, e + 1
    return bytes([e]) + (frac | (2 ** 39 if f < 0 else 0)).to_bytes(5, 'little')


def neighbours(b):
    v = int.from_bytes(b[1:], 'little')
    return [b, bytes([b[0]]) + ((v + 1) & (2 ** 40 - 1)).to_bytes(5, 'little'), bytes([b[0]]) + (v - 1).to_bytes(5, 'little')]


def sv(x, w, d, m=255):
    return f'strreal {x.hex()} {w} {d} {m} {str_real(x, w, d, m)}'


def vv(s):
    return f'valreal {s.hex() or "-"} {val_real(s)}'


def vl(s):
    return f'vallong {s.hex() or "-"} {val_long(s)}'


def long_strings(rng):
    """ValLong, as ReadInt (0DB6:0061) reads a loan term: signs, spaces, `$` hex, the Longint limits, words past 16 bits."""
    fixed = ['', ' ', '  ', '+', '-', '0', '7', ' 7', '7 ', '11', '12', '-1', '65537', '-65535', '65536', '32768', '2147483647',
             '2147483648', '-2147483647', '-2147483648', '$B', '$b', '$', '-$1', '$7FFFFFFF', '$80000000', '$FFFFFFFF', '$100000000',
             '$G', '1.5', '1e2', 'abc', '1 2', '+-1', '\t1', '1' * 255]
    yield from (s.encode() for s in fixed)
    for _ in range(300):
        yield bytes(rng.choice(b'0123456789$abcdefABCDEF+- .') for _ in range(rng.randrange(0, 12)))


def strings(rng):
    fixed = ['', ' ', '  ', '+', '-', ' +', '.', '-.', '.5', '5.', '1.', '.e5', '1e', '1e+', '1e-', '1E5', '1e5', '1e64', '1e-64',
             '1e63', '1e-63', '1e40', '1e-40', '1e39', '1e-39', '1e38', '1e-38', '1e100', '1e99999', '1e-99999', '12x', '1 2', '1 ',
             '1,5', '0', '00', '-0', '+0', '0.0', '-0.0', '1', '100', '-5', '1.0E29', '9.99999999999859E26', '1.7E37', '1.7E38',
             '1.7E39', '123456789012345678901234567890', '0.000000000000000000000000000000000000001', '1' * 40, '9' * 38,
             '9' * 39, '\t1', '1\t', '--1', '+-1', '1-', '1..2', '1.2.3', 'e5', 'E', '0x10', '1_0', '1e5.5', '1e 5', ' 1', '  12', '1e$10', '1e$', '1e-$3F', '2e38', '1' * 255]
    yield from (s.encode('cp1251') for s in fixed)
    alpha = b'0123456789012345678901234567890123456789..eE+- xX'
    for _ in range(700):
        yield bytes(rng.choice(alpha) for _ in range(rng.randrange(0, 14)))
    for _ in range(700):
        s = rng.choice(['', '-', '+', ' ']) + ''.join(rng.choice('0123456789') for _ in range(rng.randrange(0, 20)))
        if rng.random() < 0.6:
            s += '.' + ''.join(rng.choice('0123456789') for _ in range(rng.randrange(0, 20)))
        if rng.random() < 0.5:
            s += rng.choice('eE') + rng.choice(['', '+', '-']) + str(rng.randrange(0, 80))
        if rng.random() < 0.15:
            s += rng.choice('x .e-')
        yield s.encode()


def main():
    rng = random.Random(97)
    print('# strreal x width decimals maxlen text | valreal string value code; x and value: 6 bytes in memory order, string and text:'
          ' hex (`-` empty); Exxx = runtime error; code = the Pascal Val code | vallong string value code. Executed from 1462:13B8, 141B'
          ' and 1387 (str_val_emu.py)')
    game = [(6, 0), (6, 3), (17, -1), (1, 2), (2, 1), (2, 0), (0, 1), (4, 0), (5, 0), (1, 3), (0, 0), (1, 0), (3, 1)]
    named = [43375, 1.0, 1000.0, 8.0, 4.0, -9001.29, 0.0, 1e-5, 15, 9, 7, 0.5, 9.995, 99999.5, 0.0004, 999999, 1e6, 999999.5, 1e9, 1e12, 1e15,
             -1e15, 1e29, 1.7e37, 1.7e38, 2.5, -2.5, 0.05, 123456.789, 1 / 3, 1e-30]
    for f in named:
        for b in neighbours(real(f)) if f in (1e6, 1e9, 1e12, 1e15, 999999) else [real(f)]:
            for w, d in game:
                print(sv(b, w, d))
    for e in (0x01, 0x02, 0x80, 0x81, 0xFE, 0xFF):  # extreme exponents and signed zero
        for sgn in (0, 0x80):
            print(sv(bytes([e, 0, 0, 0, 0, sgn]), 6, 0), sv(bytes([e, 0x55, 0x55, 0x55, 0x55, 0x55 | sgn]), 17, -1), sep='\n')
    print(sv(bytes([0, 1, 2, 3, 4, 0x80]), 6, 2))
    for d in range(-13, 14):
        for w in (0, 1, 6, 17, 20):
            for f in (43375, -9001.29, 0.0, 9.9999999999999):
                print(sv(real(f), w, d))
    for m in (1, 3, 5, 6, 7, 20):
        print(sv(real(43375), 6, 0, m), sv(real(-9001.29), 17, -1, m), sep='\n')
    for _ in range(1500):
        e = rng.randrange(0x60, 0xA8) if rng.random() < 0.7 else rng.randrange(0, 256)
        x = bytes([e]) + rng.getrandbits(40).to_bytes(5, 'little')
        print(sv(x, rng.randrange(0, 21), rng.randrange(-13, 14), rng.choice([255, 255, 80, 10, 5])))
    for s in strings(rng):
        print(vv(s))
    for s in long_strings(rng):
        print(vl(s))


def check():
    """The extended loop must give the lines of rtl_vectors.txt again."""
    buf = io.StringIO()
    with redirect_stdout(buf):
        E.game()
        E.main()
    want = open(os.path.join(HERE, '..', 'rtl_vectors.txt')).read()
    assert buf.getvalue() == want, 'the extended loop changed an RL1 vector'
    print(f'ok: {want.count(chr(10))} lines identical', file=sys.stderr)


if __name__ == '__main__':
    check() if '--check' in sys.argv else main()
