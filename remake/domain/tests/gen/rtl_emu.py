"""Runs the original SYSTEM Real48 routines (1462:068A..09CB, 0B66..0BEA) on random and edge operands in a small
16-bit x86 interpreter and writes rtl_vectors.txt, the expected values of tests/real48.rs.

usage: .venv/bin/python -I remake/domain/tests/gen/rtl_emu.py > remake/domain/tests/rtl_vectors.txt   (after tools/regen.sh)
The interpreter handles only the instructions of these routines; an unknown one aborts. The values are what the
original code computes (executed, not modelled), but no stand run records them (KOM-93 design note, answer 3).
"""
import random
import sys

import capstone as cs
from capstone import x86

IMG = open('re/image.bin', 'rb').read()
BASE = 0x14620
MD = cs.Cs(cs.CS_ARCH_X86, cs.CS_MODE_16)
MD.detail = True
M16 = 0xFFFF
R16 = {x86.X86_REG_AX: 'a', x86.X86_REG_BX: 'b', x86.X86_REG_CX: 'c', x86.X86_REG_DX: 'd',
       x86.X86_REG_SI: 'si', x86.X86_REG_DI: 'di', x86.X86_REG_BP: 'bp', x86.X86_REG_SP: 'sp'}
R8 = {x86.X86_REG_AL: ('a', 0), x86.X86_REG_AH: ('a', 8), x86.X86_REG_BL: ('b', 0), x86.X86_REG_BH: ('b', 8),
      x86.X86_REG_CL: ('c', 0), x86.X86_REG_CH: ('c', 8), x86.X86_REG_DL: ('d', 0), x86.X86_REG_DH: ('d', 8)}
CACHE = {}


class Stop(Exception):
    pass


class Cpu:
    def __init__(self):
        self.r = dict(a=0, b=0, c=0, d=0, si=0, di=0, bp=0, sp=0xF000)
        self.cf = self.zf = self.sf = False
        self.stack = bytearray(0x10000)
        self.pc = 0

    def get(self, op):
        if op.type == x86.X86_OP_IMM:
            return op.imm & (M16 if op.size == 2 else 0xFF)
        if op.type == x86.X86_OP_REG:
            if op.reg in R16:
                return self.r[R16[op.reg]]
            k, sh = R8[op.reg]
            return (self.r[k] >> sh) & 0xFF
        addr, seg = self.ea(op)
        n = op.size
        buf = IMG[BASE + addr:BASE + addr + n] if seg == 'cs' else self.stack[addr:addr + n]
        return int.from_bytes(buf, 'little')

    def put(self, op, v):
        if op.type == x86.X86_OP_REG:
            if op.reg in R16:
                self.r[R16[op.reg]] = v & M16
            else:
                k, sh = R8[op.reg]
                self.r[k] = (self.r[k] & ~(0xFF << sh) & M16) | ((v & 0xFF) << sh)
            return
        addr, seg = self.ea(op)
        assert seg == 'ss'
        self.stack[addr:addr + op.size] = (v & ((1 << (8 * op.size)) - 1)).to_bytes(op.size, 'little')

    def ea(self, op):
        m = op.mem
        a = m.disp
        if m.base:
            a += self.r[R16[m.base]]
        if m.index:
            a += self.r[R16[m.index]]
        return a & M16, ('cs' if m.segment == x86.X86_REG_CS else 'ss')

    def push(self, v):
        self.r['sp'] = (self.r['sp'] - 2) & M16
        self.stack[self.r['sp']:self.r['sp'] + 2] = v.to_bytes(2, 'little')

    def pop(self):
        v = int.from_bytes(self.stack[self.r['sp']:self.r['sp'] + 2], 'little')
        self.r['sp'] = (self.r['sp'] + 2) & M16
        return v

    def flags(self):
        return int(self.cf) | int(self.zf) << 6 | int(self.sf) << 7

    def setf(self, v):
        self.cf, self.zf, self.sf = bool(v & 1), bool(v & 0x40), bool(v & 0x80)

    def szf(self, v, bits):
        self.zf = v & ((1 << bits) - 1) == 0
        self.sf = bool(v >> (bits - 1) & 1)


def decode(pc):
    if pc not in CACHE:
        CACHE[pc] = next(MD.disasm(IMG[BASE + pc:BASE + pc + 16], pc))
    return CACHE[pc]


