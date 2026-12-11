# Dreamcast through Flycast

The core is Arch Linux ARM's own package, `libretro-flycast` (Flycast, GPL-2.0: its `LICENSE` is
the GNU General Public License, version 2). Installing it with `nibcase-flycast` registers its
options with DSlot for Dreamcast discs in `Roms/DREAMCAST`: `.chd`, `.gdi` or `.cue` with their tracks,
`.cdi`, or an `.m3u` listing a game's discs, one file name a line. Never zipped.

- **BIOS:** optional. With none, the core's own (HLE) starts the game directly; nibcase says so
  in the menu. For the console's own start-up put your `dc_boot.bin` (md5
  `e10c53c2f8b90bab96ead2d368858623`, libretro's Flycast page) in `BIOS/dc/` or `BIOS/` at the
  root of either card. This Flycast reads no `dc_flash.bin`: it makes the console's flash
  memory itself (region, language and broadcast standard are core options).
- **The core's own files:** Flycast writes beside the BIOS it reads (`dc/dc_nvmem.bin`, the
  console's flash memory as games left it, and `dc/data/`). nibcase gives it a system folder of
  its own, `~/.local/share/nibcase/DREAMCAST/`, with your `dc_boot.bin` linked into `dc/`: nothing is
  written to a card's `BIOS/`.
- **Memory card:** the VMU in the pad's first slot is the game's own, in its saves folder as
  `<the disc's product number>.A1.bin` (Per-Game VMUs: VMU A1, nibcase's default; the core's is
  one card for every game). A rumble pack is in the second slot.
- **Picture:** the core draws with the GPU (OpenGL ES 3, with depth and stencil, its own
  context). 640 x 480 for a 4:3 television, fitted to the panel's 4:3; Internal Resolution
  multiplies it. Alpha Sorting is Per-Triangle; Per-Pixel needs OpenGL ES 3.2, which the RG DS+
  doesn't have (the core takes the choice away and nibcase falls back to its default).
- **Controls:** face buttons by position (B is the Dreamcast's A, A its B, Y its X, X its Y),
  Start, the D-pad, the stick as the Dreamcast's analog stick (Stick as D-pad is off for the
  Dreamcast), and L2 / R2 as the triggers, all the way down when pressed.
- **Discs:** a game listed in an `.m3u` changes disc from the Play page of the menu (Disc).
- **Not here:** the arcade boards Flycast also plays (NAOMI, NAOMI 2, Atomiswave, System SP)
  are not registered, and their options, light guns and the second to fourth pads are hidden.
