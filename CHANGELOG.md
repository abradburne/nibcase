# Changelog

## 0.4.0

- **Arduboy save states are about 100 KB, not 17 MB** (`libretro-ardens` 0.25.15-2, a second
  patch to the core): the core gave, as a state's size, what one would take had a game
  rewritten the whole FX flash chip, and nibcase wrote that many bytes at every quit, nearly
  all zeros. States made by the build before still load; the resume point shrinks at the next
  quit, a slot when it is saved over. nibcase itself is unchanged.

- **An Arduboy FX game's save goes back with a state** (`libretro-ardens` 0.25.15-3, a third
  patch to the core). Loading a state put the EEPROM back but left the FX flash chip as it
  was: an FX save made after the state stayed, the game's next save was added to it, and a
  state loaded in a later run over an older or missing save file had its save neither on the
  chip nor on disk. A load now puts the chip back as the state has it and the core's `.save`
  file follows, as a battery save does with the other cores: loading a state from a slot, or
  resuming a point older than the save files, takes the game's save back to that state's.
  States of the earlier builds still load, and never take away a save they don't hold.

- **Save states keep the sound on the PC Engine, PC Engine CD and PC-FX too.** Beetle PCE Fast
  and Beetle PC-FX had the SuperGrafx core's gap, and more: PCE Fast's state lacked the ADPCM's
  and the CD audio's last levels as well, PC-FX's what its resampler carries between frames and
  the few cycles its clock stands at. Both carry a patch (`libretro-beetle-pce-fast-nibos`
  20261023-1, built pinned at the commit of Arch Linux ARM's `libretro-beetle-pce-fast`, whose
  place it takes as `nibcase-beetle-pce-fast`'s core; `libretro-beetle-pcfx` 20260904-2).
  States made before still load, and new ones load in the cores before. Checked in the build
  machine with test programs that sound, standing in for the System Card and the PC-FX BIOS: PSG
  on both, ADPCM and CD audio on the PC Engine CD. No game on CD was run, and PC-FX's ADPCM and
  CD audio are by reading alone.

- **Save states keep the sound on the Atari 7800 and the SuperGrafx.** After a state was loaded
  (the resume point too) ProSystem's tone or noise went on from wherever its sound chips stood,
  and Beetle SuperGrafx's sound stepped and a frame could come out a sample short or long:
  neither core's state held its sound's whole state. Both cores carry a patch that adds it
  (`libretro-prosystem` 20260822-2; `libretro-beetle-supergrafx-nibos`, built pinned at the
  commit of Arch Linux ARM's `libretro-beetle-supergrafx`, whose place it takes as
  `nibcase-beetle-supergrafx`'s core). States made before still load. Checked in the build
  machine and on the RG DS+.

- **Nintendo 64:** a program that sends its own RDP lists and waits on the RDP's `DPC_CURRENT`
  register no longer stops after its first list (the N64NICCC demo was a black picture). The
  CPU now reads the core's RDP command registers 24 bits wide, as the console's are: one patch
  to `libretro-mupen64plus-next-nibos`, 20261124-2 (`packaging/cores/mupen64plus-next`).
  nibcase itself is unchanged.

- **Nintendo 64:** a program that sends one RDP list before the first vertical interrupt and
  then stops no longer shows its background alone (three of PeterLemon's tests were yellow
  and nothing else), and raw RDP triangles with a flat top or bottom, and lines, have their
  right shape. Two patches to GLideN64 in `libretro-mupen64plus-next-nibos`, 20261124-3.
  Games run with the default HLE RSP don't take these paths; with RSP Plugin `cxd4` their
  triangles do, and none was run. nibcase itself is unchanged.

- **nibkit 0.6.2** (from 0.4.1): nib-cheevos names the new systems' folders for
  RetroAchievements (none is declared in `System::achievements` until its placard has been
  seen on the device), and the pause menu sets nibkit 0.5's `Menu::reading` off.
- **Virtual Boy, Pokémon Mini and Watara Supervision**, through Beetle VB (`nibcase-beetle-vb`,
  GPL-2.0), PokeMini (`nibcase-pokemini`, GPL-3.0) and Potator (`nibcase-potator`, public
  domain), each core built pinned (`packaging/cores/`). `Roms/VB` (`.vb`, `.vboy`),
  `Roms/POKE` (`.min`) and `Roms/SUPERVISION` (`.sv`, and `.bin` there).
  - The Virtual Boy's picture is the console's red on black, one eye's, flat (the core's own
    defaults), twice its size. Its second D-pad is the stick: Stick as D-pad is off by default
    for it, and the buttons the core had that D-pad on (L2, R2) press nothing.
  - The Pokémon Mini's LCD is ten times its size with its dot gaps drawn (the core's Video Scale
    5x by default here, doubled). `bios.min` is optional; without it the core's free BIOS
    plays and the menu says so. The console's rumble isn't passed to the DS+'s motor yet.
  - The Supervision's LCD is four times its size.
  - Not yet measured on the RG DS+, and no RetroAchievements yet: nibkit's nib-cheevos doesn't
    name the three consoles (docs/retroachievements.md).
