# Nintendo 64 through Mupen64Plus-Next

The core is a separate package, `libretro-mupen64plus-next-nibos`, built from this directory's
PKGBUILD from `libretro/mupen64plus-libretro-nx` pinned at 8623e49 (its `develop` branch of 24
November 2026) for OpenGL ES 3, with GLideN64 as its renderer and the aarch64 recompiler.
Installing it with `nibcase-mupen64plus-next` registers its options with DSlot for Nintendo 64
carts in `Roms/N64`: `.z64`, `.n64` and `.v64` (one cart in three byte orders; the core reads
each), or a `.zip` holding one.

**Not yet run on the RG DS+.** Everything below was checked in an aarch64 VM on Mesa's software
drivers; how fast it is on the Cortex-A55 and the Mali-G52, and whether Panfrost draws
GLideN64's shaders right, is for the device (`docs/validation.md`).

- **Why not Arch Linux ARM's `libretro-mupen64plus-next`:** it is built for desktop OpenGL (it
  asks for an OpenGL 3.3 core profile and links `libGL`), which Panfrost on the Mali-G52 doesn't
  make: nibcase's context is OpenGL ES 3. Its ParaLLEl-RDP renderer needs Vulkan, which nibcase
  has no context for either.
- **Licence:** GPL-2.0 for the core as a whole (`LICENSE`). Its parts as built here:
  Mupen64Plus' core and its HLE RSP (GPL-2.0-or-later), GLideN64 (GPL version 2, with code from
  glN64, gles2n64, GlideHQ, Glow, FXAA and readerwriterqueue under their own free licences) and
  cxd4's RSP (CC0). Each one's licence file is installed in
  `/usr/share/licenses/libretro-mupen64plus-next-nibos/`.
- **Left out of the build, for their licences:** the Angrylion software renderer
  (`HAVE_THR_AL`), which is under the MAME licence: no commercial use, so not GPL-compatible;
  and paraLLEl-RSP (`HAVE_PARALLEL_RSP`), which builds GNU Lightning in (LGPL-3.0 or GPL-3.0,
  neither of which goes with GLideN64's GPL version 2 alone). Arch Linux ARM's package, labelled
  GPL-2.0-only, has both. The options for them stay in the core's list with only the choices
  this build has: RDP `gliden64`, RSP `hle` or `cxd4`.
- **BIOS:** none. The core's 64DD (a libretro subsystem, which would need the drive's IPL ROM)
  isn't offered: nibcase has no subsystems.
- **Picture:** drawn by the GPU. The core asks for an OpenGL ES 3.0 context with a depth buffer,
  no stencil, bottom-left origin; nibcase makes it (EGL, no window) and shows the frames as it
  does PPSSPP's. 640 x 480 by default (the core's "4:3 Resolution"; the console's own is mostly
  320 x 240), shown fitted to the panel, 4:3, smoothed.
- **Controls** (with nibcase's default, the core's "Independent C-button Controls"): the stick
  is the N64's stick (Stick as D-pad is off) and the D-pad its D-pad. B is A and Y is B, as the
  two sit on an N64 pad; L is Z and R is R; X is C-Up, A is C-Down, L2 is C-Left and R2 is
  C-Right; Select is the N64's L; Start is Start. Every one can be moved in the pause menu's
  Buttons page.
- **Saves:** the cart's EEPROM, SRAM and flash RAM, and the first pad's memory pak, are in one
  `.srm` in the game's saves folder (296,960 bytes, always written). States are about 16.8 MB.
- **Build:** `make platform=unix FORCE_GLES3=1 LLE=1 HAVE_THR_AL=0 HAVE_PARALLEL_RSP=0
  HAVE_PARALLEL_RDP=0` with `-mcpu=cortex-a55`; the Makefile's own `-O3`.
- **Three patches**, all for lists sent straight to the RDP. A game run with the default HLE
  RSP draws through display lists and takes none of these paths; with RSP Plugin `cxd4` its
  lists go this way too, every triangle through the third patch.
  `0001-rdp-24-bit-command-registers.patch` (mupen64plus-core,
  `device/rcp/rdp/rdp_core.c`). The RDP's command registers, `DPC_START`, `DPC_END` and
  `DPC_CURRENT`, are 24 bits wide on the console with their low three bits zero; the core gave
  the CPU back what it had written, a KSEG0 or KSEG1 address (`0x80...`, `0xa0...`), and
  GLideN64 copies the end into `DPC_CURRENT`. A program that sends its own RDP lists and waits
  for `DPC_CURRENT` to reach the end address, masked to 24 bits, then waited for ever after
  its first list: PeterLemon's N64NICCC demo stopped after one triangle, a black picture. The
  patch masks the three as the CPU reads them; what the renderer, the RSP and a save state
  hold is as it was, so a state from 20261124-1 loads (and a stopped demo in one goes on).
  Upstream mupen64plus-core has the same fault (its `master`, December 2026).
  `0002-rdp-list-before-first-vi.patch` (GLideN64, `RDP.cpp`): GLideN64 reads the picture's
  size from the VI registers at a vertical interrupt or before a display list, not before a
  list sent straight to the RDP. A list sent before the first interrupt found the width 0 and
  the window's scale 0; its frame buffer was made at scale 1, and the first interrupt's
  `VI_UpdateSize` removed it as a buffer of the old width. What was shown from then on was
  RDRAM, which held the program's fill and nothing drawn after it: PeterLemon's
  Cycle1ShadeTriangle, Cycle1TextureTriangle and HelloWorldRDP, which draw one picture and
  stop, were their yellow background alone. The patch reads the size before such a list when
  it is still unread. Programs that draw every frame were not affected: their later buffers
  were made right.
  `0003-rdp-triangle-edges.patch` (GLideN64, `gDP.cpp`, `LLETriangle::draw`): an RDP triangle
  is three edges, the major and middle ones given at YH and the low one at YM. GLideN64 took
  the corners to be where the edges cross, which they need not be: with 0002 alone, triangles
  with a flat top or bottom lost a part or were missing, and a line (a thin triangle) became a
  large one. The patch builds the two trapezoids the RDP walks, from YH (where rasterising
  begins; XH and XM are given at the top of that scanline) to YM and from YM to YL, and stops
  a trapezoid where its edge crosses the major one. The old code is kept for a textured
  triangle in perspective whose W reaches zero, which it cuts there; no test sends one. No
  game was run with `cxd4` on either build. It stands alone: without it the three programs
  draw, with some triangles wrong.
- **Raw RDP lists that still draw wrong** (PeterLemon's tests, `docs/validation.md`):
  triangles in fill and copy mode (the console's own oddities there aren't GLideN64's),
  Z-buffered fill triangles, 1-cycle rectangles (textured and filled), YUV textures, and
  HelloWorldRDP's 32-bit version.
