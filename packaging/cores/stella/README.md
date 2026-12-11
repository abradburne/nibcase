# Atari 2600 through Stella

The core is a separate package, `libretro-stella`, built from this directory's PKGBUILD: Stella's
own libretro port at its 7.0c release (GPL-2.0-or-later; the licence is installed with the core).
Installing it with `nibcase-stella` registers its options with DSlot for Atari 2600 carts in
`Roms/A2600`: `.a26`, or `.bin` there (a `.bin` elsewhere is a Mega Drive cart); not zipped. No
BIOS. No ROMs are distributed.

- **Console switches:** Select is Game Select and Start is Game Reset; L and R put the left and
  right difficulty switches on A, L2 and R2 on B; X sets the TV type switch to Color and Y to
  Black & white (nibcase moves them there from L3 and R3, which the RG DS+ doesn't have). The
  Play page lists them.
- **Fire** is B. A is the Booster Grip's trigger, for the few games that use one.
- **Paddle games** are recognised by the core: Left and Right turn the paddle and B is its
  button (the core's Paddle joypad sensitivity option), and the stick's own position turns it
  too (Paddle analog sensitivity; turn Stick as D-pad off for that alone). Not yet tried.
- **Picture:** shown at the television's shape, its lines by whole steps. TV effects (the
  composite, S-Video and RGB filters) and Phosphor mode are the core's options, TV effects off
  by default.