def run(cpu, pc, stop_at=(), limit=20000):
    cpu.push(0xFFFF)  # a retf at the entry stops the run
    cpu.pc = pc
    depth = 0
    for _ in range(limit):
        if cpu.pc in stop_at:
            return cpu.pc
        i = decode(cpu.pc)
        nxt = i.address + i.size
        mn, ops = i.mnemonic, i.operands
        bits = 8 * ops[0].size if ops else 16
        mask = (1 << bits) - 1
        cpu.pc = nxt
        if mn in ('add', 'adc', 'sub', 'sbb', 'cmp'):
            x, y = cpu.get(ops[0]), cpu.get(ops[1])
            c = int(cpu.cf) if mn in ('adc', 'sbb') else 0
            if mn in ('add', 'adc'):
                t = x + y + c
                cpu.cf = t > mask
            else:
                t = x - y - c
                cpu.cf = t < 0
            cpu.szf(t, bits)
            if mn != 'cmp':
                cpu.put(ops[0], t)
        elif mn in ('and', 'or', 'xor', 'test'):
            x, y = cpu.get(ops[0]), cpu.get(ops[1])
            t = {'and': x & y, 'test': x & y, 'or': x | y, 'xor': x ^ y}[mn]
            cpu.cf = False
            cpu.szf(t, bits)
            if mn != 'test':
                cpu.put(ops[0], t)
        elif mn == 'mov':
            cpu.put(ops[0], cpu.get(ops[1]))
        elif mn == 'xchg':
            x, y = cpu.get(ops[0]), cpu.get(ops[1])
            cpu.put(ops[0], y)
            cpu.put(ops[1], x)
        elif mn == 'not':
            cpu.put(ops[0], ~cpu.get(ops[0]))
        elif mn == 'neg':
            x = cpu.get(ops[0])
            cpu.cf = x != 0
            cpu.put(ops[0], -x)
            cpu.szf(-x, bits)
        elif mn in ('inc', 'dec'):
            t = cpu.get(ops[0]) + (1 if mn == 'inc' else -1)
            cpu.szf(t, bits)
            cpu.put(ops[0], t)
        elif mn in ('shl', 'shr', 'rcl', 'rcr'):
            n = cpu.get(ops[1]) if len(ops) > 1 else 1
            x = cpu.get(ops[0])
            for _ in range(n):
                if mn == 'shl':
                    cpu.cf, x = bool(x >> (bits - 1) & 1), (x << 1) & mask
                elif mn == 'shr':
                    cpu.cf, x = bool(x & 1), x >> 1
                elif mn == 'rcl':
                    cpu.cf, x = bool(x >> (bits - 1) & 1), ((x << 1) | int(cpu.cf)) & mask
                else:
                    cpu.cf, x = bool(x & 1), (x >> 1) | (int(cpu.cf) << (bits - 1))
            if mn in ('shl', 'shr'):
                cpu.szf(x, bits)
            cpu.put(ops[0], x)
        elif mn == 'mul':
            if ops[0].size == 1:
                t = (cpu.r['a'] & 0xFF) * cpu.get(ops[0])
                cpu.r['a'] = t
            else:
                t = cpu.r['a'] * cpu.get(ops[0])
                cpu.r['a'], cpu.r['d'] = t & M16, t >> 16
        elif mn in ('cbw', 'cwde'):
            al = cpu.r['a'] & 0xFF
            cpu.r['a'] = (al | 0xFF00) if al & 0x80 else al
        elif mn in ('cwd', 'cdq'):
            cpu.r['d'] = M16 if cpu.r['a'] & 0x8000 else 0
        elif mn == 'push':
            cpu.push(cpu.get(ops[0]))
        elif mn == 'pop':
            cpu.put(ops[0], cpu.pop())
        elif mn == 'pushf':
            cpu.push(cpu.flags())
        elif mn == 'popf':
            cpu.setf(cpu.pop())
        elif mn == 'stc':
            cpu.cf = True
        elif mn == 'clc':
            cpu.cf = False
        elif mn == 'cmc':
            cpu.cf = not cpu.cf
        elif mn == 'nop':
            pass
        elif mn == 'call':
            cpu.push(nxt)
            cpu.pc = ops[0].imm
            depth += 1
        elif mn == 'ret':
            cpu.pc = cpu.pop()
        elif mn == 'retf':
            return 'retf'
        elif mn == 'jmp':
            cpu.pc = ops[0].imm
        elif mn == 'loop':
            cpu.r['c'] = (cpu.r['c'] - 1) & M16
            if cpu.r['c']:
                cpu.pc = ops[0].imm
        elif mn in COND:
            if COND[mn](cpu):
                cpu.pc = ops[0].imm
        else:
            raise SystemExit(f'emulator: unhandled {i.address:04x} {mn} {i.op_str}')
    raise SystemExit('emulator: step limit')


COND = {'je': lambda c: c.zf, 'jne': lambda c: not c.zf, 'jb': lambda c: c.cf, 'jae': lambda c: not c.cf,
        'jbe': lambda c: c.cf or c.zf, 'ja': lambda c: not (c.cf or c.zf), 'js': lambda c: c.sf,
        'jns': lambda c: not c.sf}
ERR = {0xCD: 205, 0xCF: 207, 0xC8: 200}


def regs_from(cpu, b, second=None):
    cpu.r['a'], cpu.r['b'], cpu.r['d'] = (int.from_bytes(b[i:i + 2], 'little') for i in (0, 2, 4))
    if second is not None:
        cpu.r['c'], cpu.r['si'], cpu.r['di'] = (int.from_bytes(second[i:i + 2], 'little') for i in (0, 2, 4))


