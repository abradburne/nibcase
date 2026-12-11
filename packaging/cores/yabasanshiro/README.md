# Sega Saturn through YabaSanshiro

**A candidate, not yet measured on the RG DS+** (nibcase's docs/validation.md, "Saturn"): the
Saturn is the hardest system here for four Cortex-A55 cores, and this core is the one with a
chance, since it draws with the GPU and recompiles the Saturn's two SH-2s.

The core is a separate package, `libretro-yabasanshiro`, built from this directory's PKGBUILD at
a pinned commit of libretro's `yabasanshiro` branch, for OpenGL ES 3 with its AArch64 SH-2
recompiler. Installing it with `nibcase-yabasanshiro` registers its options with DSlot for
Saturn discs in `Roms/SATURN`: `.chd`, or `.cue` with its tracks.

- **Licence:** GPL-2.0-or-later (its source files and `LICENSE`). The same tree holds
  `yabause/EULA.txt`, the author's end-user licence for his own packaged builds (it forbids
  changing and redistributing them); the core's build doesn't use it, and libretro ships the
  core as GPL. Whoever distributes it should read both.
- **BIOS: required.** The core refuses a game without one of `saturn_bios.bin`, `sega_101.bin`
  or `mpr-17933.bin` in `BIOS/` at the root of either card (the player's own; see nibcase's
  docs/systems.md for their checksums). nibcase says which to add rather than start. The core's
  emulated BIOS is behind its Force HLE BIOS option, and still wants a file there.
- **No `.m3u`:** the core reads no playlists; nibcase refuses one rather than start with an
  empty drive. Play each disc's own file.
- **No save states, no resume:** the core says its states are for one session only, so nibcase
  keeps none. A game's progress is the Saturn's own backup memory, which the core keeps in the
  game's saves folder (`yabasanshiro/backup.bin`).
- **No RetroAchievements:** the core shows no memory to the frontend.
- **Buttons:** the Saturn pad's A, B, C on the DS+'s Y, B, A; X, Y, Z on X, L, R; the pad's L
  and R on L2 and R2.
