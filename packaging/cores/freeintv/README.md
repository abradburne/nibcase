# Intellivision through FreeIntv

The core is a separate package, `libretro-freeintv`, built from this directory's PKGBUILD at a
pinned commit (GPL-2.0-or-later, its `LICENSE`). Installing it with `nibcase-freeintv` registers
its options with DSlot for Intellivision carts in `Roms/INTV`: `.int`, `.bin` or `.rom`, or
zipped. No ROMs or firmware are distributed.

**BIOS, required, both:** the player's own Executive ROM `exec.bin` (md5
`62e761035cb657903761800f4437b8af`) and Graphics ROM `grom.bin` (md5
`0cd5946c6473e42e8e4c2137785e427f`), together in `BIOS/` on one card (named in capitals they
are found too). Without
both nibcase names the missing ones rather than start (the core itself would start and halt).

**The controller.** The stick is the disc, all 16 directions (Stick as D-pad is off for this
system); the D-pad gives 8. A, B and Y are the left, right and top action buttons. The keypad
is the core's own: hold L or R and a small keypad is drawn over the game; the D-pad moves along
it and A presses the key. X presses again the key pressed last, L2 is Clear, R2 is Enter, Start
pauses, and Select swaps the left and right controllers (some games play on the left one). The
Play page lists the controls. There are no touch keys yet: the core reads 1 to 9 from a right
stick.

Its "Onscreen Interactive Keypad Overlays" option is hidden: it draws a keypad beside the game
on the top panel, to be pressed with a pointer there. The Entertainment Computer System isn't
emulated by the core.
