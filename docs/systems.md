# Systems, cores and BIOS

What nibcase plays, through which core, under which licence, and what the player supplies. The
table in `crates/nibcase-libretro/src/systems.rs` is the source of truth; this page explains it.
To add a system or a core, see [adding a core](adding-a-core.md).

## The systems

Folders are the stock OS's names, under `Roms/` on either card; saves go in
`Saves/<folder>/<game>/` on the game's card. Cartridge systems also take a `.zip` holding one
game (the Atari 2600 aside); disc systems never do.

| System | Folder | Files | Core | Core licence | Core package |
|---|---|---|---|---|---|
| SNES | `SFC` | `.sfc` `.smc` | Snes9x | **Non-commercial** (Snes9x licence) | `libretro-snes9x` (Arch Linux ARM) |
| NES | `FC` | `.nes` `.unf` `.unif` | Nestopia UE | GPL-2.0 | `libretro-nestopia` (Arch Linux ARM) |
| Famicom Disk System | `FDS` | `.fds` | Nestopia UE | GPL-2.0 | the same |
| Nintendo 64 | `N64` | `.z64` `.n64` `.v64` | Mupen64Plus-Next (GLideN64, OpenGL ES 3) | GPL-2.0 | `libretro-mupen64plus-next-nibos`, pinned 8623e49, three patches |
| Mega Drive | `MD` | `.md` `.gen` `.bin` `.smd` | PicoDrive (BlastEm the other choice) | **Non-commercial** (PicoDrive licence); BlastEm GPL-3.0 | `libretro-picodrive`, pinned 1890c29; `libretro-blastem` (Arch Linux ARM) |
| Mega-CD / Sega CD | `SEGACD` | `.chd` `.cue` (+ its tracks) `.iso` `.m3u` | PicoDrive | **Non-commercial** (PicoDrive licence) | `libretro-picodrive`, pinned 1890c29 |
| 32X | `32X` | `.32x` | PicoDrive | **Non-commercial** (PicoDrive licence) | the same |
| Pico | `PICO` | `.md` `.bin` | PicoDrive | **Non-commercial** (PicoDrive licence) | the same |
| Game Gear | `GG` | `.gg` | Gearsystem | GPL-3.0 | `libretro-gearsystem`, pinned 66fe790 |
| Master System | `SMS` | `.sms` | Gearsystem | GPL-3.0 | the same |
| SG-1000 | `SG1000` | `.sg` | Gearsystem | GPL-3.0 | the same |
| Atari Lynx | `LYNX` | `.lnx` | Handy | Zlib | `libretro-handy`, pinned bc55d46 |
| PC Engine | `PCE` | `.pce` | Beetle PCE Fast | GPL-2.0 | `libretro-beetle-pce-fast-nibos`, pinned 4eee99c, patched |
| PC Engine CD | `PCECD` | `.cue` (+ its tracks) `.chd` | Beetle PCE Fast | GPL-2.0 | the same |
| PC Engine SuperGrafx | `SGFX` | `.sgx` `.pce` | Beetle SuperGrafx | GPL-2.0 | `libretro-beetle-supergrafx-nibos`, pinned 9c11dcd, patched |
| PC-FX | `PCFX` | `.chd` `.cue` (+ its tracks) `.m3u` | Beetle PC-FX | GPL-2.0 | `libretro-beetle-pcfx`, pinned c1650ba, patched |
| Neo Geo CD | `NEOCD` | `.chd` `.cue` (+ its tracks) | NeoCD | **Non-commercial** (its Z80; the rest LGPL-3.0, GPL-2.0-or-later, MIT) | `libretro-neocd`, pinned b1e04c7 |
| Neo Geo Pocket (Color) | `NGP` | `.ngp` `.ngc` | Beetle NeoPop | GPL-2.0 | `libretro-beetle-ngp`, pinned a50d5ac |
| WonderSwan (Color) | `WS` | `.ws` `.wsc` | Beetle Cygne | GPL-2.0 | `libretro-beetle-wswan`, pinned 4b01295 |
| Game & Watch | `GW` | `.mgw` | gw-libretro | Zlib | `libretro-gw`, pinned 91d599b |
| PlayStation | `PS` | `.chd` `.cue` (+ tracks) `.pbp` `.m3u` | PCSX ReARMed | GPL-2.0 | `libretro-pcsx-rearmed-nibos`, pinned c881679 |
| PSP | `PSP` | `.iso` `.cso` `.chd` `.pbp` | PPSSPP | GPL-2.0-or-later | `libretro-ppsspp-nibos`, release v1.20.4 |
| PICO-8 | `PICO8` | `.p8.png` `.p8` | FAKE-08 | MIT | `libretro-fake08`, pinned 814991a, two patches |
| TIC-80 | `TIC80` | `.tic` | TIC-80 | MIT | `libretro-tic80`, pinned v1.4.1 (b3dbd59), one patch |
| WASM-4 | `WASM4` | `.wasm` | WASM-4 (with wasm3) | ISC; wasm3 MIT | `libretro-wasm4`, pinned a79314d |
| Arduboy | `ARDUBOY` | `.hex` `.arduboy` | Ardens | MIT | `libretro-ardens`, pinned v0.25.15 (5653e15), three patches |
| Arcade | `ARCADE` | a set: `.zip` `.7z` | FinalBurn Neo | **Non-commercial** (FB Neo licence) | `libretro-fbneo`, pinned d15071a |
| Virtual Boy | `VB` | `.vb` `.vboy` | Beetle VB | GPL-2.0 | `libretro-beetle-vb`, pinned 3d8052c |
| Pokémon Mini | `POKE` | `.min` | PokeMini | GPL-3.0 | `libretro-pokemini`, pinned 132111b |
| Watara Supervision | `SUPERVISION` | `.sv` `.bin` | Potator | Public domain (Unlicense) | `libretro-potator`, pinned 227c5f6 |
| Atari 2600 | `A2600` | `.a26` `.bin` | Stella | GPL-2.0-or-later | `libretro-stella`, pinned c4016ea (Stella 7.0c) |
| Atari 7800 | `A7800` | `.a78` `.bin` | ProSystem | GPL-2.0-or-later | `libretro-prosystem`, pinned 8a88014, patched |
| ColecoVision | `COLECO` | `.col` `.rom` `.bin` | Gearcoleco | GPL-3.0 | `libretro-gearcoleco`, pinned c6412a6 |
| Intellivision | `INTV` | `.int` `.bin` `.rom` | FreeIntv | GPL-2.0-or-later | `libretro-freeintv`, pinned 23fdc03 |
| Vectrex | `VECTREX` | `.vec` `.gam` `.bin` | vecx | GPL-3.0; **non-commercial** as built (the Vectrex's system ROM is in it) | `libretro-vecx`, pinned dccff54 |
| Dreamcast | `DREAMCAST` | `.chd` `.gdi` (+ its tracks) `.cue` (+ tracks) `.cdi` `.m3u` | Flycast | GPL-2.0 | `libretro-flycast` (Arch Linux ARM) |
| Saturn | `SATURN` | `.chd` `.cue` (+ its tracks) `.m3u` | Yabause or YabaSanshiro: **held back, too slow on the RG DS+; their `nibcase-` packages aren't built** | GPL-2.0-or-later, both (YabaSanshiro's tree also holds an EULA file: its notes) | `libretro-yabause` (Arch Linux ARM); `libretro-yabasanshiro`, pinned 10f50ef |

