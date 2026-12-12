# Arduboy games through Ardens

The core is a separate package, `libretro-ardens`, built from this directory's PKGBUILD at
[Ardens](https://github.com/tiberiusbrown/Ardens)'s release v0.25.15 (MIT; miniz and fmt, both
MIT, built in), with three patches. Installing it with `nibcase-ardens` refreshes its DSlot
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
- **A state and the game's save:** a state holds the game's save as it was when the state was
  made, the EEPROM and the FX save both, and loading it puts that save back, as with the
  battery save of nibcase's other cores: the state wins over the save files (`.srm` and the
  core's `.save`), which are then written to match. So a state loaded from a slot takes the
  game's save back to that state's, and a resume point older than the save files (a power cut
  after an in-game save, before any quit) takes it back too. `--fresh` starts from the save
  files instead.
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
- **The third patch** (`0003-libretro-state-load-restores-the-fx-chip.patch`): loading a state
  put the EEPROM back but not the FX chip. The core read back the state's list of written
  sectors (`serdes_savestate`, `src/absim_snapshot.cpp`) and never wrote them to the chip
  (only `reload_fx`, `src/absim_arduboy.cpp`, does, when a game is loaded). An FX save made
  after the state stayed on the chip and in the `.save` file, and the game's next save was
  added to it; a state loaded in a later run over an older `.save` file, or none, had its save
  neither on the chip nor on disk. Now a load rebuilds the chip (the game's own FX data, then
  the state's sectors) and the `.save` file follows, written only if it differs. For that a
  state must list every sector that differs from the game's FX data, so the sectors the
  `.save` file put on the chip at start are listed as written too (they weren't: a state made
  in a later run than the save didn't hold it), again after a reset, and such a state is
  marked with eight bytes after its own.
- **States from the builds before** (`libretro-ardens` 0.25.15-1, 17 MB each in
  `Saves/ARDUBOY/<game>/`, and 0.25.15-2): they still load. They don't carry the mark and may
  not list the whole FX save, so a sector they don't list is left as it is on the chip: such
  a state can't take a save away, and puts back only the sectors it lists. The resume point
  is written anew, small and whole, at the next quit; a state in a slot stays as it is until
  it is saved over or deleted.