- **Atari 2600 and Atari 7800**, through Stella (`nibcase-stella`, with `libretro-stella` built
  pinned at its 7.0c release) and ProSystem (`nibcase-prosystem`, with `libretro-prosystem`
  built pinned at 8a88014), both GPL-2.0-or-later: `.a26` carts in `Roms/A2600` and `.a78`
  carts in `Roms/A7800`, or `.bin` in those folders (a `.bin` elsewhere stays the Mega
  Drive's); a 7800 cart may be zipped, a 2600 cart not (Stella refuses it). No BIOS needed; the 7800's is the player's to add. The 2600 is shown at the
  television's shape as the core gives it, each of its wide pixels 6 x 3 on the panel (960 x
  684); the 7800 with square pixels (960 x 669). The 2600's TV type switch, which Stella has on
  buttons the RG DS+ lacks, is on X (Color) and Y (Black & white), and the Play page lists both
  consoles' switches (Select, Reset, the difficulty switches, Pause). Checked in the build
  machine only; not yet run on the RG DS+. RetroAchievements wait for nibkit to name the two
  consoles.
- **ColecoVision, Intellivision and Vectrex**, through Gearcoleco (`nibcase-gearcoleco`),
  FreeIntv (`nibcase-freeintv`) and vecx (`nibcase-vecx`), each core built pinned
  (`packaging/cores/`). Carts in `Roms/COLECO` (`.col`, `.rom`, `.bin`), `Roms/INTV` (`.int`,
  `.bin`, `.rom`) and `Roms/VECTREX` (`.vec`, `.gam`, `.bin`). The ColecoVision needs the
  player's `colecovision.rom`; the Intellivision `exec.bin` and `grom.bin`, both (a system may
  now need more than one BIOS file: the missing ones are named, and ones named another way
  are found, as a single file is); the Vectrex none: its
  system ROM is built into vecx, which makes that core **non-commercial**.
- **A touch keypad** on the bottom panel for the ColecoVision's 12-key controller, on by
  default there; 1 to 6, `*` and `#` are on buttons too. The Intellivision's keypad is the
  core's own, over the game while L or R is held, and its stick is the 16-direction disc. The
  Vectrex is drawn by the GPU at the panel's 768 rows, upright in its own shape, and its stick
  is the Vectrex's. The menu's Play page lists these systems' controls.
- **PC Engine SuperGrafx**, through Beetle SuperGrafx (`nibcase-beetle-supergrafx`, with Arch
  Linux ARM's `libretro-beetle-supergrafx`): HuCards (`.sgx`, or `.pce` there) in `Roms/SGFX`,
  no BIOS. Beetle PCE Fast stays the PC Engine's core.
- **PC-FX**, through Beetle PC-FX (`nibcase-beetle-pcfx`, with `libretro-beetle-pcfx` built
  pinned at c1650ba): discs (`.chd`, `.cue`, `.m3u`) in `Roms/PCFX`, with the player's
  `pcfx.rom`, which nibcase names when it isn't there. Fitted to the screen at 4:3; the pad's
  six buttons keep their rows (III, II, I on Y, B, A; IV, V, VI on X, L, R).
- **Neo Geo CD**, through NeoCD (`nibcase-neocd`, with `libretro-neocd` built pinned at b1e04c7;
  **non-commercial licence**, for the Z80 it is built with): discs (`.chd`, `.cue`) in
  `Roms/NEOCD`, with the player's BIOS in `BIOS/neocd/` (any of the front loader's, top
  loader's or CDZ's; a loose `neocd_z.rom` and the like in `BIOS/` is found too), linked into a
  folder of nibcase's so the core never writes to the player's. 4:3, as the arcade Neo Geo.
