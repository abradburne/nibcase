# Vectrex through vecx

The core is a separate package, `libretro-vecx`, built from this directory's PKGBUILD at a
pinned commit. Installing it with `nibcase-vecx` registers its options with DSlot for Vectrex
carts in `Roms/VECTREX`: `.vec`, `.gam` or `.bin`, or zipped. No games are distributed.

**Licence: non-commercial.** The core's own code is GPL-3.0 (its `LICENSE.md`). But the
Vectrex's system ROM, the 8 KB "Executive" with the built-in game Mine Storm, is compiled into
the core (`bios/system.h` in its source), and that ROM is not under the GPL. Its rights holder,
Smith Engineering (Jay Smith), allowed Vectrex material to be copied when it is not for profit;
it was not placed in the public domain. The Vectrex FAQ (version 6.0, sections 1.1 and 8.1)
records it: Smith Engineering "has graciously condoned the not-for-profit circulation of any
duplicatable materials", games and manuals among them. The FAQ doesn't name the system ROM, and
the core's repository carries no note about it; nibcase takes the ROM to be under that
permission and no wider one. So this core, like Snes9x, PicoDrive and FinalBurn Neo, is **never
part of any commercial distribution**.

**No BIOS file** is needed, for that reason. A cart whose header the system ROM doesn't accept
starts Mine Storm, as a Vectrex with no cart does.

**The picture.** The Vectrex draws lines on an upright tube, 33:41. The core draws them with
the GPU (OpenGL ES 3, through nibcase's context) at 618 x 768, the panel's height, so the
picture is shown at the size it is drawn; nibcase fits it in its own shape (Scale: Fit). Use
Hardware Rendering: Software draws thin lines without glow on the CPU, at 660 x 820. Line
brightness, width and colour, bloom, and the picture's scale and shift are the core's options.
The screen overlays that coloured the real games aren't drawn.

**The controller.** The stick is the Vectrex's analog stick (Stick as D-pad is off for this
system); the D-pad is the stick at full tilt. A, B, X and Y are buttons 1, 2, 3 and 4.
