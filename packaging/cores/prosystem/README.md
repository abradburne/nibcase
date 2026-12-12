# Atari 7800 through ProSystem

The core is a separate package, `libretro-prosystem`, built from this directory's PKGBUILD at a
pinned commit (GPL-2.0-or-later, with its BupChip sound under a zlib-style licence; both are
installed with the core). Installing it with `nibcase-prosystem` registers its options with DSlot
for Atari 7800 carts in `Roms/A7800`: `.a78` (with its header, which tells the core the cart's
hardware), or `.bin` there, or zipped. No ROMs or firmware are distributed.

- **BIOS:** not needed. If your own `7800 BIOS (U).rom` (`7800 BIOS (E).rom` for a PAL cart) is
  in the first card's `BIOS/` folder the core loads it; without it the cart starts directly.
- **Buttons:** B and A are the pad's left and right buttons; Start is Pause, Select is Select
  and X is Reset; L and R are the left and right difficulty switches. The Play page lists them.
- **Saves:** states. The core offers no battery memory to keep.
- **The patch** (`0001-states-keep-the-sound-chips.patch`): the core's ordinary save state held
  the processor and memory and nothing of the sound chips, so a loaded game's tone or noise went
  on from wherever the chips happened to stand (the core keeps them only in the "fast" states a
  frontend asks for run-ahead, which aren't for files). A state now ends with 140 bytes more:
  the TIA's and POKEY's registers, dividers and polynomial counters, and the low pass filter's
  last sample. A state made before the patch still loads, its sound as before; one made with it
  doesn't load in an unpatched core. Not kept, as before: the RIOT's timer, the cycles left over
  from the last line, and where a BupChip tune had reached (it starts again from its beginning).