Each core has a small package of nibcase's, `nibcase-<core>` (`nibcase-snes9x`,
`nibcase-nestopia`, `nibcase-blastem`, `nibcase-gearsystem`, `nibcase-handy`, `nibcase-gw`,
`nibcase-beetle-pce-fast`, `nibcase-beetle-ngp`, `nibcase-beetle-wswan`,
`nibcase-pcsx-rearmed`, `nibcase-ppsspp`, `nibcase-fbneo`, `nibcase-picodrive`,
`nibcase-beetle-vb`, `nibcase-pokemini`, `nibcase-potator`, `nibcase-stella`,
`nibcase-prosystem`, `nibcase-gearcoleco`, `nibcase-freeintv`, `nibcase-vecx`,
`nibcase-beetle-supergrafx`, `nibcase-beetle-pcfx`, `nibcase-neocd`, `nibcase-flycast`,
`nibcase-yabause`, `nibcase-yabasanshiro`, `nibcase-mupen64plus-next`, `nibcase-fake08`,
`nibcase-tic80`, `nibcase-wasm4`, `nibcase-ardens`), which depends on the core's and registers it with DSlot: an alpm hook
runs `nibcase-test --sync`, which asks the installed core for its options and writes
`/usr/share/dslot/emulators/nibcase-<core>.toml`, with one `[systems]` entry for each system the
core plays. Pinned cores are built from `packaging/cores/<core>/PKGBUILD`. The frontend never
contains a core.