def out(cpu):
    return (cpu.r['a'].to_bytes(2, 'little') + cpu.r['b'].to_bytes(2, 'little') + cpu.r['d'].to_bytes(2, 'little')).hex()


def call(entry, a=None, b=None, dxax=None):
    cpu = Cpu()
    if a is not None:
        regs_from(cpu, a, b)
    if dxax is not None:
        cpu.r['a'], cpu.r['d'] = dxax & M16, dxax >> 16 & M16
    end = run(cpu, entry, stop_at=(0xD1,))
    if end == 0xD1:
        return f'E{ERR[cpu.r["a"]]}'
    return cpu, end


def vec(op, a, b=None):
    ent = {'add': 0x992, 'sub': 0x998, 'mul': 0x9A4, 'div': 0x9AA, 'sqr': 0x99E, 'cmp': 0x9B4, 'ln': 0xB66}[op]
    r = call(ent, a, b)
    if isinstance(r, str):
        res = r
    elif op == 'cmp':
        res = 'lt' if r[0].cf else 'eq' if r[0].zf else 'gt'
    else:
        res = out(r[0])
    return f'{op} {a.hex()} {b.hex() if b else "-"} {res}'


def rand_real(rng):
    k = rng.random()
    e = rng.choice([0, 1, 0x7F, 0x80, 0x81, 0x82, 0xA0, 0xFE, 0xFF]) if k < 0.3 else rng.randrange(0x60, 0xA0)
    m = rng.getrandbits(40)
    if rng.random() < 0.25:
        m &= rng.choice([0xFF00000000, 0xFFFF000000, 0xFFFFFF0000])  # short mantissas take the multiply fast path
    return bytes([e]) + m.to_bytes(5, 'little')


def main():
    rng = random.Random(93)
    print('# op a b result; hex of the 6 bytes in memory order; `-` no operand; Exxx = runtime error (rtl.md)')
    pairs = [(rand_real(rng), rand_real(rng)) for _ in range(300)]
    one = bytes.fromhex('810000000000')
    pairs += [(one, one), (bytes(6), one), (one, bytes(6)), (bytes(6), bytes(6)), (bytes.fromhex('840000000020'),) * 2,
              (bytes.fromhex('ffffffffff7f'),) * 2, (bytes.fromhex('010000000000'), bytes.fromhex('010000000000'))]
    for a, b in pairs:
        for op in ('add', 'sub', 'mul', 'div', 'cmp'):
            print(vec(op, a, b))
    for a, _ in pairs[:150]:
        print(vec('sqr', a))
    for k in range(100):  # Ln: positive operands in a useful range, then the edge cases
        e = rng.randrange(0x70, 0x95)
        print(vec('ln', bytes([e]) + rng.getrandbits(39).to_bytes(5, 'little')))
    for h in ('000000000000', '810000000000', '810000000080', '820000000000', '800000000000', '010000000000', 'ff0000000000'):
        print(vec('ln', bytes.fromhex(h)))
    for n in [0, 1, -1, 2, 255, 256, 65535, 65536, 2**31 - 1, -2**31, 12345678, -99999] + [rng.randrange(-2**31, 2**31) for _ in range(60)]:
        cpu_res = call(0x9B8, dxax=n & 0xFFFFFFFF)
        print(f'long {n} - {out(cpu_res[0])}')
    for a, _ in pairs[:200] + [(bytes.fromhex(h), None) for h in ('80000000 0000'.replace(' ', ''), '800000000000', '810000000000', '810000000080', '800000000080', '820000000040', '9e0000000000', '9f0000000000', 'a00000000000', '9f00000000 80'.replace(' ', ''), 'a0ffffffff7f', '9effffff ff7f'.replace(' ', ''))]:
        for op, ent in (('round', 0x9C4), ('trunc', 0x9BC)):
            r = call(ent, a)
            if isinstance(r, str):
                print(f'{op} {a.hex()} - {r}')
            else:
                v = r[0].r['d'] << 16 | r[0].r['a']
                print(f'{op} {a.hex()} - {v - (1 << 32) if v >> 31 else v}')


def step(entry, a, b=None):
    r = call(entry, a, b)
    return None if isinstance(r, str) else bytes.fromhex(out(r[0]))


def long_real(n):
    return bytes.fromhex(out(call(0x9B8, dxax=n & 0xFFFFFFFF)[0]))


def game():
    """Game-start BC (spec/bank.md 20) and Random(n)+k, chained through the original routines."""
    three = bytes.fromhex('820000000040')
    for r in ('7f2a4c1d8e55', '7e0000000000', '7fffffffff7f', '80123456780a'):
        r = bytes.fromhex(r)
        x = step(0x992, step(0x9A4, r, long_real(50000)), long_real(50000))
        v = step(0x99E, step(0x9AA, step(0xB66, x), three))
        print(f'bc {r.hex()} - {v.hex()}')
    for n, k in ((0, 1), (14, 3), (65535, 100), (7, 0), (2879, -5)):
        print(f'rk {n} {k} {step(0x992, long_real(n), long_real(k)).hex()}')


game()
main()
