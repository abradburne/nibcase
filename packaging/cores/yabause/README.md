# Sega Saturn through Yabause

**A candidate, not yet measured on the RG DS+** (nibcase's docs/validation.md, "Saturn").
Yabause draws in software, on the CPU, and interprets the Saturn's two SH-2s: it is here as the
core that needs no BIOS and runs anywhere, and is expected to be too slow for most games on four
Cortex-A55 cores.

The core is Arch Linux ARM's `libretro-yabause` (GPL-2.0-or-later by its source files; the
package says GPL-2.0-only). Installing it with `nibcase-yabause` registers its options with
DSlot for Saturn discs in `Roms/SATURN`: `.chd`, `.cue` with its tracks, or an `.m3u` listing a
game's discs, one file name a line.

- **BIOS:** optional. With none, the core's own (emulated) BIOS plays, less compatibly; nibcase
  says so in the menu. Put `saturn_bios.bin` (or `sega_101.bin`, or `mpr-17933.bin`) in `BIOS/`
  at the root of either card. See nibcase's docs/systems.md for their checksums.
- **No save states, no resume:** the core says its states are for one session only, so nibcase
  keeps none. A game's progress is the Saturn's own backup memory, which the core keeps in the
  game's saves folder as `<game>.srm`.
- **Buttons:** the Saturn pad's A, B, C on the DS+'s Y, B, A; X, Y, Z on X, L, R; the pad's L
  and R on L2 and R2.
