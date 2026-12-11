# PC Engine SuperGrafx through Beetle SuperGrafx

This package depends on Arch Linux ARM's `libretro-beetle-supergrafx` (GPL-2.0; the library is
`mednafen_supergrafx_libretro.so`). The core stays a separate shared library; nibcase keeps its
own licence. Installing or upgrading it registers its options with DSlot for SuperGrafx HuCards
in `Roms/SGFX`: `.sgx`, `.pce`, or a `.zip` holding one.

No BIOS is needed. No ROMs or firmware are distributed.

A SuperGrafx game is known by its `.sgx` name or, named `.pce`, by the core's own list of the
SuperGrafx's games; anything else in the folder plays as a PC Engine game, unless the core's
Force SuperGrafx Emulation option is on. The core plays ordinary PC Engine HuCards and CDs too;
nibcase registers it for the SuperGrafx alone, and Beetle PCE Fast stays the PC Engine's core.
