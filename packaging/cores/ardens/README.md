# Arduboy games through Ardens

The core is a separate package, `libretro-ardens`, built from this directory's PKGBUILD at
[Ardens](https://github.com/tiberiusbrown/Ardens)'s release v0.25.15 (MIT; miniz and fmt, both
MIT, built in), with two patches. Installing it with `nibcase-ardens` refreshes its DSlot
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
  saves folder. Save states and the resume point work; a state is about 100 KB (93 KB for the
  machine, and 4 KiB for each sector of an FX game's save area).
- **The first patch** (`0001-libretro-save-ram-is-the-eeprom.patch`): the core gave a frontend
  its EEPROM followed by the whole 16 MiB FX chip as the battery save, copied afresh each time
  it was asked, so every game's `.srm` was 16 MiB. It now gives the EEPROM itself.
- **The second patch** (`0002-libretro-state-size-is-the-state.patch`): a state never held the
  FX chip, only the sectors a game has written (its FX save), but the core gave as its size
  what a state would take had the game rewritten all 4096 sectors: 16.8 MB. nibcase keeps as
  many bytes as it is told, so every state file was 17 MB, the rest zeros. The size is now
  that of a state made at that moment, with room for the sectors of the game's FX save area
  it hasn't written yet (so the size doesn't move while a game writes only there, as libretro
  expects). A game that writes elsewhere on the chip makes the size grow, 4 KiB a sector;
  nibcase asks the size before every state, so that is taken in. The state's bytes are as
  they were: only the padding went.
- **States from the build before** (`libretro-ardens` 0.25.15-1, 17 MB each in
  `Saves/ARDUBOY/<game>/`): they still load. The resume point is written anew, small, at the
  next quit; a state in a slot stays 17 MB until it is saved over or deleted.
- **Known, not changed here:** loading a state doesn't put the FX chip back as it was. If a
  game has written its FX save since the state was made, the newer save stays on the chip (and
  in the core's `.save` file), and what the game writes next lands on it; the EEPROM does go
  back. What that does to a game's FX save hasn't been looked into. Upstream's code, the same
  before these patches.
