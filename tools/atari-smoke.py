#!/usr/bin/env python3
"""Original Atari 2600 and 7800 smoke cartridges: a picture that changes every frame and
with the joystick, and a quiet tone.

These exercise the CPU, the TIA (2600) or MARIA (7800), frame timing, input and state
continuation, not game compatibility or worst-case performance. No game code or firmware is
included. Sources are listed in docs/provenance.md. Output ROMs are temporary test artefacts,
never packaged.

    python3 tools/atari-smoke.py OUT_DIR    # writes Smoke.a26, Smoke.a78, SmokePokey.a78
"""
import pathlib
import struct
import sys


class Asm:
    """6502 machine code at `origin`, with labels for branches and absolute addresses."""

    def __init__(self, origin):
        self.origin = origin
        self.code = bytearray()
        self.labels = {}
        self.fixups = []

    def here(self):
        return self.origin + len(self.code)

    def label(self, name):
        self.labels[name] = self.here()

    def op(self, *b):
        self.code.extend(b)

    def lda(self, v):
        self.op(0xA9, v)

    def ldx(self, v):
        self.op(0xA2, v)

    def sta(self, address):
        if address < 0x100:
            self.op(0x85, address)
        else:
            self.op(0x8D, address & 255, address >> 8)

    def lda_abs(self, address):
        self.op(0xAD, address & 255, address >> 8)

    def branch(self, opcode, name):
        self.op(opcode, 0)
        self.fixups.append((len(self.code) - 1, name, True))

    def jmp(self, name):
        self.op(0x4C, 0, 0)
        self.fixups.append((len(self.code) - 2, name, False))

    def build(self):
        for at, name, relative in self.fixups:
            target = self.labels[name]
            if relative:
                offset = target - (self.origin + at + 1)
                assert -128 <= offset <= 127, name
                self.code[at] = offset & 255
            else:
                self.code[at:at + 2] = struct.pack('<H', target)
        return bytes(self.code)


BNE, BEQ, BPL, BMI = 0xD0, 0xF0, 0x10, 0x30
# TIA (2600; its sound registers on the 7800 too).
VSYNC, VBLANK, WSYNC = 0x00, 0x01, 0x02
COLUPF, COLUBK, CTRLPF, PF1, PF2 = 0x08, 0x09, 0x0A, 0x0E, 0x0F
INPT4, AUDC0, AUDF0, AUDV0 = 0x0C, 0x15, 0x17, 0x19
SWCHA = 0x280
# A cartridge's POKEY at $450, as the A78 header names it: AUDF1, AUDC1, AUDF2, AUDC2, ...
POKEY, POKEY_AUDCTL = 0x450, 0x458


def atari2600():
    """A 4K cartridge at $F000: 3 lines of vertical sync, 37 of blank, 192 of picture and 30
    of overscan. Each line's background is its number plus the frame's; the playfield's
    colour is the joystick's port, and the fire button widens it."""
    a = Asm(0xF000)
    a.op(0x78, 0xD8)  # SEI; CLD
    a.ldx(0xFF)
    a.op(0x9A)  # TXS
    a.lda(0)
    a.label('clear')
    a.op(0x95, 0x00, 0xE8)  # STA 0,X; INX
    a.branch(BNE, 'clear')
    a.lda(1)
    a.sta(CTRLPF)  # a mirrored playfield
    a.lda(4)
    a.sta(AUDC0)
    a.lda(1)
    a.sta(AUDV0)  # quiet
    a.label('frame')
    a.lda(2)
    a.sta(VSYNC)
    a.sta(WSYNC)
    a.sta(WSYNC)
    a.sta(WSYNC)
    a.lda(0)
    a.sta(VSYNC)
    a.lda(2)
    a.sta(VBLANK)
    a.op(0xE6, 0x80)  # INC $80: the frame
    a.op(0xA5, 0x80, 0x4A, 0x4A)  # LDA $80; LSR; LSR
    a.sta(AUDF0)
    a.lda_abs(SWCHA)
    a.sta(COLUPF)
    a.lda(0x3C)
    a.op(0x24, INPT4)  # BIT INPT4: bit 7 clear while fire is held
    a.branch(BMI, 'narrow')
    a.lda(0xFF)
    a.label('narrow')
    a.sta(PF2)
    a.ldx(37)
    a.label('blank')
    a.sta(WSYNC)
    a.op(0xCA)  # DEX
    a.branch(BNE, 'blank')
    a.lda(0)
    a.sta(VBLANK)
    a.ldx(192)
    a.label('line')
    a.sta(WSYNC)
    a.op(0x8A, 0x18, 0x65, 0x80)  # TXA; CLC; ADC $80
    a.sta(COLUBK)
    a.op(0xCA)
    a.branch(BNE, 'line')
    a.lda(2)
    a.sta(VBLANK)
    a.ldx(30)
    a.label('over')
    a.sta(WSYNC)
    a.op(0xCA)
    a.branch(BNE, 'over')
    a.jmp('frame')
    rom = bytearray([0xFF]) * 4096
    code = a.build()
    rom[:len(code)] = code
    rom[0xFFA:0x1000] = struct.pack('<HHH', 0xF000, 0xF000, 0xF000)
    return bytes(rom)


