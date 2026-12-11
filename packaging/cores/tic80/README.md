# TIC-80 carts through TIC-80's own core

The core is a separate package, `libretro-tic80`, built from this directory's PKGBUILD at
[TIC-80](https://github.com/nesbox/TIC-80)'s release v1.4.1 (MIT; the languages and libraries
built in are MIT, Zlib, 0BSD or BSD, and blip-buf LGPL-2.1-or-later: its
`THIRD_PARTY_LICENSES.md` is installed beside the licence). Installing it with `nibcase-tic80`
refreshes its DSlot description; removing it removes only that description.

No BIOS, and no cart is distributed: put your own `.tic` carts in `Roms/TIC80` on either card.

- **Languages:** carts in Lua, MoonScript, Fennel, YueScript, JavaScript, Wren, Squirrel, Python,
  Janet, Scheme, Gravity, MiniScript and WebAssembly play. **Ruby and Forth carts don't**: this
  build leaves the two out (mruby needs rake to build), and such a cart shows a blank screen.
- **Screen:** 240 x 136 in the border TIC-80 draws round it, 256 x 144, four times its size by
  whole steps: 1024 x 576, the panel's full width. Crop Border (a core option) shows the 240 x
  136 alone, 960 x 544.
- **Buttons:** TIC-80's A, B, X and Y are where the DS+'s B, A, Y and X are (TIC-80's A is the
  lower button); the D-pad is the D-pad. There is no Start or Select.
- **Mouse carts:** the stick moves the pointer, R2 is the left button, L2 the right, and L
  slows it (the core's Pointer Device is Left Analog by default here). Mouse Cursor (a core
  option) draws a pointer for carts that draw none.
- **Keyboard carts** can't be typed into: there is no keyboard.
- **Saves:** a cart's own (`pmem`), kept as the game's battery save. **No save states and no
  resume point**: what the core called a state was that same save memory, not the game, so the
  package turns states off (`0001-libretro-no-save-states.patch`).
