# Systems, cores and BIOS

What nibcase plays, through which core, under which licence, and what the player supplies. The
table in `crates/nibcase-libretro/src/systems.rs` is the source of truth; this page explains it.
To add a system or a core, see [adding a core](adding-a-core.md).

## The systems

Folders are the stock OS's names, under `Roms/` on either card; saves go in
`Saves/<folder>/<game>/` on the game's card. Cartridge systems also take a `.zip` holding one
game; disc systems never do.

| System | Folder | Files | Core | Core licence | Core package |
|---|---|---|---|---|---|
| SNES | `SFC` | `.sfc` `.smc` | Snes9x | **Non-commercial** (Snes9x licence) | `libretro-snes9x` (Arch Linux ARM) |
| NES | `FC` | `.nes` `.unf` `.unif` | Nestopia UE | GPL-2.0 | `libretro-nestopia` (Arch Linux ARM) |
| Famicom Disk System | `FDS` | `.fds` | Nestopia UE | GPL-2.0 | the same |
| Mega Drive | `MD` | `.md` `.gen` `.bin` `.smd` | PicoDrive (BlastEm the other choice) | **Non-commercial** (PicoDrive licence); BlastEm GPL-3.0 | `libretro-picodrive`, pinned 1890c29; `libretro-blastem` (Arch Linux ARM) |
| Mega-CD / Sega CD | `SEGACD` | `.chd` `.cue` (+ its tracks) `.iso` `.m3u` | PicoDrive | **Non-commercial** (PicoDrive licence) | `libretro-picodrive`, pinned 1890c29 |
| 32X | `32X` | `.32x` | PicoDrive | **Non-commercial** (PicoDrive licence) | the same |
| Pico | `PICO` | `.md` `.bin` | PicoDrive | **Non-commercial** (PicoDrive licence) | the same |
| Game Gear | `GG` | `.gg` | Gearsystem | GPL-3.0 | `libretro-gearsystem`, pinned 66fe790 |
| Master System | `SMS` | `.sms` | Gearsystem | GPL-3.0 | the same |
| SG-1000 | `SG1000` | `.sg` | Gearsystem | GPL-3.0 | the same |
| Atari Lynx | `LYNX` | `.lnx` | Handy | Zlib | `libretro-handy`, pinned bc55d46 |
| PC Engine | `PCE` | `.pce` | Beetle PCE Fast | GPL-2.0 | `libretro-beetle-pce-fast` (Arch Linux ARM) |
| PC Engine CD | `PCECD` | `.cue` (+ its tracks) `.chd` | Beetle PCE Fast | GPL-2.0 | the same |
| Neo Geo Pocket (Color) | `NGP` | `.ngp` `.ngc` | Beetle NeoPop | GPL-2.0 | `libretro-beetle-ngp`, pinned a50d5ac |
| WonderSwan (Color) | `WS` | `.ws` `.wsc` | Beetle Cygne | GPL-2.0 | `libretro-beetle-wswan`, pinned 4b01295 |
| Game & Watch | `GW` | `.mgw` | gw-libretro | Zlib | `libretro-gw`, pinned 91d599b |
| PlayStation | `PS` | `.chd` `.cue` (+ tracks) `.pbp` `.m3u` | PCSX ReARMed | GPL-2.0 | `libretro-pcsx-rearmed-nibos`, pinned c881679 |
| PSP | `PSP` | `.iso` `.cso` `.chd` `.pbp` | PPSSPP | GPL-2.0-or-later | `libretro-ppsspp-nibos`, release v1.20.4 |
| PICO-8 | `PICO8` | `.p8.png` `.p8` | FAKE-08 | MIT | `libretro-fake08`, pinned 814991a, two patches |
| TIC-80 | `TIC80` | `.tic` | TIC-80 | MIT | `libretro-tic80`, pinned v1.4.1 (b3dbd59), one patch |
| WASM-4 | `WASM4` | `.wasm` | WASM-4 (with wasm3) | ISC; wasm3 MIT | `libretro-wasm4`, pinned a79314d |
| Arduboy | `ARDUBOY` | `.hex` `.arduboy` | Ardens | MIT | `libretro-ardens`, pinned v0.25.15 (5653e15), one patch |
| Arcade | `ARCADE` | a set: `.zip` `.7z` | FinalBurn Neo | **Non-commercial** (FB Neo licence) | `libretro-fbneo`, pinned d15071a |