# MARIA and the 7800's ports.
INPTCTRL, BACKGRND, P0C1, P0C2, P0C3 = 0x01, 0x20, 0x21, 0x22, 0x23
MSTAT, DPPH, DPPL, OFFSET, CTRL = 0x28, 0x2C, 0x30, 0x38, 0x3C
LIST = 0x1800  # the middle zones' display list, in RAM so the block can move


def atari7800(pokey=False):
    """A 32K cartridge at $8000 with its A78 header. A display list list of sixteen 16-line
    zones; the middle ones show one 16-pixel block (160A, three colours) whose place is the
    frame's number. The background is the frame's number too, and the block's first colour
    the joystick's port. With `pokey` the header names a POKEY at $450, which plays a tone
    whose pitch is the frame's number and a noise under it."""
    a = Asm(0x8000)
    a.op(0x78, 0xD8)
    a.lda(0x07)
    a.sta(INPTCTRL)  # lock in 7800 mode, MARIA on, the cartridge mapped
    a.lda(0x7F)
    a.sta(CTRL)  # DMA off
    a.lda(0)
    a.sta(OFFSET)
    a.sta(INPTCTRL)
    a.ldx(0xFF)
    a.op(0x9A)
    # The block's list: graphics at $C000 (and the 15 pages after it, one a line), palette 0,
    # 4 bytes wide; then the two bytes that end a list.
    for i, value in enumerate([0x00, 0x1C, 0xC0, 0x00, 0x00, 0x00]):
        a.lda(value)
        a.sta(LIST + i)
    a.lda(0x81)
    a.sta(DPPH)
    a.lda(0x00)
    a.sta(DPPL)  # the display list list at $8100
    a.lda(0x46)
    a.sta(P0C2)
    a.lda(0x9A)
    a.sta(P0C3)
    a.lda(4)
    a.sta(AUDC0)
    a.lda(1)
    a.sta(AUDV0)
    if pokey:
        a.lda(0)
        a.sta(POKEY_AUDCTL)  # four plain channels, the 17-bit noise
        a.lda(0xA3)
        a.sta(POKEY + 1)  # AUDC1: a pure tone, volume 3
        a.lda(0x40)
        a.sta(POKEY + 2)  # AUDF2
        a.lda(0x02)
        a.sta(POKEY + 3)  # AUDC2: noise (the 5-bit and 17-bit counters), volume 2
    a.label('first')
    a.op(0x24, MSTAT)  # BIT MSTAT: bit 7 set in vertical blank
    a.branch(BPL, 'first')
    a.lda(0x40)
    a.sta(CTRL)  # DMA on, 160 mode
    a.label('frame')
    a.label('shown')
    a.op(0x24, MSTAT)
    a.branch(BMI, 'shown')
    a.label('blank')
    a.op(0x24, MSTAT)
    a.branch(BPL, 'blank')
    a.op(0xE6, 0x40)  # INC $40: the frame
    a.op(0xA5, 0x40)  # LDA $40
    a.sta(BACKGRND)
    a.op(0x29, 0x7F)  # AND #$7F
    a.sta(LIST + 3)  # the block's column
    a.op(0x4A, 0x4A)
    a.sta(AUDF0)
    if pokey:
        a.sta(POKEY)  # AUDF1
    a.lda_abs(SWCHA)
    a.sta(P0C1)
    a.jmp('frame')
    rom = bytearray([0xFF]) * 0x8000
    code = a.build()
    assert len(code) <= 0x100
    rom[:len(code)] = code
    # The display list list: 16 zones of 16 lines; zones 5 to 10 show the block.
    for zone in range(16):
        at = LIST if 5 <= zone <= 10 else 0x8180
        rom[0x100 + zone * 3:0x103 + zone * 3] = bytes([0x0F, at >> 8, at & 255])
    rom[0x180:0x182] = b'\0\0'  # an empty list
    rom[0x4000:0x5000] = b'\x1B' * 0x1000  # the block: colours 0, 1, 2, 3 across each byte
    rom[0x7FF8:0x7FFA] = b'\xFF\x87'  # a 7800 cartridge starting at $8000
    rom[0x7FFA:0x8000] = struct.pack('<HHH', 0x8000, 0x8000, 0x8000)
    header = bytearray(128)
    header[0] = 1
    header[1:17] = b'ATARI7800'.ljust(16, b'\0')
    header[17:49] = b'NIBCASE SMOKE'.ljust(32, b'\0')
    header[49:53] = struct.pack('>I', len(rom))
    header[54] = 0x40 if pokey else 0  # the cartridge's hardware: a POKEY at $450
    header[55] = header[56] = 1  # joysticks
    header[100:128] = b'ACTUAL CART DATA STARTS HERE'
    return bytes(header + rom)


def main():
    out = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else '.')
    out.mkdir(parents=True, exist_ok=True)
    (out / 'Smoke.a26').write_bytes(atari2600())
    (out / 'Smoke.a78').write_bytes(atari7800())
    (out / 'SmokePokey.a78').write_bytes(atari7800(pokey=True))


if __name__ == '__main__':
    main()
