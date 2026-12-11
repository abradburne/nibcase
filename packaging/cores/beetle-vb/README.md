# Virtual Boy through Beetle VB

The core is a separate package, `libretro-beetle-vb`, built from this directory's PKGBUILD at a
pinned commit (GPL-2.0). Installing it with `nibcase-beetle-vb` registers its options with DSlot
for Virtual Boy games: `.vb`, `.vboy` or a `.zip` holding one, in `Roms/VB`. No BIOS is needed. No
ROMs or firmware are distributed.

- **Picture:** the console's red on black, one eye's picture (the left), flat: the core's own
  defaults (3D mode Anaglyph with no preset, Palette Black & Red). 384 x 224, twice as large on
  the panel. The other palettes and 3D modes stay core options.
- **Controls:** the pad's left D-pad is the D-pad, its A, B, L, R, Select and Start the DS+'s.
  Its right D-pad is the stick (Stick as D-pad is off for the Virtual Boy; turned on, the stick
  doubles the left D-pad and nothing is the right one). X is the core's Low-Battery Toggle.
