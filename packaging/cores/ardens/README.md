# Arduboy games through Ardens

The core is a separate package, `libretro-ardens`, built from this directory's PKGBUILD at
[Ardens](https://github.com/tiberiusbrown/Ardens)'s release v0.25.15 (MIT; miniz and fmt, both
MIT, built in), with one patch. Installing it with `nibcase-ardens` refreshes its DSlot
description; removing it removes only that description.

No BIOS, and no game is distributed: put your own in `Roms/ARDUBOY` on either card. Arduboy
games are free and made by its community.

- **Games:** `.hex` (the program) and `.arduboy` (a package: the program, its FX data, its
  details), FX games too. Not zipped: the core
  knows a game by its name, and refuses a `.hex.zip` (an `.arduboy` is a zip already).
- **Screen:** 128 x 64, eight times its size by whole steps: 1024 x 512, the panel's full
  width. Games that flicker pixels to make greys show greys.
- **Buttons:** the D-pad, A and B, as on the Arduboy.
- **Saves:** the game's EEPROM (1 KiB) is its battery save, and the core also keeps the EEPROM
  and an FX game's save data in a file of its own, `ardens_<game's hash>.save`, in the game's
  saves folder. Save states and the resume point work; a state is 17 MB (it holds the whole FX
  flash chip, whatever the game).
- **The patch** (`0001-libretro-save-ram-is-the-eeprom.patch`): the core gave a frontend its
  EEPROM followed by the whole 16 MiB FX chip as the battery save, copied afresh each time it
  was asked, so every game's `.srm` was 16 MiB. It now gives the EEPROM itself.
