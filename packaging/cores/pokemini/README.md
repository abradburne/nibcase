# Pokémon Mini through PokeMini

The core is a separate package, `libretro-pokemini`, built from this directory's PKGBUILD at a
pinned commit (GPL-3.0). Installing it with `nibcase-pokemini` registers its options with DSlot
for Pokémon Mini games: `.min` or a `.zip` holding one, in `Roms/POKEMINI`. No ROMs or firmware
are distributed.

- **BIOS:** optional. With none, the core's own (the free FreeBIOS it carries) plays; nibcase
  says so in the menu. Your own `bios.min` goes in `BIOS/` at the root of either card. See
  nibcase's docs/systems.md for its checksum.
- **Picture:** the 96 x 64 LCD ten times as large (960 x 640), with the gaps between the LCD's
  dots drawn: the core's Video Scale is 5x here (4x is the core's own), doubled on the panel.
  The LCD Filter, LCD Mode, Palette, contrast and brightness stay core options.
- **Controls:** A, B and the D-pad; R is the console's C, L shakes it, Select is its power
  button, X is the core's Turbo A.
- **Rumble:** the console's rumble shakes the picture (the core's Screen Shake Level). The DS+'s
  motor isn't driven: nibcase doesn't offer cores libretro's rumble interface yet.
- **Saves:** the console's EEPROM is kept by the core as `<game>.eep` in the game's saves folder.
