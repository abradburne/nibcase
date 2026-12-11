# WASM-4 carts through WASM-4's own core

The core is a separate package, `libretro-wasm4`, built from this directory's PKGBUILD at a
pinned commit of [WASM-4](https://github.com/aduros/wasm4) (ISC), with wasm3 (MIT) to run the
carts' WebAssembly. Installing it with `nibcase-wasm4` refreshes its DSlot description; removing
it removes only that description.

No BIOS, and no cart is distributed: put your own `.wasm` carts in `Roms/WASM4` on either card.

- **Screen:** 160 x 160, four times its size by whole steps (640 x 640).
- **Buttons:** WASM-4's X (its first button) is A and its Z (the second) is B; the DS+'s X and
  Y press them too. One player of WASM-4's four.
- **Sound** comes through the frames (the core's Audio type is "normal" here and the option is
  hidden): its own default, libretro's audio callback, is silence in nibcase.
- **Saves:** a cart's 1,024 bytes of disk, kept as the game's battery save. Save states and the
  resume point work: a state is the cart's 64 KB of memory and its disk. A note sounding when a
  state was made isn't in it, so it may be cut short or missing after a load.
- **Mouse carts** aren't playable yet: the core reads libretro's pointer (a touch), which
  nibcase's player doesn't pass to cores.
