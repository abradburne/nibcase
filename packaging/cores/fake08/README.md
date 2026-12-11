# PICO-8 carts through FAKE-08

The core is a separate package, `libretro-fake08`, built from this directory's PKGBUILD at a
pinned commit of [FAKE-08](https://github.com/jtothebell/fake-08) (MIT; z8lua, miniz and
simpleini MIT, LodePNG zlib-style: fine for any distribution). Installing it with
`nibcase-fake08` refreshes its DSlot description; removing it removes only that description.

FAKE-08 is a reimplementation of the PICO-8 fantasy console. It is not Lexaloffle's PICO-8,
which is commercial software: nothing of PICO-8 itself is used, built or distributed, and no
BIOS is needed. No cart is distributed either: put your own in `Roms/PICO8` on either card.

- **Carts:** `.p8.png` (the cartridge's picture, the game in its pixels) and `.p8` (text). A
  `.p8` that pulls in other files with `#include` is a project's source, not a cart: export it
  from PICO-8 as a `.p8.png` first. Games made of several carts that `load()` one another need
  them side by side.
- **Screen:** 128 x 128, six times its size by whole steps (768 x 768 on the top panel).
- **Buttons:** B (the lower face button) is PICO-8's O, A (the right one) its X, as on a pad
  plugged into PICO-8; Start is the cart's own pause menu. Its "Exit to menu" leads to FAKE-08's
  cart browser, which has nothing to browse here: quit with Menu instead.
- **Saves:** what a game saves itself (`cartdata`), in its saves folder:
  `Saves/PICO8/<game>/cdata/<id>.p8d.txt`. **No save states and no resume point**: the core's
  states didn't hold the game's Lua state, so this package turns them off
  (`0002-libretro-no-save-states.patch`) and a game starts afresh each time, as on PICO-8.
- **Compatibility:** of eight free carts tried, seven play and one stops on a Lua error some way
  in (see `docs/validation.md`). PICO-8 is not a RetroAchievements console.
