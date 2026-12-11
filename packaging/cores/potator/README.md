# Watara Supervision through Potator

The core is a separate package, `libretro-potator`, built from this directory's PKGBUILD at a
pinned commit (public domain: the Unlicense). Installing it with `nibcase-potator` registers its
options with DSlot for Supervision games: `.sv`, `.bin` or a `.zip` holding one, in
`Roms/SUPERVISION`. No BIOS is needed. No ROMs or firmware are distributed.

The 160 x 160 LCD is shown four times as large (640 x 640). The palette (Greyscale by default)
and LCD Ghosting stay core options.
