"""Runs the original SYSTEM Random (1462:0E4F), RandomReal (1462:0E65) and their seed step (1462:0E9E) in the RL1
interpreter (remake/domain/tests/gen/rtl_emu.py, loaded without its two generator calls) and writes vectors.txt.

usage: .venv/bin/python -I remake/adapter-random/tests/gen/rand_emu.py > remake/adapter-random/tests/vectors.txt   (after tools/regen.sh)
The seed lives at DS:1D08 (low word) and DS:1D0A (high word); the interpreter keeps DS and SS in one array, so the
routines read and write it as plain memory. `div` (1462:0E5F) is not in the interpreter: the one instruction is done
here and the run resumes after it. Values are executed from the listing, not recorded on the stand.
"""
import random

SRC = open('remake/domain/tests/gen/rtl_emu.py').read().rsplit('\ngame()\nmain()', 1)[0]
G = {}
exec(compile(SRC, 'rtl_emu.py', 'exec'), G)
Cpu, run = G['Cpu'], G['run']
SEED = 0x1D08
MASK = 0xFFFFFFFF


def load(cpu, seed):
    cpu.stack[SEED:SEED + 4] = seed.to_bytes(4, 'little')


def seed_of(cpu):
    return int.from_bytes(cpu.stack[SEED:SEED + 4], 'little')


def step(seed):
    cpu = Cpu()
    load(cpu, seed)
    run(cpu, 0xE9E, stop_at=(0xFFFF,))  # a near ret to the pushed 0FFFFh
    return seed_of(cpu)


def rand_n(seed, n):
    cpu = Cpu()
    load(cpu, seed)
    cpu.push(n)
    cpu.push(0)  # the far return's segment word
    if run(cpu, 0xE4F, stop_at=(0xE5F, 0xE62)) == 0xE5F:  # n <> 0: the `div bx` at 1462:0E5F
        num, den = cpu.r['d'] << 16 | cpu.r['a'], cpu.r['b']
        cpu.r['a'], cpu.r['d'] = num // den, num % den
        run(cpu, 0xE60)  # `xchg dx,ax` then retf 2
    return seed_of(cpu), cpu.r['a']


def random_real(seed):
    cpu = Cpu()
    load(cpu, seed)
    run(cpu, 0xE65)
    return seed_of(cpu), (cpu.r['a'].to_bytes(2, 'little') + cpu.r['b'].to_bytes(2, 'little') + cpu.r['d'].to_bytes(2, 'little')).hex()


def main():
    rng = random.Random(96)
    print('# rnd seed n -> new_seed result | real seed -> new_seed bytes (6 bytes in memory order) | stream seed -> 76 seeds')
    seeds = [(-pow(0x08088405, -1, 1 << 32)) & MASK, 0, 1, 0x80000000, MASK, 0x12345678, 0xCB5B9059, 0x79FFB5BE] + [rng.getrandbits(32) for _ in range(150)]
    for s in seeds:
        for n in (0, 1, 7, 15, 65535, rng.randrange(2, 65535)):
            ns, r = rand_n(s, n)
            print(f'rnd {s:08x} {n} {ns:08x} {r}')
        ns, b = random_real(s)
        print(f'real {s:08x} {ns:08x} {b}')
    s, seq = 0x12345678, []
    for _ in range(76):
        s = step(s)
        seq.append(f'{s:08x}')
    print('stream 12345678 ' + ' '.join(seq))


main()
