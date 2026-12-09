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
    run(cpu, 0xE9E, stop_at=(0xFFFF,))
    return seed_of(cpu)


def rand_n(seed, n):
    cpu = Cpu()
    load(cpu, seed)
    cpu.push(n)
    cpu.push(0)
    if run(cpu, 0xE4F, stop_at=(0xE5F, 0xE62)) == 0xE5F:
        num, den = cpu.r['d'] << 16 | cpu.r['a'], cpu.r['b']
        cpu.r['a'], cpu.r['d'] = num // den, num % den
        run(cpu, 0xE60)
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
