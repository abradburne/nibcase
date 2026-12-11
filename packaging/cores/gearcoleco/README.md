# ColecoVision through Gearcoleco

The core is a separate package, `libretro-gearcoleco`, built from this directory's PKGBUILD at a
pinned commit (GPL-3.0, its `LICENSE`). Installing it with `nibcase-gearcoleco` registers its
options with DSlot for ColecoVision carts in `Roms/COLECO`: `.col`, `.rom` or `.bin`, or zipped.
No ROMs or firmware are distributed.

**BIOS, required:** the player's own `colecovision.rom` (8,192 bytes, md5
`2c66f5911e5b42b8ebe113403548eee7`) in `BIOS/` on either card. Without it nibcase says so rather
than start.

**The controller.** The D-pad and the stick are the joystick; B and A the left and right fire
buttons. The keypad, which games are started and their levels chosen on: 1, 2, 3, 4 on Y, X, L,
R; 5, 6 on L2, R2; `*` and `#` on Start and Select; and all twelve keys as touch keys on the
bottom panel, which is on in play for this system (Bottom screen in play). The core reads 7 and
8 from L3 and R3 and 9 and 0 from the left stick's axes, none of which the DS+ can spare, so
those four are touch keys only. The Play page lists the controls.

Its ADAM computer options (no ADAM tapes or disks are registered, and there is no keyboard) and
its spinner options (read from a mouse) are hidden.