- RetroAchievements are not earned for the three yet (docs/retroachievements.md).
- **Dreamcast**, through Flycast (`nibcase-flycast`, with Arch Linux ARM's `libretro-flycast`,
  GPL-2.0): discs in `Roms/DREAMCAST` as `.chd`, `.gdi`, `.cue`, `.cdi` or an `.m3u` of a game's discs.
  The second core that draws with the GPU (OpenGL ES 3, depth and stencil). The BIOS
  (`dc_boot.bin`, in `BIOS/dc/` or `BIOS/`) is optional; the core writes its own files in a
  system folder of nibcase's, never on a card's `BIOS/`. A game's memory card (VMU) is in its
  saves folder; the stick is the Dreamcast's, L2 and R2 its triggers; fitted at 4:3. Not yet run
  on the RG DS+; no RetroAchievements yet (nibkit doesn't know the console).
- **A pad plugged with every port named** for a core that waits for it: Flycast gave the first
  pad no memory card until told what was in all four ports.
- **A choice a core withdraws falls back to its default** instead of stopping the game with
  "invalid value": Flycast drops Per-Pixel alpha sorting once it sees an OpenGL ES 3.1 context.
  A value a core never offered is still an error.
- **EGL and GLES stay loaded** once a core has had a context: Flycast deletes GL buffers from
  static destructors when its library closes, and crashed on exit in an unloaded libGLdispatch.
- **Saturn, held back**: its two cores' packages aren't built (`packaging/nibos/PKGBUILD`),
  because neither plays a 3D game at speed on the RG DS+ (Sega Rally: Yabause about a third,
  YabaSanshiro about half; docs/validation.md). The system stays in the code: discs (`.chd`, `.cue`, and `.m3u` for Yabause) in `Roms/SATURN`, through **Yabause**
  (`nibcase-yabause`, Arch Linux ARM's `libretro-yabause`: software-rendered, no BIOS needed)
  or **YabaSanshiro** (`nibcase-yabasanshiro`, with `libretro-yabasanshiro` built pinned at
  10f50ef for OpenGL ES 3 with its AArch64 SH-2 recompiler; it needs the player's BIOS, and
  nibcase names the files when none is there). Fitted at the television's 4:3; the Saturn pad
  laid out as the Mega Drive's (A, B, C on Y, B, A; X, Y, Z on X, L, R; L and R on L2 and R2)
  with either core. Neither core keeps save states across sessions, so there is no resume and
  no States page; RetroAchievements isn't declared (docs/retroachievements.md).
- **Sound from a core's own thread** is played: a core whose sound chip runs on a thread
  (YabaSanshiro) calls the audio callback from it, where nibcase had no context and dropped
  the samples.
- **A playlist isn't handed to a core that reads none**: an `.m3u` for a core whose extensions
  don't list it is refused with a message (YabaSanshiro started with an empty drive).
- **Nintendo 64**, through Mupen64Plus-Next (`nibcase-mupen64plus-next`, with
  `libretro-mupen64plus-next-nibos`, built pinned for OpenGL ES 3 from
  `packaging/cores/mupen64plus-next`): carts in `Roms/N64` (`.z64`, `.n64`, `.v64`, or a zip of
  one), no BIOS. Drawn by the GPU on PPSSPP's path, fitted to the panel at 4:3; the stick is
  the N64's, and its buttons have a layout of their own (A and B on B and Y, Z and R on L and R,
  the C buttons on X, A, L2 and R2, the N64's L on Select). **Not yet run on the RG DS+**: its
  speed there isn't known. RetroAchievements wait for nibkit's console list.
- A state a core refuses before its first frame is tried again after one frame (Mupen64Plus-Next
  refuses, without the quirk that says so, and a game's resume point was skipped).
- **PICO-8 carts**, through FAKE-08 (`nibcase-fake08`, MIT), a free reimplementation of the
  fantasy console, built pinned with two patches (`packaging/cores/fake08/`). `Roms/PICO8`:
  `.p8.png` (the cartridge's picture) and `.p8`, zipped or not. A `.p8.png` is known by both
  extensions together, and a cart's name, its saves folder's, is without them
  (`Saves/PICO8/Celeste/` for `Celeste.p8.png`).
  - 128 x 128, six times its size (768 x 768). B is PICO-8's O and A its X; Start is the cart's
    own pause menu.
  - A game's own saves (`cartdata`) are kept in its saves folder. No save states and no resume
    point: the core's didn't hold a game's Lua state, so the package turns them off.
  - Seven of eight free carts tried play; one stops on a Lua error (docs/validation.md). Retro8,
    the other core tried, played two of them properly and is not offered.
  - Not yet run on the RG DS+. PICO-8 is not a RetroAchievements console.
- **TIC-80 carts** (`.tic`, `Roms/TIC80`), through TIC-80's own core (`nibcase-tic80`, MIT),
  built pinned at its release v1.4.1 with one patch (`packaging/cores/tic80/`).
  - 240 x 136 in its border, 256 x 144, four times its size: 1024 x 576, the panel's width.
  - Carts in every language of the release but Ruby and Forth.
  - A cart that uses the mouse gets the stick as one (R2 and L2 its buttons): the core's
    Pointer Device is Left Analog by default here. No keyboard.
  - A cart's own saves (`pmem`) are its battery save. No save states and no resume point: the
    core's "state" was that same save memory, so the package turns states off.
  - Not yet run on the RG DS+, and no RetroAchievements yet: nibkit's nib-cheevos doesn't name
    the console (docs/retroachievements.md).
- **WASM-4 carts** (`.wasm`, `Roms/WASM4`), through WASM-4's own core with wasm3
  (`nibcase-wasm4`, ISC and MIT), built pinned (`packaging/cores/wasm4/`).
  - 160 x 160, four times its size (640 x 640). WASM-4's X is A and its Z is B.
  - Sound through the frames: the core's Audio type is "normal" by default here and hidden,
    its own default (libretro's audio callback) being silence in nibcase.
  - A cart's disk (1,024 bytes) is its battery save; save states and the resume point work.
  - Not yet run on the RG DS+, and no RetroAchievements yet (nibkit, as TIC-80).
- **Arduboy games** (`.hex` and `.arduboy`, `Roms/ARDUBOY`), through Ardens (`nibcase-ardens`,
  MIT), built pinned at its release v0.25.15 with three patches (`packaging/cores/ardens/`).
  - 128 x 64, eight times its size: 1024 x 512, the panel's width. FX games play. No zipped
    `.hex`: the core knows a game by its name and refuses one.
  - The EEPROM is the battery save (1 KiB): the core gave the whole 16 MiB FX chip with it, so
    the package's first patch makes it the EEPROM alone. Save states work (about 100 KB
    each, and an FX save goes back with them: the two entries at the top).
  - Arduous (GPL-3.0), the other core tried, plays `.hex` alone and is not offered.
  - Not yet run on the RG DS+, and no RetroAchievements yet (nibkit, as TIC-80; an `.arduboy`
    can't be hashed there at all yet).

## 0.3.2

- Cargo.lock names the workspace's crates at its version: 0.3.1's still had nibcase-libretro and
  nibcase-test at 0.3.0, so its package did not build with `--locked`.

## 0.3.1

- **A BIOS named another way is found**: `SCPH-5501.BIN` (case, `-`, `_` and spaces aside) is
  offered to the core as `scph5501.bin` through links in nibcase's own folder; the player's file
  keeps its name. A PlayStation BIOS named so had been passed over, and games ran on the core's
  HLE BIOS.
- **Clear resume state** on DSlot's Game page for every nibcase core: it deletes the game's
  resume point for the core playing it (one set aside for another core stays), so a game whose
  resume point is stuck can start afresh.
- **PlayStation playlists written for a card's root**: an `.m3u` naming its discs
  `/_hidden/multi-disc/…` finds them beside the playlist (the core gets a resolved copy in the
  private runtime folder; the player's file is unchanged and the game keeps its saves).
- `NIBCASE_DEBUG=frames` times presenting apart from drawing: `drawing` is the work of drawing
  both panels, `presenting` the wait for their refresh. With vsync the wait took a frame's
  spare time and was counted as drawing, so a quick frame's drawing seemed to jump from about
  1.6 ms to 11.5 ms when the loop's wait moved from the sound to the refresh.

## 0.3.0

- **zip 9.4** (from 2.x), here and through nibkit 0.4.1's nib-cheevos, for the zip crate's
  advisories (zip cloaking, the AES HMAC check at an early end of file, unbounded symlink
  targets). Zipped games are only read into memory, never extracted to disk.
- **Mega-CD, 32X and Pico**, through PicoDrive (`nibcase-picodrive`, with `libretro-picodrive`
  built pinned at 1890c29, its SH-2 recompiler on; **non-commercial licence**): Mega-CD discs
  (`.chd`, `.cue`, `.iso`, `.m3u`) in `Roms/SEGACD`, with the player's BIOS for the discs' region
  (`bios_CD_U.bin`, `_E` or `_J`), which nibcase names when none is there; 32X carts (`.32x`) in
  `Roms/32X`; Pico carts (Mega Drive dumps) in `Roms/PICO`. PicoDrive is the **Mega Drive's default** now
  (its priority 90, BlastEm's 80: about half BlastEm's time a frame on the RG DS+, BlastEm now and
  then over a frame), and the second choice for the Master System, Game Gear and SG-1000, below
  Gearsystem's 100. The player without `--core` picks the same core DSlot does.
- **Arcade**, through FinalBurn Neo (`nibcase-fbneo`, with `libretro-fbneo` built pinned at
  d15071a; **non-commercial licence**): Neo Geo, CPS-1/2/3 and the other boards it plays, each
  game a set (`.zip` or `.7z`, read whole by the core) in `Roms/ARCADE`; a board's BIOS set in
  `BIOS/` or beside the games. The package lists every arcade set's title, year and maker from
  the core's own DAT, and its board's family from its `gamelist.txt` (Neo Geo, CPS-1, ...)
  (`/usr/share/libretro-fbneo/arcade.tsv`), which the description gives DSlot as `[games]`:
  DSlot's Arcade page has a section for each board. Shown at the cabinet monitor's shape (Aspect: Console TV shape) by whole steps.
- **The volume and brightness indicator** (nibkit 0.4.0's `menu::level`): over every core's
  game, with or without RetroAchievements, when the volume keys or Menu + volume change a
  level, nibkit's indicator shows at the bottom right of the top screen (a speaker or a sun, a
  bar, the percent) and fades 1.5 s after the last press; a toast in that corner moves up
  above it.
- **PSP**, through PPSSPP (`nibcase-ppsspp`, with `libretro-ppsspp-nibos` built from PPSSPP's
  v1.20.4 tag for OpenGL ES with its ARM64 JIT): UMDs as `.iso`, `.cso` and `.chd`, PSN downloads
  as `EBOOT.PBP`, in `Roms/PSP`. No BIOS; the core's own files are linked into
  `~/.local/share/nibcase/PSP/PPSSPP/`. Shown at 2x, 960 x 544; the stick is the PSP's analog
  stick. RetroAchievements declared (the memory map checked; a game's placard on the DS+ still to
  see).
- **Hardware-rendered cores** (`SET_HW_RENDER`, OpenGL ES 2/3 and OpenGL): a context of the
  core's own through EGL with no window, made when the core asks and current only while it runs
  (SDL's is put back after every call), a framebuffer that grows with the core's frames, and the
  frames read back through two pixel-pack buffers into the usual frame, a frame late. EGL and GL
  are loaded only when a core asks. The player draws a GPU core's frames from the GPU: its colour
  buffer exported as a dma-buf (`Core::hw_export`) and imported as the top panel's texture
  (`Imported`), no frame copied; a frame is read back only for a picture (`Core::refresh_frame`).
  On Panfrost reading every frame back cost 10 ms at 1x. `NIBCASE_DEBUG=gl` logs the readback's
  parts, `NIBCASE_DEBUG=frames` the core's time a frame; the loop's error is said before the core
  is torn down. `GET_PREFERRED_HW_RENDER` answers OpenGL ES 3;
  `SET_HW_SHARED_CONTEXT` is accepted.
- **A GPU core's frames reach the screen without a dma-buf:** its context is made in the top
  panel's renderer's share group (`share_with_current_context`), and each frame is copied on the
  GPU into the panel's texture (`Core::hw_shared`, `copy_shared_frame`: a blit) after a fence. Importing
  an exported dma-buf into SDL's display, as before, made the display controller's driver fail to
  map it at every launch and, after about 80, every frame came out white until a reboot. The
  dma-buf export is gone.
- **PSP: framebuffer copies on the GPU.** Panfrost does glCopyImageSubData on the CPU, waiting for
  the GPU first; PPSSPP uses it for every effect drawn into a texture. nibcase hides the extension
  from it (`systems::CORE_ENV`, `MESA_EXTENSION_OVERRIDE`, set before the first GL context, by the
  player and nibcase-test), and the core blits on the GPU: a Ridge Racer 2 race 19.6 to 12.1 ms a
  frame, God of War's title 19.3 to 13.5, the picture the same. Found with perf on the DS+.
- **Leaving without C++'s static destructors:** once the game is saved and the core unloaded, the
  player ends with `_exit`. PPSSPP keeps a `std::thread` among its statics that can still be
  joinable at exit (Burnout Dominator's, once on the DS+); destroying it aborted the process after
  everything was saved, and DSlot said the game had crashed.
- **A core's game is unloaded before its GL context goes**, and a core that has unloaded its
  game isn't told the context goes: PPSSPP saves its shader cache when it unloads, and saved
  nothing when told first (its `PSP/SYSTEM/CACHE` stayed empty, so every launch compiled each
  shader again mid-game, a stop of up to half a second each time); told after the unload, it
  crashed. Now the cache is saved, and the next launch precompiles it while loading.
- **Resuming a core that boots on a thread of its own** (PPSSPP): it has no states just after
  the load, and the game didn't resume. The resume now waits after each frame until the core has
  states (ten seconds at most, then a notice), and quitting before then doesn't write over it.
- **Handheld defaults and hidden options** per core (`HANDHELD_DEFAULTS`, `HIDDEN_OPTIONS` in
  `systems.rs`): a default that isn't the core's is the default everywhere (the menu, Y, DSlot's
  description); a hidden option is in neither menu.
- nibkit 0.3.1 (from 0.2.1): PSP games hashed (with `cso`, CSO images); the menu's `sections`, unused.

## 0.2.0

- **RetroAchievements** (Casual), through nibkit's `nib-cheevos` (nibkit 0.2.1), for SNES, NES,
  Mega Drive, Game Gear, Atari Lynx and PlayStation, each played on the RG DS+ to its set's
  placard (docs/retroachievements.md). DSlot passes its sign-in to the cores whose descriptions
  declare the system: `nibcase-test --sync` now writes `[achievements] systems = [...]` for
  those. The game is identified by rhash as DSlot identifies it (zips, discs from their cue
  sheet, `.m3u`, and `.chd` through nib-cheevos' new CHD reader); the set is checked after every
  frame, fast-forward's too, and kept alive while paused; reset and loading a state start the
  progress over or restore it, and states keep it. rcheevos' rules for libretro cores hold: a
  core it rules out for a console earns nothing, and an option it rules out (a PAL region, a
  layer turned off, an underclocked CPU) pauses the set with a notice. The placard, unlocks with
  their badges, the game completed and problems are nibkit's toasts over the game; progress and
  challenges its indicators. User-Agent `nibcase/0.2.0 (nibOS; linux aarch64) <core>/<version>
  rcheevos/12.4`. `NIBCASE_DEBUG=cheevos` logs the requests and how the console was mapped;
  `NIBCASE_PEEK=<address>` logs 4 bytes of the console's memory once a second.
- **Mega Drive buttons:** the DS+'s Y, B and A are the pad's A, B and C (C, Aladdin's and most
  games' jump, was on R with BlastEm), X, L and R its X, Y and Z, Select Mode. A small table per
  system (`layout.rs`) lays the DS+'s buttons out by the names the core gives its own (its input
  descriptors), so any Mega Drive core gets it; other systems keep the core's layout. Logged at
  load: `nibcase: buttons: Mega Drive pad: Y=A B=B A=C X=X L=Y R=Z Select=Mode Start=Start`.
- **Memory maps:** the host answers `RETRO_ENVIRONMENT_SET_MEMORY_MAPS` (kept, the core's pointers
  its own: `Core::memory_map`, `Core::memory_maps`) and gives a core's memory in place
  (`Core::memory_in_place`); `SET_SUPPORT_ACHIEVEMENTS` is accepted.
- **States:** version 2 adds a fourth section, RetroAchievements' progress; a state without it is
  written as version 1, as before, and both are read.
- nibkit 0.2.0 (from 0.1.0) and nib-cheevos; the package depends on `curl` (the requests) and
  installs rcheevos' licence.

## 0.1.0

The first release: a dual-screen libretro player for the Anbernic RG DS+ on nibOS, with the same
menu, buttons, saves and pacing as nibOS's other emulators and DSlot.

- **Systems:** SNES (Snes9x), NES and the Famicom Disk System (Nestopia UE), Mega Drive (BlastEm),
  Game Gear, Master System and SG-1000 (Gearsystem), Atari Lynx (Handy), PC Engine and PC Engine
  CD (Beetle PCE Fast), Neo Geo Pocket (Beetle NeoPop), WonderSwan (Beetle Cygne), Game & Watch
  (gw-libretro) and PlayStation (PCSX ReARMed with its ARM64 dynarec). Cores are separate
  packages, Arch Linux ARM's or built from upstream at pinned commits (`packaging/cores`).
- **DSlot integration:** a package per core; installing, upgrading or removing one asks the core
  for its options and writes or removes its DSlot description (`nibcase-test --sync`). A core
  that plays several systems is described for each.
- **Menu:** nibkit's, on the bottom screen: Play, save states (six slots and the resume point,
  each with its picture and time), the game's and the console's settings at three levels,
  System, and on nibOS Connections (Wi-Fi and Bluetooth on or off, paired headphones connected
  with one press). The top screen shows the game paused, its name fitted to the screen.
- **Saves:** battery memory and states in the game's own saves folder, shared by every core that
  plays the system; a resume state on quit and SIGTERM; states checked for their core, version
  and game.
- **Game & Watch:** units that open on a hinge cut across both screens, the others whole with
  touch buttons for their keys; Screen only shows the LCDs alone, brightened.
- **Disc games:** `.chd`, `.cue`, `.pbp` and `.m3u` for a game of several discs, changed from the
  menu; PlayStation's pad (digital or DualShock) and an optional BIOS with the core's own as a
  fallback.
- **Per system:** BIOS files found on either card and checked before a game starts; WonderSwan
  games played upright start upright; rotation for portrait games; Nestopia's composite filter
  off for whole-pixel scaling.
- **Sound and pacing:** 48 kHz windowed-sinc resampling with bounded queue correction; games near
  60 Hz follow the panel's 59.94 Hz.
- **Tools:** `nibcase-test` (`--describe`, `--sync`, `--bench` with `--state-check`, scripted
  `--press` / `--tap` and `--frame`), a C test core for the host, and generators for original
  NES and Sega test programs.