**Licences.** nibcase is MIT; each core keeps its own. **Snes9x, FinalBurn Neo and PicoDrive
are non-commercial**: none may be part of any commercial distribution, and FinalBurn Neo's
licence also forbids asking for donations for a project that uses its source.
**vecx is non-commercial too, as built**: its code is GPL-3.0, but the Vectrex's system ROM
(with Mine Storm) is compiled into it, and that ROM's rights holder, Smith Engineering, allowed
only not-for-profit copies (`packaging/cores/vecx/README.md` has the source of that).
**NeoCD is non-commercial too**: its own code is
LGPL-3.0, but the Z80 it is built with (`src/3rdparty/z80/z80.cpp`, Juergen Buchmueller's) is
"freeware for non-commercial purposes", and its YM2610 is MAME's `fm.c` (GPL-2.0-or-later by its
header file); the package installs both licence texts. Every other core
listed is free (GPL-2.0, GPL-3.0, MIT or Zlib; Potator is in the public domain, by the Unlicense)
and may be distributed with the usual obligations (the core's source for the GPL ones).

**`.chd` and `.cue`** belong to PC Engine CD, Mega-CD and PlayStation, and `.chd` and `.pbp` to
the PSP too, and `.chd`, `.cue` and `.m3u` to the Dreamcast: the folder decides which, as it
does for the PC-FX's and the Neo Geo CD's discs, and for a SuperGrafx card named `.pce` (`.gdi`
and `.cdi` are the Dreamcast's alone). A Pico cart is a Mega Drive dump, known by its folder too,
and a Supervision cart named `.bin` is the Supervision's only in `SUPERVISION` (a `.bin`
anywhere else is a Mega Drive cart).
So is an Atari 2600 or 7800 cart named `.bin`: in `Roms/A2600` or `Roms/A7800` it is theirs,
anywhere else the Mega Drive's; `.a26` and `.a78` are theirs wherever they are.
`.bin` and `.rom` are ColecoVision's, Intellivision's and Vectrex's as well, by the folder.
An `.arduboy` is a zip itself, which the core opens (nibcase unpacks only `.zip`).
A PICO-8 picture cart has two extensions, `.p8.png`, and is known by both together: no other
`.png` is a game.

**PicoDrive** is the Mega Drive's default (its description's priority 90, BlastEm's 80): on the
RG DS+ it takes about half BlastEm's time a frame (Sonic 5.5 ms against 9.7, BlastEm now and then
over 16.7). BlastEm, the more accurate, is a game's other choice in DSlot's Emulator row. PicoDrive
plays the Master System, Game Gear and SG-1000 too, second to Gearsystem (100), which has half a
frame to spare there and is the more accurate. It is the only core for the Mega-CD (the
BIOS is the player's own, the discs' region's: `bios_CD_U.bin`, `bios_CD_E.bin` or
`bios_CD_J.bin`; nibcase names them rather than start without one), the 32X (its SH-2s through
the core's recompiler) and the Pico.

**RetroAchievements** (Casual) are earned for SNES, NES, Mega Drive, Game Gear, Lynx and
PlayStation, the systems checked on the device, and the PSP, whose memory map was checked but not
yet a game's placard; [RetroAchievements](retroachievements.md) says how,
and what the others wait for.

## BIOS

BIOS files are the player's own; none is distributed. Put them in `BIOS/` at the root of either
card (`/mnt/roms/BIOS` or the second card's); nibcase uses the card that has the file, and
`--bios DIR` overrides the search.

| File | For | Required | MD5 | Notes |
|---|---|---|---|---|
| `lynxboot.img` | Atari Lynx | Yes | `fcd403db69f54290b51035d82f835e7b` | Exactly 512 bytes. |
| `syscard3.pce` | PC Engine CD | Yes | `38179df8f4ac870017db21ebcbf53114` (262,144 bytes) | A copy with a 512-byte copier header (262,656 bytes, md5 `ff1a674273fe3540ccef576376407d1d`) works as it is: the core skips the header. Never strip the player's file. |
| `disksys.rom` | Famicom Disk System | Yes | `ca30b50f880eb660a320674ed365ef7a` | 8,192 bytes. |
| `colecovision.rom` | ColecoVision | Yes | `2c66f5911e5b42b8ebe113403548eee7` | 8,192 bytes. |
| `exec.bin` | Intellivision | Yes, with `grom.bin` | `62e761035cb657903761800f4437b8af` | The Executive ROM. |
| `grom.bin` | Intellivision | Yes, with `exec.bin` | `0cd5946c6473e42e8e4c2137785e427f` | The Graphics ROM. Both on the same card; named in capitals (`EXEC.BIN`, `GROM.BIN`) they are found too. |
| `pcfx.rom` | PC-FX | Yes | `08e36edbea28a017f79f8d4f7ff9b6d7` | v1.00, 1,048,576 bytes. |
| any name, in `BIOS/neocd/` | Neo Geo CD | Yes, one | by contents: see below | `neocd_z.rom`, `neocd_f.rom`, `neocd_t.rom` and the others the Neo Geo CD's notes list. |
| `scph5501.bin` | PlayStation | No (recommended) | `490f666e1afb15b7362b406ed1cea246` | Without any PlayStation BIOS the core's own (HLE) plays most games, and the menu says which file to add. |
| `scph1001.bin` | PlayStation | No | `924e392ed05558ffdb115408c263dccf` | |
| `scph7001.bin` | PlayStation | No | `1e68c231d0896b7eadcad1d7d8e76129` | |
| `scph101.bin` | PlayStation | No | `6e3735ff4c7dc899ee98981385f6f3d0` | |
| `PSXONPSP660.bin` | PlayStation | No | `c53ca5908936d412331790f4426c6c33` | |
| `bios.min` | Pokémon Mini | No | `1e4fb124a3a886865acb574f388c803d` | Without it the core's own free BIOS (FreeBIOS) plays, and the menu says which file to add. |
| `7800 BIOS (U).rom` | Atari 7800 | No | `0763f1ffb006ddbe32e52d497ee848ae` | Not needed and not looked for by nibcase: the core loads it when it is in the first card's `BIOS/` (`7800 BIOS (E).rom` for a PAL cart) and starts the cart directly when it isn't. Not tried here. |
| `dc_boot.bin` | Dreamcast | No | `e10c53c2f8b90bab96ead2d368858623` | In `BIOS/dc/` (as Flycast's own documentation lays it out) or `BIOS/`. Without it the core's own (HLE) starts the game directly, and the menu says which file to add. |
| `saturn_bios.bin` | Saturn | Yabause: no (recommended). YabaSanshiro: yes, one of these three | `af5828fdff51384f99b3c4926be27762` | The name and checksum libretro's Yabause and YabaSanshiro pages give; both cores look for it first, and take a BIOS of any region under it. |
| `sega_101.bin` | Saturn | the same | `85ec9ca47d8f6807718151cbcca8b964` | Japanese BIOS; the name and checksum of libretro's Beetle Saturn page. Both cores look for it second. |
| `mpr-17933.bin` | Saturn | the same | `3240872c70984b6cbfda1586cab68dbe` | US and European BIOS; Beetle Saturn's page. Both cores look for it third. |

A system whose BIOS is required doesn't start without it, and says which file is missing and
where it looked; the Intellivision, which needs two, names each one missing. Checksums are
libretro's documentation's (the Handy, Beetle PCE Fast, Beetle PC-FX, PCSX ReARMed, PokeMini,
ProSystem and Flycast pages; Gearcoleco's and FreeIntv's for `colecovision.rom`, `exec.bin` and
`grom.bin`) and, for `disksys.rom`, the player's checked file.

## Notes by system

### SNES, NES, Mega Drive, Game Gear, Master System, SG-1000, Lynx, PC Engine, Neo Geo Pocket

Ordinary cartridges with the standard pad. NES starts with Nestopia's composite filter off, so
the game's own pixels are scaled by whole steps; the filter stays a core option. Lynx games made
to be held upright are turned upright (the core says so through libretro's rotation).

### WonderSwan

Some games are played holding the console upright. A game says so in its footer (bit 0 of the
byte 4 from the end; WSdev wiki, "ROM header"), and nibcase reads it before the core loads the
game (Beetle Cygne reads its Display Rotation only then): upright games start in Portrait,
filling more of the panel (144 x 224 at 3x), the others in Landscape. The game's Display Rotation
setting, at the game's or the console's level, overrides it.

### PC Engine CD

`.cue` with its `.bin` tracks (DSlot hides the tracks) or `.chd`; never zipped. Needs
`syscard3.pce`. Checked on the DS+ with the player's headed System Card and HuC's CD example.

### Famicom Disk System

`.fds` disk images; needs `disksys.rom`. Registered and its BIOS check tested; not yet played
(no free Disk System homebrew was found).

### Game & Watch

gw-libretro plays MADrigal's simulators converted to `.mgw`; the player supplies them. The core
draws a photograph of the whole unit with its LCDs live inside (`crates/nibcase/src/unit.rs`):

- **Whole unit (default).** A unit that opens on a hinge is cut at the hinge, lid on the top
  panel and body on the bottom, at one scale, meeting across the gap between the panels: Donkey
  Kong, Donkey Kong II, Mario Bros. and Lifeboat (Multi Screen; Mario Bros. and Lifeboat open like
  a book, left page on top), the five Panorama Screen units, and Penguin Land (two consoles side
  by side). Every other unit is drawn whole on the top panel, smoothly scaled to fit, with touch
  buttons on the bottom panel.
- **Screen only** (the Show setting). Units with one LCD are zoomed by the core itself (its Zoom
  key, reached by a number of Selects measured for each unit); the five units with two LCDs have
  them cut out, one per panel. **LCD in Screen only: Brighter** (default) lifts each LCD so its
  pale background is near white, a gain measured once per unit that keeps the segments dark; or
  As photographed.
- **Controls.** The D-pad, A and B are the unit's own controls (which ones a unit uses varies).
  **Select** moves the core's pointing hand to the unit's next key (Game A, Game B, Time, then the
  unit's others such as ACL and Zoom) and **Start** presses it. The touch buttons under a whole
  unit do the same (Next key, Press), and on Nintendo's units, whose keys come in that order, Game
  A / Game B / Time are one tap each, from the hand put away. The Play page lists the controls.
  Taps on a unit's painted buttons reach the core but these conversions ignore them.
- **Saves.** The core keeps no save states, so a game starts afresh; its 777 bytes of battery
  memory are kept as the game's `.srm`.

Hinge positions, LCD rectangles and Zoom places are measured per unit (name and frame size); a
different conversion of a unit is drawn whole, never cut wrongly.

### PlayStation

- **Discs:** `.chd`, `.cue` with its `.bin` tracks, `.pbp`; never zipped. A game of several discs
  is an `.m3u` listing them, one file name a line, beside them:

  ```
  Game (USA) (Disc 1).chd
  Game (USA) (Disc 2).chd
  ```

  It gets a **Disc** row on the Play page: A or Left / Right puts the next or previous disc in the
  drive (through libretro's disk control). DSlot shows the `.m3u` and hides the discs it lists.
- **Memory cards:** card 1 is the game's own, its battery memory, kept as `<game>.srm` in the
  game's saves folder; card 2 is the core's shared card, also in that folder.
- **BIOS:** optional (table above); without one the core's HLE BIOS plays, with a note in the menu.
- **Controller:** the Controller setting, **Digital pad** (default) or **DualShock**, the stick as
  the left analog stick, per game or for every PlayStation game, plugged again when changed. The
  DS+ has one stick.
- **Screen:** fitted at the television's 4:3 and smoothly scaled by default, since games change
  resolution (320 x 240, 512 x 240, 640 x 480) and their pixels aren't square. The bottom panel is
  blank in play.
- **Performance:** with Gran Turismo on the DS+ most frames take about 2 ms, but the 99th
  percentile is about 14.7 ms: occasional frames cost nearly a whole frame. Not yet profiled
  (disc reads and recompiling are suspected); a race not yet measured. Enhanced resolution is
  left off until this is understood. See [validation](validation.md).

### Atari 2600

- **Carts:** `.a26`, or `.bin` in `Roms/A2600`; not zipped (Stella goes by the file's name
  and refuses a cart handed over from a zip). No BIOS. The core knows a cart's
  hardware (its bank switching, its controllers, its television standard) from its bytes and
  its own list of games.
- **The console's switches** are on the DS+'s buttons, and the Play page lists them: Select is
  Game Select and Start is Game Reset; L and R set the left and right difficulty switches to A,
  L2 and R2 to B; X sets the TV type switch to Color and Y to Black & white. Stella has the TV
  type on L3 and R3, which the DS+ doesn't have, so nibcase moves it (`layout.rs`, by the names
  the core gives: "Color", "Black/White"); Y was the Booster Grip's second button, which gives
  way. B is Fire; A is the Booster Grip's trigger.
- **Paddles:** the core recognises a paddle game and plugs paddles itself. Left and Right turn
  the paddle (the core's Paddle joypad sensitivity option sets how fast) and B is its button;
  the core also reads the stick's own position for the paddle (Paddle analog sensitivity),
  which nibcase gives every core. With Stick as D-pad on, as it is by default, the stick does
  both at once: turn it off for the stick's position alone. Nothing was built for paddles, and
  none of this was tried: no free paddle game was at hand.
- **Screen:** Aspect is **Console TV shape** by default and Scale **Integer**. The 2600 draws
  160 pixels a line, each about twice as wide as it is tall, so square pixels would make the
  picture taller than wide. The core's shape (Stella 7.0c, with TV effects off) is two wide for
  each pixel, 320 : 228 for a whole NTSC frame; by whole steps that is 6 x 3 panel pixels for
  each of the game's, 960 x 684, every column and line the same. That is about a sixth wider
  than a television drew it (12 : 7 a pixel); the core's **NTSC aspect %** option at 86 (PAL:
  104) gives the television's width, 826 x 684, with columns of 5 or 6 panel pixels. Fit would
  fill the panel's height at 3.37 rows a line, uneven without smoothing, and 2600 pictures are
  bands a line or two tall.
- **TV effects** (Blargg's composite, S-Video and RGB filters) and **Phosphor mode** stay the
  core's options; TV effects are off by the core's own default, so the game's pixels are scaled
  as they are. With a filter on the core draws a wider frame (568 x 228) and reports a
  narrower shape.
- **Saves:** states; a 2600 cart has no battery memory.

### Atari 7800

- **Carts:** `.a78` (the dump with its 128-byte header, which tells the core the cart's
  hardware and controllers), or `.bin` in `Roms/A7800`, or zipped. A cart without a header is
  looked up in the core's own list.
- **BIOS:** not needed (table above).
- **Buttons:** B and A are the pad's left and right buttons, Start is Pause, Select is Select,
  X is Reset, and L and R the left and right difficulty switches, as ProSystem has them; the
  Play page lists them. 2600 carts aren't played by this core: they belong in `Roms/A2600`.
- **Screen:** 320 x 223 (NTSC), by whole steps with square pixels like the other cartridges:
  960 x 669. On a television the picture is 4:3, about 7% narrower; Console TV shape gives that
  (892 x 669), with uneven columns in the 7800's 320-wide modes.
- **Saves:** states; the core offers no battery memory.

### Nintendo 64

Not yet run on the RG DS+: what follows was checked in an aarch64 VM on Mesa's software drivers
([validation](validation.md)). Its speed on the device isn't known.

- **Games:** a cart's dump as `.z64` (the cart's own byte order), `.n64` (each word reversed) or
  `.v64` (each pair swapped), or a `.zip` of one; the core reads all three.
- **No BIOS.** The core's 64DD (a libretro subsystem, which would need the drive's IPL ROM)
  isn't offered.
- **The core:** Mupen64Plus-Next built pinned for OpenGL ES 3 (`packaging/cores/mupen64plus-next`):
  GLideN64 draws, the aarch64 recompiler runs the CPU, the RSP is HLE (or cxd4's, the RSP Mode
  option). Arch Linux ARM's package is built for desktop OpenGL, which the DS+'s GPU doesn't
  make. Angrylion's software renderer and paraLLEl-RSP are left out of the build for their
  licences (the package's README says which).
- **The GPU:** the second core that draws with it, on PPSSPP's path with no change: it asks for
  an OpenGL ES 3.0 context with a depth buffer and no stencil, its origin at the bottom left.
- **Screen:** drawn at the core's 4:3 Resolution, 640 x 480 by default (most games' own picture
  is 320 x 240), fitted to the panel at the TV's shape, which is the panel's, and smoothed: Scale
  is Fit and Aspect is TV by default, since by whole steps 640 x 480 would stay at 1x. The core's
  own 16:9 choices are the options' to make.
- **Controls** (the Buttons page moves each):

  | RG DS+ | Nintendo 64 | |
  |---|---|---|
  | Stick | Control Stick | Stick as D-pad is off by default |
  | D-pad | D-pad | |
  | B | A | the lower of the two, as on the pad |
  | Y | B | to its left, as on the pad |
  | X | C-Up | |
  | A | C-Down | |
  | L2 | C-Left | the pair most used as a camera's left and right |
  | R2 | C-Right | |
  | L | Z | the trigger under the stick hand |
  | R | R | |
  | Select | L | few games use it |
  | Start | Start | |

  The N64 pad has ten buttons and a stick besides its D-pad and Start; the DS+ has one stick, so
  the C buttons can't be the right stick, the core's own place for them. nibcase turns the
  core's Independent C-button Controls on (`HANDHELD_DEFAULTS`), which gives every N64 button a
  button of its own, and lays them out by their names (`layout.rs`). With that option turned
  off the core's own layout plays: C buttons on the face buttons while R2 is held.
- **Saves:** EEPROM, SRAM, flash RAM and the first pad's memory pak in one `.srm`. A state is
  about 16.8 MB. The core refuses a state before its first frame, so nibcase runs one frame
  before resuming.
- **The patch** (`0001-rdp-24-bit-command-registers.patch`): the CPU reads the RDP's command
  registers 24 bits wide, as the console's are. Without it a program that sends its own lists
  to the RDP and waits for it to reach the end of each stopped after the first (the N64NICCC
  demo, a black picture). Games that draw through the RSP were not affected.
- **Two more, in GLideN64, for lists sent straight to the RDP** (a game's too, with RSP
  Plugin `cxd4`; not with the default HLE RSP):
  `0002-rdp-list-before-first-vi.patch` reads the picture's size before a list sent straight
  to the RDP when it has not been read; a program that draws one picture before the first
  vertical interrupt and stops showed its background alone.
  `0003-rdp-triangle-edges.patch` builds a raw RDP triangle from its edges as the RDP walks
  them; triangles with a flat top or bottom lost a part and lines came out as large triangles.
- **Hidden options** (`HIDDEN_OPTIONS`): the paks of pads two to four (one player), and the
  Threaded Renderer, which draws from a thread of the core's own and crashed in the VM. Rumble
  isn't passed on (nibcase has no rumble interface for cores), so the Rumble Pak choice of the
  first pad's pak does nothing.
- **RetroAchievements:** not earned yet. [RetroAchievements](retroachievements.md) says what
  was checked and what is missing (nibkit's console list has no Nintendo 64).

### PSP

- **Games:** a UMD as `.iso`, `.cso` (compressed) or `.chd` (`chdman createdvd`), or a PSN
  download's `EBOOT.PBP`, on its own or in a folder of its own (`Roms/PSP/<Game>/EBOOT.PBP`, which
  DSlot names after the folder). Never zipped.
- **No BIOS.** The core implements the PSP's firmware itself. Its own files (its fonts, the PSP's
  fonts, its compatibility list) come with the core's package and are linked into a system folder
  of nibcase's, `~/.local/share/nibcase/PSP/PPSSPP/`, made again if a link is missing.
- **Saves:** the game's memory stick is its saves folder: `PSP/SAVEDATA/` there, beside its states.
- **The GPU:** the only core that draws with it. nibcase makes it an OpenGL ES 3 context through EGL
  with no window (Mesa's surfaceless platform), current only while the core runs, and a framebuffer
  as large as the core's largest frame (it grows with the Rendering Resolution). The player draws
  the frames from the GPU: the core's context is made in the share group of the top panel's
  renderer's, and each frame is copied on the GPU (a framebuffer blit, after a fence) into the
  panel's texture; it is read back only for a picture of it (the pause screen, a state's
  thumbnail). (A dma-buf exported to SDL's display, as first done, made the display controller's
  driver map every frame's buffer and fail to; after many launches every import failed and the
  games drew white until a reboot.) Where that can't be done (SDL's dummy driver,
  `nibcase-test`), every frame is read back through two pixel-pack buffers, a frame late; on
  Panfrost that costs about 10 ms a frame at 1x and 38 ms at 2x.
- **Rendering Resolution:** 1x by default. 2x (960 x 544) is shown at the same size, sharper, and
  costs little in light games; heavy 3D ones (God of War) are over the frame at 1x already.
- **Screen:** 480 x 272 (480 x 270 with Crop to 16x9, the core's default) at twice its size by
  whole steps, 960 x 544, with square pixels.
- **Controls:** face buttons by position (B Cross, A Circle, Y Square, X Triangle), L, R, the
  D-pad, and the stick as the PSP's analog stick: Stick as D-pad is off by default for the PSP.
- **Defaults** that aren't the core's (`HANDHELD_DEFAULTS`): Backend OpenGL (there is no Vulkan
  context to try) and the PSP-1000's 32 MB, which every UMD game runs on, so that a state, which
  holds the PSP's memory whole, is half the size. Homebrew run as an ELF or a loose PBP gets 64 MB
  whatever the setting, and its states are over the 64 MiB nibcase keeps.
- **Copying framebuffers on the GPU:** nibcase hides OpenGL ES's copy-image extension from
  PPSSPP (`CORE_ENV`: `MESA_EXTENSION_OVERRIDE`, set before the first GL context), which Panfrost
  does on the CPU; the core then blits. A Ridge Racer 2 race went from 19.6 to 12.1 ms a frame.
- **Hidden options** (`HIDDEN_OPTIONS`): networking (ad hoc play needs a server and addresses
  nibcase can't set up), the backend and cheats (RetroAchievements refuses a game with cheats on).
  41 of the core's 76 options are shown.

### Virtual Boy

- **Picture:** the console shows each eye its own red-on-black screen. The core's defaults give
  one flat picture in the console's red: 3D mode Anaglyph with no Anaglyph preset draws the left
  eye's screen alone in the Palette's colour (Black & Red). Checked against the core's
  Side-by-side mode, whose left half it equals pixel for pixel where the eyes differ; so no
  handheld default is set. 384 x 224, twice its size by whole steps (768 x 448), square pixels.
  The other palettes (white, and others) and 3D modes (side by side, and others) stay core
  options.
- **The two panels could show the two eyes** (the core's Side-by-side mode is both, 768 x 224).
  Not built: the panels are one above the other, not one an eye.
- **Controls:** the pad has two D-pads, one under each thumb. The left is the DS+'s D-pad; A, B,
  L, R, Select and Start are the DS+'s. The right D-pad is the DS+'s stick
  (`crates/nibcase/src/layout.rs`, `STICKS`): the four face buttons can't be a second D-pad
  without taking A and B off them, which nearly every game uses, while the few that use the
  right D-pad use it as a second direction. So Stick as D-pad is off by default for the Virtual
  Boy; turned on, the stick doubles the left D-pad as everywhere else and nothing is the right
  one. The core itself puts the right D-pad on L2, R2, L3 and R3; the DS+ has no L3 or R3, so
  with the stick taking it L2 and R2 press nothing rather than half a D-pad. X is the core's
  Low-Battery Toggle (the console's low battery warning), as the core has it.
- **Hidden options** (`HIDDEN_OPTIONS`): VR (video views nibcase doesn't offer) and Right analog
  to digital (the DS+ has no right stick; nibcase makes the stick the right D-pad itself).
- **Timing:** the console's 50.27 Hz, on a 60 Hz panel.

### Pokémon Mini

- **BIOS:** optional. Without `bios.min` the core's own free BIOS plays, with a note in the menu.
- **Picture:** the core draws the 96 x 64 LCD enlarged itself, with the gaps between the LCD's
  dots (LCD Filter: Dot Matrix, the core's default). Its Video Scale is 5x here
  (`HANDHELD_DEFAULTS`; the core's own is 4x), 480 x 320, which whole steps double to 960 x 640:
  ten panel pixels an LCD dot, the most that fits, where 4x would give 768 x 512. The LCD
  Filter (Scanlines, None), LCD Mode, Palette, contrast and brightness stay core options. The
  cost of the filter and the larger picture is small on the build machine; not yet measured on
  the device ([validation](validation.md)).
- **Controls:** the D-pad, A and B; R is the console's C, L shakes it (its shock sensor), Select
  is its power button and X the core's Turbo A.
- **Rumble:** the core asks for libretro's rumble interface, which nibcase doesn't offer yet, so
  the DS+'s motor isn't driven and DSlot's Rumble setting has nothing to act on; the core's
  Controller Rumble Level is hidden. The picture still shakes (Screen Shake Level).
- **Saves:** the console's EEPROM, kept by the core itself as `<game>.eep` in the game's saves
  folder (it gives no battery memory through libretro, so there is no `.srm`).
- **Timing:** the core's 60Hz Mode (its default) runs the 72 Hz console at 60.

### Watara Supervision

The 160 x 160 LCD four times its size by whole steps (640 x 640), square pixels. The palette
(Greyscale by default; Potator's and others') and LCD Ghosting (off by default) stay core
options. A, B, Select and Start are the console's.

### ColecoVision

- **Core:** Gearcoleco (GPL-3.0), 256 x 192 shown at four times its size, the panel exactly.
  The player's `colecovision.rom` is required.
- **The controller** has a joystick, two fire buttons and a 12-key keypad, on which games are
  started and their levels chosen. The D-pad and the stick are the joystick; B and A the left
  and right fire buttons. The core puts keys 1 to 8 on Y, X, L, R, L2, R2, L3 and R3, `*` on
  Start, `#` on Select, and 9 and 0 on the left stick's Y and X axes. The DS+ has no L3 or R3
  and its stick is the joystick, so 1 to 6, `*` and `#` are on buttons, and **all twelve keys
  are touch keys on the bottom panel** (`crates/nibcase/src/keypad.rs`): Bottom screen in play
  is on by default for this system, a tap holds its key for 8 frames, and a tap beside the keys
  opens the menu as before. With the bottom panel off there are the buttons only. The stick is
  never passed to this core as an analog stick, or every push of it would be a 9 or a 0: it
  is the joystick through Stick as D-pad, and with that setting off it does nothing here. The menu's Play page lists the controls.
- **Hidden options** (`HIDDEN_OPTIONS`): the ADAM computer's (no ADAM tape or disk is
  registered, and there is no keyboard) and the spinners' (read from a mouse). The Super Action
  controller's purple and blue buttons are on a right stick, which nibcase doesn't have.

### Intellivision

- **Core:** FreeIntv (GPL-2.0-or-later), 352 x 224 shown at twice its size by whole steps (Fit
  fills the panel's height). The player's `exec.bin` and `grom.bin` are both required; the
  core would start without them and halt, so nibcase names the missing ones instead.
- **The disc** has 16 directions: the stick gives all of them (Stick as D-pad is off by default
  for this system), the D-pad eight.
- **The keypad** is the core's own: hold L or R and a small keypad is drawn over the game; the
  D-pad moves along it and A presses the key. X presses the last key again, L2 is Clear, R2 is
  Enter. A, B and Y are the left, right and top action buttons; Start pauses; Select swaps
  the left and right controllers (some games are played on the left one). The Play page lists
  them.
- **Touch keys aren't built.** The core reads Clear and Enter from L2 and R2, 0 and 5 from L3
  and R3, and 1 to 9 from the right stick's direction; `Core::run` passes one stick, the left.
  A touch keypad like the ColecoVision's needs a second pair of axes through `Core::run` and
  `input_state` (index 1), and a `keypad::Send` for a direction: about 40 lines and a test. The
  core's own second way, a keypad drawn beside the game and pressed with a pointer, is hidden
  (`freeintv_multiscreen_overlay`): it is on the top panel, which isn't the touch one.
- The Intellivoice is emulated by the core; the ECS isn't. The printed overlays that named
  each game's keys aren't drawn.

### Vectrex

- **Core:** vecx (GPL-3.0; **non-commercial as built**, the system ROM with Mine Storm being
  compiled in, see Licences above). No BIOS file is needed. A cart the system ROM doesn't
  accept starts Mine Storm.
- **The picture** is lines on an upright tube, 33:41. The core draws them with the GPU, through
  the OpenGL ES 3 context nibcase gives PPSSPP too, at 618 x 768 (`HANDHELD_DEFAULTS`:
  `vecx_res_hw`; the core's default is 824 x 1024), so it is drawn at the panel's 768 rows and
  shown as drawn: Scale is Fit by default for this system, in the picture's own shape, with
  smooth scaling should the size be changed. Hardware Rendering: Software draws thin lines
  without glow on the CPU at 660 x 820 (`vecx_res_multi` 2), scaled down to fit.
- **Controls:** the stick is the Vectrex's analog stick (Stick as D-pad is off by default for
  this system); the D-pad is the stick at full tilt. A, B, X and Y are buttons 1 to 4.
- **Overlays**, the coloured sheets over the tube that came with each game, aren't drawn.
  They would be pictures the player supplies (none is free to distribute), blended over the
  top panel after the game's frame.

### Dreamcast

- **Discs:** `.chd`, `.gdi` with its tracks (`.bin`, `.raw`), `.cue` with its tracks, `.cdi`;
  never zipped. A game of several discs is an `.m3u` listing them, as the PlayStation's, and gets
  the Play page's **Disc** row.
- **BIOS:** optional (table above): `dc_boot.bin`, in `BIOS/dc/` or `BIOS/`. Without it the
  core's HLE BIOS starts the game directly, with a note in the menu. This Flycast reads no
  `dc_flash.bin`; it makes the console's flash memory itself, from its Region, Language and
  Broadcast Standard options.
- **A system folder of nibcase's.** Flycast writes beside the BIOS it reads: `dc/dc_nvmem.bin`
  (the flash memory as games left it) and `dc/data/`. So its system folder is
  `~/.local/share/nibcase/DREAMCAST/`, with the player's `dc_boot.bin` linked into `dc/`
  (`System::bios_folder`, `link_player_bios`); a card's `BIOS/` is only read. `--bios DIR` is
  given to the core as it is.
- **Memory card:** the VMU in the pad's first slot is the game's own, in its saves folder, named
  by the disc's product number (`T0001.A1.bin`): Per-Game VMUs is **VMU A1** by default here
  (`HANDHELD_DEFAULTS`; the core's default is one card for every game, in its system folder). A
  rumble pack sits in the second slot. The VMU's own screen can be drawn over the picture (the
  core's VMU Screen 1 options); it isn't on the bottom panel yet.
- **The pad is plugged with every port named** (`System::ports_to_name`, `Core::plug_one_pad`):
  Flycast gives the first pad its memory card and rumble pack only once it has been told what is
  in all four ports, the standard pad in the first and nothing in the others. Until nibcase did,
  a game had no memory card at all.
- **The GPU:** the second core that draws with it. It asks for an OpenGL ES 3 context
  (`RETRO_HW_CONTEXT_OPENGLES3`, version 3.0) with depth and stencil, its frames the GL way up:
  what the path built for PPSSPP makes. Mesa's EGL and GLES libraries now stay loaded once a
  core has had a context: Flycast's static destructors delete its buffers when its library is
  closed, after the context has gone, and crashed in an unloaded libGLdispatch.
- **Screen:** 640 x 480 (320 x 240 for some menus and 2D games) at the television's 4:3,
  fitted to the panel: 1024 x 768, smoothly scaled. Internal Resolution is the core's 640x480;
  1280x960 draws twice the pixels for the same picture.
- **Alpha Sorting:** Per-Triangle, the core's default. Per-Pixel needs OpenGL ES 3.2 (the
  RG DS+'s Mali-G52 has 3.1 on Panfrost): once the core sees the context it declares its options
  again without that choice, and nibcase then falls back to the core's default rather than
  refuse to start (a choice a core withdraws; one it never offered is still an error).
- **Threaded Rendering** is on, the core's default: the Dreamcast runs on a thread of the
  core's while `retro_run` draws. A state then continues with the same picture and the same
  sound, in frames of other lengths; with it off it continues identically (`--state-check`).
- **Controls:** face buttons by position (B the Dreamcast's A, A its B, Y its X, X its Y),
  Start, the D-pad, the stick as the analog stick (Stick as D-pad is off by default for the
  Dreamcast), L2 and R2 as the triggers. nibcase reports the triggers as buttons, and the core
  takes a pressed one as fully down.
- **Hidden options** (`HIDDEN_OPTIONS`): Per-Pixel sorting's two settings, the arcade boards'
  (service buttons, free play, coins, screen orientation, broadcast outputs), light guns, and
  the second to fourth pads' slots and VMU screens. 53 of the core's 90 options are shown.
- **Not registered:** the arcade boards Flycast also plays (NAOMI, NAOMI 2, Atomiswave,
  System SP).

### Saturn

**Held back** (measured on the RG DS+ on 2026-12-12, [validation.md](validation.md): a 3D game runs at a third to a half of full speed, so `nibcase-yabause` and `nibcase-yabasanshiro` aren't built). It may not stay: the Saturn is the hardest system here
for four Cortex-A55 cores. Two cores are registered so that they can be measured in the player;
[validation](validation.md) has what ran in the build machine and the checks still to make on
the device.

- **Discs:** `.chd`, `.cue` with its tracks; never zipped. An `.m3u` listing a game's discs is
  read by Yabause only (it gets the Disc row); YabaSanshiro reads no playlists, and nibcase
  refuses one for it rather than let it start with an empty drive. A Saturn game's discs each
  start by themselves, so playing a disc's own file loses nothing but the Disc row. A `.chd`
  of a disc with a single track didn't load in either core in the build machine, and a
  `.chd`'s last track may not play (both cores' CHD reader looks past its track list for it:
  [validation](validation.md)): where a `.chd` fails, the disc as `.cue` is read rightly.
- **Yabause** (Arch Linux ARM's `libretro-yabause`, 0.9.15): draws in software and interprets
  the Saturn's two SH-2s. It needs no BIOS: without one its emulated BIOS plays, less
  compatibly, and the menu says which file to add. Listed first, so it is what plays by default
  until the device says otherwise.
- **YabaSanshiro** (`libretro-yabasanshiro`, pinned 10f50ef, 3.4.2): draws with the GPU (it asks
  for an OpenGL ES 3.1 context with depth and stencil, which nibcase makes as it does PPSSPP's)
  and recompiles the SH-2s for AArch64. **It needs a BIOS file**: one of the three in the table
  above, or nibcase says which to add and that Yabause plays without. Its sound comes from a
  thread of its own; nibcase joins it to the frame's.
- **Licences:** both GPL-2.0-or-later by their source files. YabaSanshiro's tree also holds
  `yabause/EULA.txt`, its author's end-user licence for his own packaged builds (it forbids
  changing and redistributing them); the libretro build doesn't refer to it. Whoever
  distributes the core should read both.
- **No save states and no resume, with either core.** Both say their states are good for one
  session only (libretro's single-session quirk), so nibcase keeps none: no state can be saved
  and quitting doesn't leave a resume point. A game's progress is the Saturn's own backup
  memory: Yabause keeps it as `<game>.srm` in the game's saves folder, YabaSanshiro as
  `yabasanshiro/backup.bin` there (8 MiB).
- **Screen:** fitted at the television's 4:3 and smoothly scaled by default, as the
  PlayStation's is, since games change resolution (320 or 352 across, 224 or 240 lines, 640 or
  704 x 448 or 480 interlaced) and their pixels aren't square.
- **Controller:** the Saturn pad on the DS+ as the Mega Drive's is, with the two shoulder
  buttons it adds: A, B, C on Y, B, A (left, bottom, right: the row under the thumb); X, Y, Z
  on X, L, R; the pad's L and R on L2 and R2; Start on Start. The cores' own layouts put C and Z
  on the shoulders, each core the other way round.
- **Core options left as they are.** None has a handheld default yet: those are measured on the
  device. Two to try there are YabaSanshiro's Auto-frameskip (on by default: in the build
  machine it made the core wait out each frame itself, 16.7 ms a frame whatever the game cost)
  and Yabause's Number of Threads (4 by default, the DS+'s core count).

### PICO-8

A fantasy console: there is no machine and no BIOS. Its carts are played by FAKE-08, a free
reimplementation; Lexaloffle's PICO-8 is commercial software, and nothing of it is used or
distributed.

- **Carts:** `.p8.png`, a 160 x 205 picture of the cartridge with the game in the low bits of
  its pixels, and `.p8`, the same as text; either may be zipped. A cart's name is without
  `.p8.png` or `.p8` (`systems::game_name`): `Celeste.p8.png` saves in `Saves/PICO8/Celeste/`,
  the folder DSlot names too. A `.p8` whose code is `#include`d from other files is a project's
  source and shows a black screen: export the cart from PICO-8 first.
- **Picture:** 128 x 128, six times its size by whole steps (768 x 768, the top panel's
  height), square pixels: the defaults. The core's Crop options (for carts that leave a border)
  and its Video Scale stay core options; nibcase scales, so Video Scale 1x is right.
- **Controls:** the D-pad; B (the lower face button) is PICO-8's O and A (the right one) its X,
  where a pad plugged into PICO-8 has them, so no table in `layout.rs`. Start is the cart's
  pause menu (FAKE-08's: Continue, Reset cart and a cart's own entries). Its Exit to menu leads
  to FAKE-08's cart browser, which is empty here: Menu and Quit leave the game.
- **Saves:** a game's own (`cartdata`), which the core writes into the game's saves folder as
  `cdata/<the cart's id>.p8d.txt`. **No save states and no resume point.** FAKE-08's states
  held PICO-8's memory but not the game's Lua state (its `eris` persistence has been switched
  off upstream since January 2024), so a loaded state was the old screen over a game that had
  moved on; with persistence switched back on, loading sometimes aborted the process. The
  package turns states off (`0002-libretro-no-save-states.patch`: the core reports a state
  size of 0), so the menu offers none and a game starts afresh, as on PICO-8.
- **The other patch** (`0001-cartdata-keep-stderr.patch`): the core wrote its cartdata by
  reopening the process's `stderr` onto the file, which closed nibcase's log for good at the
  first save.
- **Compatibility** is FAKE-08's: most carts, not all ([validation](validation.md)). Retro8
  (GPL-3.0) was built and tried beside it: two of eight carts played properly, with no save
  states either, so it isn't registered.
- **Mouse carts** aren't playable yet. For a cart that turns the mouse on, the core reads
  libretro's pointer where the frontend says it has one; nibcase's player doesn't pass the
  touch panel to cores (only `nibcase-test` taps), so such a cart sees no mouse. The bottom
  panel as that pointer is what it would take. There is no keyboard.

### TIC-80

A fantasy computer: no machine and no BIOS. The core is TIC-80's own, at its release v1.4.1.

- **Carts:** `.tic`, zipped or not. Carts written in Lua, MoonScript, Fennel, YueScript,
  JavaScript, Wren, Squirrel, Python, Janet, Scheme, Gravity, MiniScript or WebAssembly play;
  **Ruby and Forth carts don't** (the package's build leaves the two out: mruby needs rake,
  which the build machine hasn't) and show an empty screen.
- **Picture:** the core draws TIC-80's 240 x 136 inside its border, 256 x 144, and whole steps
  make that four times its size: 1024 x 576, the panel's full width, square pixels. The border
  is part of TIC-80's picture (a cart can colour it), so it stays; Crop Border (a core option)
  gives the 240 x 136 alone, the same size on the panel (960 x 544). The defaults.
- **Controls:** TIC-80's A, B, X and Y are the DS+'s B, A, Y and X (the core's own places:
  TIC-80's A is the lower button). No Start or Select: TIC-80 has none.
- **Mouse carts:** the core's Pointer Device is Left Analog here (`HANDHELD_DEFAULTS`; its own
  default is a real mouse): the stick moves the pointer, R2 is the left button, L2 the right, L
  slows it. Stick as D-pad stays on, so the stick presses the D-pad too, which a mouse cart
  doesn't mind. Mouse Cursor draws a pointer for carts that draw none. **Not tried with a stick**
  (the build machine has none). The core's other choice, Touchscreen, reads libretro's pointer:
  the bottom panel could be that, a finger on it the mouse over the whole picture, once the
  player passes touches to a core (it doesn't yet; `nibcase-test --tap` does).
- **Keyboard carts** can't be typed into.
- **Saves:** a cart's own (`pmem`, 1 KiB), which the core gives as battery memory: `<game>.srm`.
  **No save states and no resume point**: what the core serialized was that same 1 KiB, none
  of the game, so a "state" put nothing back. The package turns them off
  (`0001-libretro-no-save-states.patch`).
- **RetroAchievements:** not yet ([retroachievements.md](retroachievements.md)).

### WASM-4

A fantasy console whose carts are WebAssembly: no machine and no BIOS. The core is WASM-4's own
native runtime, with wasm3 to run the carts.

- **Picture:** 160 x 160, four times its size by whole steps (640 x 640), square pixels: the
  defaults.
- **Controls:** WASM-4's X (its first button) is A and its Z is B, as the core has them; the
  DS+'s X and Y press them too. WASM-4 has four gamepads; nibcase plays the first.
- **Sound:** the core's default is libretro's audio callback, which nibcase doesn't offer a
  core, and with it a game is silent. Its other Audio type, "normal" (samples with each frame),
  is the default here (`HANDHELD_DEFAULTS`) and the option is hidden (`HIDDEN_OPTIONS`).
- **Saves:** a cart's disk (1,024 bytes), given as battery memory: `<game>.srm`. Save states
  and the resume point work: a state is the cart's 64 KB of memory and its disk, which is all
  of a WASM-4 game but the notes sounding at that moment (the picture continues the same after
  a load; the sound differs until the game's next note).
- **Mouse carts** aren't playable yet: the core reads libretro's pointer, as a finger on the
  bottom panel could be once the player passes touches to a core.
- **RetroAchievements:** not yet ([retroachievements.md](retroachievements.md)).

### Arduboy

Real hardware, the size of a credit card: an 8-bit ATmega32U4, a 128 x 64 one-bit OLED, six
buttons. No BIOS. Played by Ardens, which simulates the Arduboy FX too.

- **Games:** `.hex` (the program, Intel HEX; not zipped: the core refuses `.hex.zip`) and `.arduboy` (a zip the core
  opens itself: the program, its FX data, its save, its details). FX games play.
- **Picture:** 128 x 64, eight times its size by whole steps: 1024 x 512, the panel's full
  width, square pixels: the defaults. The core blends the OLED's frames, so a game that
  flickers pixels for greys shows greys.
- **Controls:** the D-pad, A and B, the Arduboy's own.
- **Saves:** the EEPROM (1 KiB) as battery memory, `<game>.srm`; the core also writes the EEPROM
  and an FX game's save data to `ardens_<the game's hash>.save` in the game's saves folder when
  the game has written either. Save states and the resume point work; a state is about 100 KB
  (the machine, and the FX sectors the game has written: its save, not the chip). Loading a
  state puts the game's save back as the state has it, EEPROM and FX save, and the save files
  follow, as with the other cores' battery saves: a state from a slot, or a resume point older
  than the save files, takes the save back to its own.
- **The patches:** `0001-libretro-save-ram-is-the-eeprom.patch`: the core gave the frontend, as
  save memory, a copy of the EEPROM followed by the whole FX chip (16 MiB), made anew each time
  it was asked. nibcase asks while a game runs and keeps that memory as `.srm`: 16 MiB a game.
  It is now the EEPROM itself, which is also what RetroAchievements maps there.
  `0002-libretro-state-size-is-the-state.patch`: the core gave, as a state's size, what one
  would take had the game rewritten every sector of the FX chip, and nibcase keeps as many
  bytes as it is told: every state was 17 MB, all but 100 KB of it padding. The size is now
  that of the state. `0003-libretro-state-load-restores-the-fx-chip.patch`: loading a state
  left the FX chip as it was, so a later FX save stayed, and a state loaded over an older save
  file had its save nowhere. A load now rebuilds the chip from the state, and states list the
  whole FX save (packaging/cores/ardens/README.md).
- **Why Ardens:** it and Arduous both built and played the three `.hex` games tried the same.
  Ardens (MIT) also plays `.arduboy` packages and FX games, shows greys and keeps saves;
  Arduous (GPL-3.0) loaded no `.arduboy`. Arduous isn't registered.
- **RetroAchievements:** not yet ([retroachievements.md](retroachievements.md)).

### SuperGrafx

Beetle SuperGrafx plays a card as a SuperGrafx game when its name ends `.sgx` or its checksum is
one of the SuperGrafx's own games' (the core's list); anything else in `Roms/SGFX` plays as a
PC Engine game unless the core's Force SuperGrafx Emulation option is on. Checked with HuC's
SuperGrafx example: as `.sgx` it finds the second video chip, renamed `.pce` it does not, and
with the option on it does again. Beetle PCE Fast, the PC Engine's core, loads the `.sgx` but
has no SuperGrafx hardware (the example halts, saying so), so `.sgx` is not its file.

The core also plays ordinary PC Engine HuCards and CDs. It is registered for the SuperGrafx
alone: on the build machine it costs the same as Beetle PCE Fast for a PC Engine game, which is
no reason to offer a second core, and nothing was measured on the device. The display is the
PC Engine's (whole steps, square pixels), and so are the buttons (B is II, A is I, as the core
lays them out).

### PC-FX

Discs only: `.chd`, `.cue` with its tracks, or an `.m3u` listing a game's discs (the core reads
playlists and swaps discs through libretro's disc control, though its own description lists no
`.m3u`). `pcfx.rom` is required. The core changes resolution between a game's menus, its play
and its video (256 to 341 across), so the picture is fitted to the screen at the television's
4:3, smoothed, as the PlayStation's is.

The pad's six buttons keep their rows: III, II and I along Y, B and A, and IV, V and VI on X, L
and R (the core puts III on X and IV on Y); the pad's two mode switches are L2 and R2.

### Neo Geo CD

**The BIOS.** NeoCD looks in a `neocd` folder in the system folder and knows a BIOS by its
contents, whatever its name. Put your console's in `BIOS/neocd/` on either card: the CDZ's
(`neocd_z.rom`; `neocd.bin` in MAME), the front loader's (`neocd_f.rom`, `front-sp1.bin`) or the
top loader's (`neocd_t.rom`, `top-sp1.bin`), or the SMKDAN version of one (`neocd_sz.rom`,
`neocd_sf.rom`, `neocd_st.rom`). One of those names loose in `BIOS/` is found too. nibcase
never writes to that folder: the core's system folder is nibcase's own
(`~/.local/share/nibcase/NEOCD/`), with links to the files found, and the core keeps the
console's memory card (`neocd.srm`) beside the links. With several BIOSes the core's BIOS
Select option chooses; the option exists only once the core has found one, so it is not in the
description DSlot reads. The Universe BIOS is not asked for: RetroAchievements rules it out.

At the pinned commit the core has a built-in replacement BIOS, which it calls incomplete, and
falls back to it when it finds no file. nibcase still asks for a real one and doesn't start
without (a state made on one doesn't load on the other). A file that isn't a BIOS (the wrong
contents) is passed over by the core, which then plays on its built-in one.

**Loading.** The console's single-speed drive made for long waits. The core's Skip CD Loading
(it fast-forwards the loading screens) is on as it comes, and nibcase leaves it so. Its CD
Speed Hack (the BIOS's wait for the drive stops the 68000 instead of spinning it; meant for
slow machines) is off as it comes and stays off until it is measured on the device.
RetroAchievements has a rule against neither.

**Display.** 304 x 224 (the core leaves 8 of the console's 320 columns off each side; its
Horizontal Overscan option), at the 4:3 of the television, as the arcade Neo Geo: nibcase asks the core for its 4:3 shape rather than square
pixels. Buttons are the core's: the pad's A, B, C and D on B, A, Y and X.

## What every system shares

- **The menu** is nibkit's, as in DSlot, inkdot and DSperate: Play, States, Game, the console's
  defaults, System, and on nibOS Connections (nibkit's ready-made page: Wi-Fi and Bluetooth on or
  off, paired devices connected or disconnected with one press). **States** has the resume point as its own tile at the left, labelled with
  when it was written, then six numbered slots with their times; the page opens on slot 1, Left
  reaches the resume tile, and it can be loaded but never saved over.
- **Buttons:** Back opens and closes the menu; Menu saves and quits; Menu + R / L quick save and
  load; Menu + Select fast-forwards while held; Menu + volume is nibOS's brightness.
- **A game's saves folder is the game's, not the core's.** Every core that plays a system uses
  `Saves/<folder>/<game>/`, and the player may switch cores. Another core's resume state is moved
  aside to `<game>.auto-<core>.state` and comes back when that core plays again; a battery save of
  another size is loaded as far as it fits, the original kept as `<game>.srm.<size>.bak`; battery
  memory a core shows only after its first frame is loaded then, and never written before it is
  loaded. Cores without save states (gw-libretro) quit cleanly without a resume state.
- **Settings** have three levels (game, console, default) with the "Use …" rule; options a core's
  description declares live in DSlot's settings, the rest in nibcase's own file. A game's own
  defaults (a WonderSwan game's orientation) sit below any level the player set.