Each core has a small package of nibcase's, `nibcase-<core>` (`nibcase-snes9x`,
`nibcase-nestopia`, `nibcase-blastem`, `nibcase-gearsystem`, `nibcase-handy`, `nibcase-gw`,
`nibcase-beetle-pce-fast`, `nibcase-beetle-ngp`, `nibcase-beetle-wswan`,
`nibcase-pcsx-rearmed`, `nibcase-ppsspp`, `nibcase-fbneo`, `nibcase-picodrive`, `nibcase-fake08`, `nibcase-tic80`, `nibcase-wasm4`, `nibcase-ardens`), which depends on the core's and registers it with DSlot: an alpm hook
runs `nibcase-test --sync`, which asks the installed core for its options and writes
`/usr/share/dslot/emulators/nibcase-<core>.toml`, with one `[systems]` entry for each system the
core plays. Pinned cores are built from `packaging/cores/<core>/PKGBUILD`. The frontend never
contains a core.

**Licences.** nibcase is MIT; each core keeps its own. **Snes9x, FinalBurn Neo and PicoDrive
are non-commercial**: none may be part of any commercial distribution, and FinalBurn Neo's
licence also forbids asking for donations for a project that uses its source. Every other core
listed is free (GPL-2.0, GPL-3.0, MIT or Zlib) and may be distributed with the usual obligations
(the core's source for the GPL ones).

**`.chd` and `.cue`** belong to PC Engine CD, Mega-CD and PlayStation, and `.chd` and `.pbp` to
the PSP too: the folder decides which. A Pico cart is a Mega Drive dump, known by its folder too. An `.arduboy` is a zip itself, which the core opens (nibcase unpacks
only `.zip`).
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
| `scph5501.bin` | PlayStation | No (recommended) | `490f666e1afb15b7362b406ed1cea246` | Without any PlayStation BIOS the core's own (HLE) plays most games, and the menu says which file to add. |
| `scph1001.bin` | PlayStation | No | `924e392ed05558ffdb115408c263dccf` | |
| `scph7001.bin` | PlayStation | No | `1e68c231d0896b7eadcad1d7d8e76129` | |
| `scph101.bin` | PlayStation | No | `6e3735ff4c7dc899ee98981385f6f3d0` | |
| `PSXONPSP660.bin` | PlayStation | No | `c53ca5908936d412331790f4426c6c33` | |

A system whose BIOS is required doesn't start without it, and says which file is missing and
where it looked. Checksums are libretro's documentation's (the Handy, Beetle PCE Fast and PCSX
ReARMed pages) and, for `disksys.rom`, the player's checked file.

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
  the game has written either. Save states and the resume point work. **A state is 17 MB**: the
  core puts the whole 16 MiB FX flash chip in it, for a plain `.hex` too.
- **The patch** (`0001-libretro-save-ram-is-the-eeprom.patch`): the core gave the frontend, as
  save memory, a copy of the EEPROM followed by the whole FX chip (16 MiB), made anew each time
  it was asked. nibcase asks while a game runs and keeps that memory as `.srm`: 16 MiB a game.
  It is now the EEPROM itself, which is also what RetroAchievements maps there.
- **Why Ardens:** it and Arduous both built and played the three `.hex` games tried the same.
  Ardens (MIT) also plays `.arduboy` packages and FX games, shows greys and keeps saves;
  Arduous (GPL-3.0) loaded no `.arduboy`. Arduous isn't registered.
- **RetroAchievements:** not yet ([retroachievements.md](retroachievements.md)).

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
