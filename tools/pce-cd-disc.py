#!/usr/bin/env python3
"""A disc for tools/pce-cd-sound.c: an empty data track and a sound track of its own making
(a sawtooth on the left, noise on the right, half volume), as a .cue and a raw .bin.

Nothing of any game or firmware is in it. Test artefacts, never packaged.

    python3 tools/pce-cd-disc.py OUT_DIR    # writes pce-cd-sound.cue and pce-cd-sound.bin
"""
import pathlib
import struct
import sys

SECTOR = 2352
DATA_SECTORS = 150   # two seconds: track 1
SOUND_SECTORS = 4500  # one minute: track 2


def main():
    out = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else '.')
    out.mkdir(parents=True, exist_ok=True)
    sound = bytearray()
    noise = 1
    for n in range(SOUND_SECTORS * SECTOR // 4):
        left = ((n * 441) % 44100) * 32768 // 44100 - 16384
        noise = (noise * 1103515245 + 12345) & 0x7FFFFFFF
        right = (noise >> 16) % 32768 - 16384
        sound += struct.pack('<hh', left, right)
    (out / 'pce-cd-sound.bin').write_bytes(bytes(DATA_SECTORS * SECTOR) + bytes(sound))
    (out / 'pce-cd-sound.cue').write_text(
        'FILE "pce-cd-sound.bin" BINARY\n'
        '  TRACK 01 MODE1/2352\n'
        '    INDEX 01 00:00:00\n'
        '  TRACK 02 AUDIO\n'
        '    INDEX 01 00:02:00\n')


if __name__ == '__main__':
    main()
