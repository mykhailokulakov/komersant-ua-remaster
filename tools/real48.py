import sys

USAGE = """usage: real48.py AX BX DX       (register immediates as hex, as TP loads them)
       real48.py --bytes HEX12  (6 raw bytes from memory)"""


def real48_from_bytes(b):
    exponent = b[0]
    if exponent == 0:
        return 0.0
    mantissa = int.from_bytes(b[1:6], 'little')
    sign = -1 if mantissa & (1 << 39) else 1
    fraction = 1 + (mantissa & ((1 << 39) - 1)) / (1 << 39)
    return sign * fraction * 2.0 ** (exponent - 129)


def real48_from_regs(ax, bx, dx):
    return real48_from_bytes(ax.to_bytes(2, 'little') + bx.to_bytes(2, 'little') + dx.to_bytes(2, 'little'))


assert real48_from_regs(0x0081, 0, 0) == 1.0
assert real48_from_regs(0x0084, 0, 0x2000) == 10.0
assert real48_from_regs(0x0081, 0, 0x8000) == -1.0

if __name__ == '__main__':
    args = sys.argv[1:]
    try:
        if len(args) == 2 and args[0] == '--bytes' and len(bytes.fromhex(args[1])) == 6:
            print(real48_from_bytes(bytes.fromhex(args[1])))
        elif len(args) == 3:
            print(real48_from_regs(*(int(a, 16) for a in args)))
        else:
            raise ValueError
    except (ValueError, OverflowError):
        print(USAGE, file=sys.stderr)
        sys.exit(2)
