#!/usr/bin/env python3
"""An original PC-FX test program for save states: three of the sound chip's channels held
sounding (two square waves and noise), and nothing else.

It stands where the console's own firmware would, so the core runs it with no disc's help:
a megabyte, started at its last sixteen bytes as the V810 starts, that writes the sound
registers (I/O ports 0x100 to 0x113) and then loops. Nothing of the firmware or of any game
is in it, and it draws nothing: the picture stays black.

    python3 tools/pcfx-sound.py OUT_DIR    # writes OUT_DIR/pcfx.rom

OUT_DIR is a folder of its own given to `nibcase-test --bios` (never a card's BIOS folder:
it is no firmware and starts no game). A test artefact, never packaged.
"""
import pathlib
import struct
import sys

SIZE = 1024 * 1024
BASE = 0xFFF00000
RESET = 0xFFFFFFF0

MOVEA, JR, OUT_H = 0x28, 0x2A, 0x3D


def out_h(port, value):
    """r2 = value; the 16 bits of r2 to the port (r0 is always zero)."""
    return struct.pack('<HHHH', MOVEA << 10 | 2 << 5 | 0, value, OUT_H << 10 | 2 << 5 | 0, port)


def jr(src, dst):
    disp = (dst - src) & 0x3FFFFFF
    return struct.pack('<HH', JR << 10 | disp >> 16, disp & 0xFFFF)


def channel(n, period=None, noise=None):
    code = out_h(0x100, n)              # choose the channel
    code += out_h(0x108, 0x40)          # sound off, the wave's place back to its start
    code += out_h(0x108, 0x00)
    for i in range(32):                 # a square wave
        code += out_h(0x10C, 0x1F if i < 16 else 0x00)
    if period is not None:
        code += out_h(0x104, period & 0xFF)
        code += out_h(0x106, period >> 8)
    if noise is not None:
        code += out_h(0x10E, 0x80 | noise)
    code += out_h(0x10A, 0xFF)          # both sides full
    code += out_h(0x108, 0x9F)          # on, loudest
    return code


def main():
    out = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else '.')
    out.mkdir(parents=True, exist_ok=True)
    code = out_h(0x102, 0xFF)           # the chip's own level, both sides full
    code += channel(0, period=0x1FC)    # about 220 Hz
    code += channel(1, period=0x0A7)    # a little off three times that, so the two drift
    code += channel(4, noise=0x1C)
    here = BASE + len(code)
    code += jr(here, here)              # and stay
    rom = bytearray(SIZE)
    rom[:len(code)] = code
    rom[RESET - BASE:RESET - BASE + 4] = jr(RESET, BASE)
    (out / 'pcfx.rom').write_bytes(bytes(rom))


if __name__ == '__main__':
    main()
