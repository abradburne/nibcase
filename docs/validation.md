# Validation

What was measured, on what, and what isn't checked yet; the sections below, oldest first, give
the details. Costs are the core's per frame on the RG DS+ (p99), headless.

| System | Played with | On the DS+ | Not checked yet |
|---|---|---|---|
| SNES | a free test ROM; owned games | Snes9x 3.6 ms; started from DSlot | enhancement-chip games |
| NES, Mega Drive, Game Gear | free and original test programs | see their sections | real games' feel |
| Lynx | — | registered | gameplay (needs `lynxboot.img` and games) |
| Game & Watch | 59 owned `.mgw` units | 3.7-8.3 ms; played in hand | long-session battery |
| Master System | Stalactites (homebrew) | 2.8 ms | real games, the panels |
| PC Engine | HuC samples | 2.3 ms | real games, the panels |
| PC Engine CD | HuC's CD example, an owned System Card | 2.9 ms | real games |
| Neo Geo Pocket | Asteroids Neo (homebrew) | 3.9 ms | real games, the panels |
| WonderSwan | SwanSong Originals (homebrew) | 1.2-2.8 ms | a real upright game |
| Disk System | — | registered, BIOS check tested | gameplay (no free homebrew found) |
| SG-1000 | — | registered | gameplay (no free homebrew found) |
| PlayStation | an owned Gran Turismo, HLE BIOS | boots to car select; p50 2.1 ms, p99 14.7 ms | a race, the spikes' cause, multi-disc, DualShock, a real BIOS |
| PSP | owned games (CSO, ISO) | 1x, copy_image hidden: Ridge Racer 2's race 12.1 ms, God of War's title 13.5, LocoRoco 3.9, Burnout 4.8 | long play, a game's placard |
| Arcade | MAME's free sets (mamedev.org): Robby Roto, Gridlee, Teeter Torture and 5 more | the core 4.6-7.3 ms average, 11 at worst; no frame over 16.7 | Neo Geo and CPS (BIOS sets, owned games), the button layout, a placard |
| SuperGrafx, PC-FX, Neo Geo CD | HuC's SuperGrafx example; placeholders for the two BIOS systems | not run on the device | everything on the device; any PC-FX or Neo Geo CD game |
| Saturn (candidates) | Twelve Snakes (homebrew) in a VM, through Yabause and YabaSanshiro | **nothing yet**: not installed, not timed | everything on the device: speed first (the system may not stay), a commercial game, a real BIOS, sound, 3D |
| Mega-CD, 32X, Pico (PicoDrive) | Sonic the Hedgehog and Stalactites through PicoDrive (the Mega Drive and Master System paths); no Mega-CD, 32X or Pico game yet | the core 5.5 ms on average on the DS+ (Sonic; BlastEm 9.7), 4.2 (Stalactites); no frame over 16.7 | a Mega-CD disc with its BIOS, a 32X and a Pico game, a placard through PicoDrive |
| Virtual Boy, Pokémon Mini, Watara Supervision | free homebrew and test programs, on the build machine only | not run on the DS+ yet: registered, built, played headless in the VM | everything on the device: the cost a frame, the panels, the stick as the right D-pad, a real game, a placard (needs nibkit) |
| Atari 2600 | 2048 (free homebrew, MIT) and an original test program, in the build machine | not run on the DS+ yet | everything on the device: the core's cost, the panels, the buttons and switches; a paddle game; real games; RetroAchievements (waits for nibkit) |
| Atari 7800 | an original test program, in the build machine | not run on the DS+ yet | everything on the device; any real game; the BIOS; RetroAchievements (waits for nibkit) |
| ColecoVision (Gearcoleco) | no game: a placeholder cart and BIOS (zeros) | not yet: nothing installed there | any game (needs `colecovision.rom`), the touch keypad in hand, the core's time |
| Intellivision (FreeIntv) | no game run: 4-Tris (GPL, in the core's source) loads, but the machine halts on a placeholder BIOS | not yet | any game (needs `exec.bin`, `grom.bin`), the disc on the stick, the core's keypad |
| Vectrex (vecx) | Mine Storm (in the core) and an original test cart, in the build machine | not yet | the GPU renderer on the DS+'s Mali and its time, a game cart, the stick in hand |
| PICO-8 (FAKE-08) | eight free carts, on the build machine only | not run on the DS+ yet: registered, built, played headless in the VM | everything on the device: the cost a frame, the panel, sound, a long game |
| TIC-80 | TIC-80's own demo carts, on the build machine only | not run on the DS+ yet: registered, built, played headless in the VM | everything on the device: the cost a frame, the panel, sound, the stick as the mouse, a placard (needs nibkit) |
| WASM-4 | eight carts from WASM-4's own archive, on the build machine only | not run on the DS+ yet: registered, built, played headless in the VM | everything on the device: the cost a frame, the panel, sound, a placard (needs nibkit) |
| Arduboy (Ardens) | six free games from Ardens' own tests, on the build machine only | not run on the DS+ yet: registered, built, played headless in the VM | everything on the device: the cost a frame, the panel, sound, how long a quit takes now that a state is 100 KB (it was 17 MB), a placard (needs nibkit) |

## The first SNES release, 2026-10-20

## Automated checks

`make check`: formatting, clippy with warnings denied, workspace tests, and desktop/stock feature
build checks. The host's original C fixture exercises all three software pixel formats,
padded pitch, duplicate frames, geometry changes, a hardware frame from a core without a context refused, joypad mapping,
stereo single/batch audio, option visibility, serialization continuation, SRAM sizes, stored
and deflated ZIPs, and the one-core process guard. Frontend tests cover streaming resampling
(chunk continuity, DC gain, alias rejection and queue correction), state containers/corruption,
atomic save writing/errors, CLI validation, file stems, and integer/aspect geometry.

The actual registration CLI is tested against a compiled fixture: generated descriptions parse
with nibkit's DSlot parser, expose options under the correct id, remain untouched when unchanged,
use the installed core path, remove stale owned descriptors and preserve personal descriptors.

DSlot's separate tests cover SNES headers, ZIPs, artwork fitting, commands/save paths and registry
changes. Native nibOS and stock builds are checked independently. The registry is re-probed
every two seconds while the shelf runs, and compared again after games. An actual running
SDL dummy shelf was smoke-tested: adding an installed descriptor caused a refresh, and
removing it caused a second refresh without restarting the process.

## Real core / free test ROM

The Arch Linux ARM build VM and RG DS+ loaded Snes9x as a black-box library:

- Arch package `libretro-snes9x`, `1:20260919.102324.gfae2fea08f74-1`, aarch64.
- Core reports `Snes9x 1.63 fae2fea0`, 60.09881 Hz and 32040 Hz audio.
- Downloaded package SHA256: `a237edfef520e33da38bb3e8d037709871beb49ca1c399babf8405916a7c5766`.
- Package signature/integrity checked by pacman; package extracted in a temporary directory,
  without installing it or reading its emulator implementation.
- ROM: `hdmaen_latch_test.sfc` from Marcus Rowe's MIT-licensed
  [snes-test-roms v20210217 release](https://github.com/undisbeliever/snes-test-roms/releases/tag/v20210217).
  Release ZIP SHA256: `00945927bee494317663accaeb21d854b6cdfef674813e6c119877a8eeacb1c4`.
  ROM CRC32 reported by the core: `f5089993`. No ROM is included in this repository/package.

`nibcase-test --bench CORE ROM --frames 1200 --state-check` passed in the ARM VM: restoring a
serialized state produced identical subsequent video and audio. The full player ran 300
headless frames, wrote an automatic state, resumed it, and rendered play/pause PNGs through
SDL's dummy renderer.

On the **RG DS+**, 1800 headless frames passed the same state-continuation comparison.
Measured core execution for this simple test ROM: median **3.3923 ms**, p99 **3.6189 ms**.
These numbers include the host's frame copy and exclude display/audio output. They describe
this ROM, not general SNES compatibility or demanding enhancement-chip games.

The full SDL KMSDRM player ran **600 frames** on the two physical panels, followed by a paused
menu run and automatic resume. Whole process time was **11.198 s** (including startup, loading,
shutdown and saving), user CPU 4.687 s, system CPU 0.761 s. Screenshots read before presentation
show the 256×224 test pattern at 3× scale on top and a black bottom in play, and the shared menu
on bottom while paused. Its menu pixels, excluding the device status bar, match the dummy
preview exactly. DSlot was idle before the test, stopped briefly, and restored automatically.
Temporary binaries/settings were staged under `/tmp/nibcase-validation`; installed software
was not changed. A separate on-device `dslot --launch` smoke test read a generated descriptor, passed
`--option snes9x_aspect=uncorrected` and the real `{saves}` folder to nibcase, and completed
120 headless frames with exit 0. Its newly created test save folder was checked and removed.
The running DSlot service remained active.

The test ROM is silent; this does not validate audible speaker/headphone output.

The core requests VFS, subsystem and achievements interfaces that this release returns false
for; Snes9x successfully falls back to the software/single-cartridge path. These appear once
in the log as unsupported environment calls. No BIOS is required for ordinary SNES cartridges;
optional enhancement-chip firmware remains the core's responsibility.

An automated SIGTERM test of the full player also exited 0 and flushed a nonempty automatic
resume state. The held-power/power-menu interaction remains a physical check.


## Remaining hands-on checks

- Physical buttons, touch targeting, Menu chords, external controllers/hotplug.
- Audible speakers/headphones and switching output, especially fast-forward and PAL.
- Suspend/wake recovery and held-power SIGTERM through the power menu.
- Representative commercial/homebrew games, PAL, copier-header ROMs and enhancement chips.
- Sustained pacing, power/thermal behavior.

A fixture validates host behavior; neither it nor a hardware glitch test establishes game
compatibility. Installed firmware and existing saves were left alone.

## NES / Nestopia (2026-10-20)

NES uses `FC` and the separately packaged Nestopia core. The core was downloaded with pacman's
signature/integrity verification, extracted and run as a black box; no emulator implementation
was read. Package: `libretro-nestopia` `1:20260925.192050.g8f00f500912a-1`, aarch64; SHA256
`6498ed23468b6e2e551b2b49d87a87bdc2f5640da9624eaa6ce7f872b97ff0c0`. It reports
`Nestopia 2.0.0 8f00f50`, NTSC 60.09881 Hz and 48 kHz audio. Its XML database is baked in;
ordinary cartridges need no external BIOS.

`tools/nes-smoke.py` builds an original mapper-0 cartridge with a checkerboard, a quiet pulse
wave, a persistent SRAM frame counter and a controller snapshot. No commercial ROM was copied
or bundled. `nes-check` runs it against the core and asserts nonzero audio, 256×224 video,
A/B/Start/Right input bits, 8192-byte SRAM restore, and exact video/RAM continuation after a
state restore. It passed in both the native ARM VM and on the RG DS+:

```sh
python3 tools/nes-smoke.py /tmp/Smoke.nes
CARGO_TARGET_DIR=/tmp/nibcase-target cargo run -p nibcase-test --release --example nes-check -- CORE /tmp/Smoke.nes
nibcase-test --bench CORE /tmp/Smoke.nes --frames 3600 --option nestopia_blargg_ntsc_filter=disabled
```

On the **RG DS+**, 3600 benchmark frames took **17.229 s**: median **4.6581 ms**, p99
**5.8685 ms**, including host frame copying and excluding display/audio output. This is the
simple test cartridge, not a compatibility/performance claim for every mapper or game. The
full SDL KMSDRM player then ran **600 frames**, resumed into the NES pause menu and returned to
DSlot. Whole play process: **11.227 s**, user CPU 4.988 s, system CPU 0.887 s (startup/saving
included). An isolated generated descriptor also launched 120 headless frames through DSlot
with `--system FC`, exit 0. All device saves/settings were under a temporary folder; DSlot was
restored and the temporary folder removed afterward. No packages were installed and no
existing saves or ROMs were changed.

VM checks also loaded a deflated `.nes.zip` with a readme before the cartridge. A forced-PAL
full-player run exercises the core's 50 Hz path. DSlot's NES cart/portrait cover preview and the
player's integer-scaled checkerboard were rendered and inspected. Automated tests cover NES
file naming/console inference, excluded disk/music extensions, descriptor generation/removal,
option namespaces/defaults, shared save paths and the new cart shell. `make check` builds and
tests nibcase with its target directory outside the checkout; nibOS/stock DSlot checks run
separately.

**State diagnostic limitation:** Nestopia does not reproduce bit-identical audio output after
unserialize in this test: the strict `--state-check` reports differing sample counts/content.
It remains strict and reports the mismatch; it was not changed to call this a pass. Video and
SRAM continuation match exactly with the composite filter disabled. With its composite filter
enabled even filtered-video phase can differ after restore. nibcase starts Nestopia with that
filter disabled for integer scaling and frugal rendering; the selectable filter and its
nibcase default agree in both DSlot and the player.

Physical controls, speaker/headphone listening, suspend and a representative set of mapper,
PAL and homebrew games remain hands-on checks. Disk System, music and special peripherals are
outside this first NES integration.

## Mega Drive / Game Gear / Lynx (2026-10-20)

Supported IDs now include `MD`, `GG`, `LYNX`. The package hook queries and manages all five
core descriptors, with fixture tests of creation, update, system/option scope, removal and
preservation of personal descriptors. C-stdio diagnostics are redirected to stderr for
`--describe`, with a noisy fixture regression test, so core logging cannot corrupt TOML. The player infers systems from folders, extensions and
core filenames; ZIP stems share the same save names. BIOS selection tests cover either card,
explicit overrides and missing firmware. Rotation tests exercise the environment callback,
padded source frames, all three quarter turns, display geometry/aspect and pixel placement.
Existing cross-core resume, battery-size backup and late-memory tests remain unchanged.

Sources/core packages:

- BlastEm: Arch Linux ARM `libretro-blastem` `20260926.203644.g1e0de94dc7e6-1`, aarch64,
  downloaded and signature/integrity verified by pacman, extracted without installation.
  Package SHA256 `5c9e5faaff1024f6684be67ff601c781a8bda893a9d36314f519e9b4cb3a2337`.
  Reports `BlastEm 1.0.1-pre`, 59.92274 Hz, 53267 Hz audio, default six-button pads.
- Gearsystem: upstream commit `66fe79082349e1365af3ac9fd26ea526b3cc7233`, built native
  aarch64 with `-mcpu=cortex-a55`, separate `libretro-gearsystem` package. Reports version
  `66fe790`, 59.92274 Hz, 44100 Hz audio, 160×144 output for the original Game Gear test ROM.
- Handy: upstream commit `bc55d462f0b2d6b073ea93dc552ebd73cec60fd1`, likewise built native
  aarch64 as a separate package. Reports `Handy 0.97 bc55d46`. Its real core options and
  `LYNX` descriptor generation were verified in the VM and on the device without loading a game.

`tools/sega-smoke.py` generates original 32 KiB colour-cycling programs. They exercise CPU,
VDP and frame timing, not demanding games, input coverage or audio hardware. No owned games
for these systems were at hand; no ROMs were copied.

| RG DS+ headless, 1800 frames after 120 warm-up frames | Median | p99 |
|---|---:|---:|
| BlastEm, original Mega Drive smoke, 320×224 | 8.5951 ms | 8.8372 ms |
| Gearsystem, original Game Gear smoke, 160×144 | 2.2592 ms | 2.4094 ms |

Both fit the frame budget for these smoke programs. This is not a representative-game or
sustained thermal benchmark. Gearsystem's state continuation matches video and audio exactly.
BlastEm passes the same check at 600 measured frames; at 1800 frames the restored video
matches, but ten subsequent frames produce 17808 versus 17702 audio samples, with all common
samples equal. The same discrepancy reproduces in the VM. The strict test still reports this
failure; no comparison was weakened. Treat exact audio continuation as a core limitation.

Both full players completed fresh/resumed 300-frame headless runs, then 180-frame play and
five-frame paused-menu runs through SDL KMSDRM on the physical panels. Captured images were
visually checked: 320×224 Mega Drive at 3× integer scale and 160×144 Game Gear at 5×, with the
shared pause menu and correct system label. Nonempty automatic states were written and reopened.
Temporary package-extracted binaries, settings and saves were under `/tmp/nibcase-next`.
The audio driver was dummy, so no sound was played. DSlot was restored by the cleanup trap.

**Lynx gameplay is not yet verified:** no `lynxboot.img` was found on either card or in the
checked stock firmware location. Missing/incorrect-size
firmware reports a clear error before the core loads a game. No replacement firmware was
invented or downloaded. Handy remains a candidate awaiting BIOS-backed device measurement.
Lynx portrait-game input, real games, save/resume, sound and performance remain to be checked.

`make check` passes in the ARM VM with an external target directory. Separate Gearsystem,
Handy and frontend/integration Arch packages build successfully. DSlot's native and stock
clippy/tests pass (60/61 tests, including the concurrent ROM-rescan work), and its three new
shelves were rendered with named fake games and inspected. All ten tabs fit without overlap.
No permanent device package installation was performed.

## Game & Watch (2026-10-21)

Core: gw-libretro 1.6.3 at 91d599b, built pinned (`packaging/cores/gw`), zlib. Units: 59
owned `.mgw` files (MADrigal's simulators, converted), read in place, not in this repository.

- **Cost on the RG DS+** (`nibcase-test --bench`, 1800 frames headless, p50 / p99 ms): Parachute
  3.44 / 3.67, Donkey Kong (Multi Screen) 5.94 / 6.41, Mario Bros. 6.68 / 7.18, Pac Man
  (Tomytronic) 7.94 / 8.34. The core redraws the whole photograph of the unit each frame.
- **In play on the panels** (900 frames, sound off, CPU of the nibcase process over 4 s): Donkey
  Kong cut across both panels 65% of one core, Parachute whole with its touch card 47%,
  Parachute screen only 38%. All exited 0. Screenshots checked: the hinge cut, the card, the
  zoomed LCD.
- **Layouts:** hinge positions and the two-LCD rectangles measured on raw frames
  (`--frame`); the Zoom key's place measured on every unit (`--press`); 54 units zoom, the other
  5 have two LCDs. Screenshots of each layout checked on the build machine (SDL dummy driver).
- **Not checked yet:** physical buttons and touch on the device, sound, a long session's battery
  draw, units other than the ones above in play, and DSlot's Game & Watch page.

## Master System, PC Engine, Neo Geo Pocket, WonderSwan, Disk System (2026-10-21)

Homebrew only (see provenance); no owned games for these systems were at hand.

- **On the RG DS+** (`nibcase-test --bench`, 1800 frames headless, p50 / p99 ms; cores built at
  the packaged commits): Master System, Stalactites (Gearsystem) 2.64 / 2.81; PC Engine, HuC shmup
  sample (Beetle PCE Fast) 1.87 / 2.33; Neo Geo Pocket, Asteroids Neo (Beetle NeoPop) 3.73 / 3.90;
  WonderSwan, Rotate Dungeon (Beetle Cygne) 0.94 / 1.18 and One Last Lap 0.96 / 2.77.
- **State continuation** (`--state-check`): identical video and audio for Master System, Neo Geo
  Pocket and WonderSwan on the device; PC Engine passed on the build machine, but its device run
  printed no result, so it is unconfirmed there.
- **WonderSwan orientation:** a landscape game starts across; a copy with its footer's upright
  bit set starts upright (144 x 224 at 3x), checked in player screenshots on the build machine.
- **PC Engine CD, on the RG DS+** with an owned `syscard3.pce` (read in place; it carries a
  512-byte copier header, which the core skips itself: a headed and a stripped copy boot the System
  Card to identical frames on the build machine) and HuC's CD example (`overlay.cue`, built from
  HuC's sources): the System Card loads the disc's first program; 352 x 240, 2.19 / 2.89 ms.
- **State continuation, PC Engine on the device:** the picture continues identically; the sound
  is off by about 2 samples in 10 frames (the core emits a fractional 737.1 samples a frame and
  doesn't keep its running fraction in the state). Harmless; on the build machine it matched.
- **Not checked:** the Disk System and SG-1000 (no free homebrew found);
  real games; the panels, buttons and sound on the device; DSlot's pages for these systems.

## PlayStation (2026-10-21)

Core: PCSX ReARMed at c881679 (r26), built pinned with the ARM64 dynarec (ari64). Game: an
owned Gran Turismo (USA) (Rev 1), a 410 MB `.chd` on the SD card, read in place; no BIOS (the
core's own, HLE).

- **On the RG DS+**, headless (`nibcase-test --bench`): from boot through the intros, 3600 frames,
  p50 2.14 ms, p99 14.79 ms; through the menus into Arcade mode's car selection (3D car drawn),
  4200 frames, p50 2.05 ms, p99 14.60 ms. The 99th percentile is near a whole frame: some frames
  cost much more than the rest (disc reads from the CHD and recompiling are the likely cause; not
  yet profiled). nibcase's pacer starts such frames before the vblank.
- **Not reached by scripted presses:** a race (a 9000-frame run ended on a loading screen). Race
  cost, the panels, buttons, sound, a two-disc `.m3u`, the DualShock and a real BIOS are still to
  be checked in play.

## PlayStation: PCSX ReARMed 7392607 (2026-12-07)

The core's pin moved from c881679 to 7392607 (upstream HEAD): CD seek and reset fixes, `.pbp`
track lengths, save states that kept a memory block at address 0, recompiler invalidation, and
gpu_neon converted to arm64 assembly (this build's GPU; the Lightrec fixes don't apply, it uses
ari64). Game: the user's Gran Turismo 2 (USA) (Arcade Mode) (Rev 1) `.chd` on the DS card, no
BIOS. Old and new core run the same way on the RG DS+, headless, one run each:

| Run | Old p50 / p99 | New p50 / p99 | Video | Audio |
|---|---|---|---|---|
| Boot and intro FMV, 3600 frames, `--state-check` | 1.78 / 11.43 ms | 1.85 / 7.01 ms | same | same |
| Start, then Cross every 300 frames into an Arcade race (lap 1 drawn), 9000 frames | 4.12 / 10.73 ms | 3.85 / 6.88 ms | same | differs |

The race's video hash is identical over all 9000 frames. Its audio differs: the music comes from
the disc and upstream changed the CD drive's seek and reset timing (`cdrom.c`), so it is not yet
heard on the device. Both state checks passed; memory peak 99-154 MB.

## Game Gear / Master System: Gearsystem ed987d1 (2026-12-07)

The core's pin moved from 66fe790 (3.9.22) to ed987d1 (3.9.27, upstream HEAD, 89 commits). Game:
Sonic The Hedgehog 2 (World), Game Gear, zipped, from the DS card. Old and new core on the RG DS+,
headless, one run each:

| Run | Old p50 / p99 | New p50 / p99 | Video | Audio |
|---|---|---|---|---|
| Boot and title, 3600 frames, `--state-check` | 2.36 / 2.85 ms | 1.69 / 2.20 ms | same | same |
| Start, then right and jump into the first act, 3600 frames | 2.42 / 2.91 ms | 1.72 / 2.16 ms | same | same |

Both state checks passed; the new core is about 29% faster per frame.

## Arcade: FBNeo 74126b8 (2026-12-07)

The core's pin moved from d15071a to 74126b8 (upstream HEAD, 437 commits). Game: Robby Roto
(`robby.zip`, Bally/Midway MCR), from the nibOS card. Old and new core on the RG DS+, headless,
one run each:

| Run | Old p50 / p99 | New p50 / p99 | Video | Audio |
|---|---|---|---|---|
| Boot and attract, 3600 frames, `--state-check` | 4.51 / 4.71 ms | 4.49 / 5.01 ms | same | same |
| Coin, start, moves and fire, 3600 frames | 3.55 / 4.68 ms | 3.55 / 4.66 ms | same | same |

Both state checks passed. Only one MCR game was run; the other 436 commits' drivers weren't.

## Game Gear / Master System and arcade: Gearsystem 82c7ed2, FBNeo 8bdc56a (2026-12-09)

Gearsystem ed987d1 → 82c7ed2 (upstream HEAD, 6 commits: desktop file dialogs, MCP, Linux
package flags) and FBNeo 74126b8 → 8bdc56a (upstream HEAD, 30 commits: input, sound cores,
Namco System 22, Atari System 2, Konami GX, Model 2 and Neo Geo zoom fixes). Same games as
2026-12-07, old and new core on the RG DS+, headless, one run each:

| Run | Old p50 / p99 | New p50 / p99 | Video | Audio |
|---|---|---|---|---|
| Sonic 2 (GG), boot and title, 3600 frames, `--state-check` | 1.69 / 2.13 ms | 1.69 / 2.16 ms | same | same |
| Sonic 2 (GG), presses into play, 3600 frames | 1.72 / 2.22 ms | 1.71 / 2.18 ms | same | same |
| Robby Roto, boot and attract, 3600 frames, `--state-check` | 4.49 / 4.82 ms | 4.50 / 4.74 ms | same | same |
| Robby Roto, coin, start and moves, 3600 frames | 3.51 / 4.67 ms | 3.51 / 4.94 ms | same | same |

All four state checks passed. FBNeo's changed drivers (System 22, System 2, GX, Model 2, Neo
Geo) weren't run.

## RetroAchievements (2026-10-28)

nibcase 0.2.0 (nibkit 0.2.1's nib-cheevos), the DS+ on nibOS 0.1.0-alpha6, signed in as DSlot
signs in (its token file and `RA_*` environment), each game started in DSlot's command form under
`timeout -s KILL` with DSlot stopped. The placard each gave (`cheevos: <title> -- <standing>`):

| System | Core | Game | Placard |
|---|---|---|---|
| SNES | Snes9x 1.63 | Donkey Kong Country (U) (V1.2), `.smc` | Casual: 0 of 71 unlocked (game 337, 149/149 addresses valid) |
| NES | Nestopia 2.0.0 | Contra (USA); Super Mario Bros. 3 (USA) (Rev 1) | 0 of 40 (1447); 0 of 89 (1995) |
| Mega Drive | BlastEm 1.0.1-pre | Aladdin (USA), zipped; Sonic the Hedgehog | 0 of 21 (2); 0 of 35 (1) |
| Game Gear | Gearsystem 3.9.22 | Crystal Warriors (USA, Europe), zipped | 0 of 73 (11711) |
| Lynx | Handy 0.97 | California Games, `lynxboot.img` by `--bios` | 0 of 14 (11482) |
| PlayStation | PCSX ReARMed r26 | Gran Turismo (USA) (Rev 1), `.chd`, HLE BIOS | 0 of 68 (11320, 112/112 addresses valid) |

The placard is drawn as nibkit's toast at the top screen's bottom right. With
`--option snes9x_region=pal` the set paused: "Achievements paused -- Console Region (Reload
Core): PAL is not allowed". BlastEm's RAM byte order matches the service's: Sonic's game mode,
0x04 at the 68000's $FFF600 on the title screen, read at the service's $F601 (`NIBCASE_PEEK`), as
the game's set reads it (`0xHf601`).

Not checked: an unlock, its badge and the progress and challenge indicators on the device (the
session's tests in nib-cheevos play them against a scripted service); a save state's progress on
the device (its container is tested). Master System (Stalactites), Neo Geo Pocket (Asteroids
Neo), WonderSwan (Rotate Dungeon, One Last Lap) and PC Engine (HuC's shmup) ran up to the
service, which doesn't know these homebrew dumps; HuC's CD example isn't a PC Engine CD to rhash.
SG-1000 and the Disk System: no game. Those systems stay undeclared.

## Mega Drive buttons (2026-10-28)

BlastEm names its buttons A, B, C, X, Y, Z, Mode and Start; nibcase laid them out as `Y=A B=B A=C
X=X L=Y R=Z Select=Mode Start=Start`. On the DS+, Aladdin (USA) in the Agrabah market, keys typed
through a virtual keyboard (uinput): holding the DS+'s A made Aladdin jump; holding R did nothing
(the six-button pad's Z, which Aladdin doesn't read), and nothing else of Aladdin's is on L or R.

## PSP (2026-11-07)

Core: PPSSPP v1.20.4, built from its release tag for OpenGL ES with the ARM64 JIT
(`packaging/cores/ppsspp`). Not yet run on the DS+ (the device was off the network): these runs
were in the `rgbuild` VM (aarch64 Arch Linux ARM) on Mesa 26.2's llvmpipe, OpenGL ES 3.2, with
PSP test programs (pspautotests' demos, read in place, never committed).

- **The GPU path:** the core asks for OpenGL ES 2 and gets Mesa's 3.2; nibcase reads its version
  and uses pixel-pack buffers. Context reset after the load, frames of 480 x 270, the context
  destroyed at the end. A hello-world's text comes out top first and in its colours; a spinning
  textured cube draws (`cubevfpu`).
- **The framebuffer from another thread:** PPSSPP asks for it from its emulation thread, where
  the call's context isn't set: until the name was kept for any thread, it drew into
  framebuffer 0 and every frame was black.
- **States:** with the PSP-1000 model a state continues identically (`--state-check`); the 64 MB
  model's are over 64 MiB and aren't kept.
- **RetroAchievements:** an `EBOOT.PBP` hashed; rcheevos mapped 32 MiB of RAM from $000000
  (0x800000 bytes, then 0x1800000) and the upper half as filler; the sign-in (a dummy token) was
  refused, as it should be.
- **The player headless:** the assets linked into `~/.local/share/nibcase/PSP/PPSSPP/`, the
  core's memory stick made in the saves folder (`PSP/SAVEDATA`, `PSP/SYSTEM`).
- **The description:** `[achievements] systems = ["PSP"]`, 41 options, Backend and cheats hidden,
  PSP model defaulting to the PSP-1000.

**Owned games (CSO), the same day.** Four UMDs as CSOs (Burnout Legends, Burnout Dominator,
LocoRoco, Ridge Racer 2) hash through nib-cheevos' CSO reader in about 0.2 s each on the Mac, and
the service knows each hash (its game ids 3185, 3189, 10523, 18080). LocoRoco boots in the VM's
player to its language screen, shown at 960 x 540 in the top panel's middle, and its resume state
with the PSP-1000 model is 40 MB (41,950,384 bytes), under the 64 MiB kept.

Booting takes the core's loader thread a moment: a bench of 60 frames ends before the program
starts (p50 0.04 ms); use thousands of frames.

### On the DS+ (2026-11-07)

An older dev card (DSlot 0.3.1 under it) with DSlot 0.5.0, nibcase and the core installed; Mesa
26.2.4 (nibOS's), OpenGL ES 3.1 on the Mali-G52 (Panfrost). Games read in place from the second
card. Costs are the player's (`NIBCASE_DEBUG=frames`): the core's time a frame, run as DSlot runs
it on KMS, over frames 600-1200 or 1800-2400, without input (menus, intros and the title screens).

**Reading frames back was the cost.** Through the pixel-pack buffers (`nibcase-test --bench`) every
frame cost at least 11 ms at 1x and 39 ms at 2x, a flag menu too. `NIBCASE_DEBUG=gl` split it:
reading back 10.1 ms of the 11.3 (glReadPixels into the buffer 6.1, the mapped buffer's copy 3.9;
waiting for the GPU 0.02), at 2x 38.4 of 39.7. Turning Panfrost's AFBC off (`PAN_MESA_DEBUG=noafbc`)
made it worse (24 and 91 ms). Drawing from the exported dma-buf (Panfrost's AFBC modifier
`0x800000000000351`) removed it:

| Game (screen) | 1x | 2x |
|---|---|---|
| Ridge Racer 2 (its Rally-X intro) | 4.4 ms | 4.5 ms |
| Burnout Dominator | 4.5 ms | 4.9 ms |
| LocoRoco (language menu) | 6.2 ms | 3.8 ms |
| God of War: Chains of Olympus (title) | 18-30 ms | 32-55 ms |

**God of War's options**, each against the defaults at 1x: only Skip Buffer Effects changes its cost
(18.5 to 2.3 ms: the game is bound by drawing its effects into textures), and it breaks effects,
so it stays the player's choice per game. Anisotropic filtering off, spline quality Low,
duplicate frames off, lazy texture caching and lower resolution for effects are within 1 ms;
software skinning off is slower (27 ms). The defaults stay the core's but for the backend and the
PSP-1000. The SoC stayed under 57 °C, charging from 9 %.

The first 600 frames hold the game's load (a frame up to 340 ms): a core torn down then, while
its loader thread runs (the player failing at start: no sound device, run without DSlot's
environment), crashes PPSSPP; the player now says why it stopped before tearing it down.

**A race, from the player's resume state (Ridge Racer 2, 2026-11-07).** Its sound broke up in
play. From the state the player quit with, mid-race: the core 19.5 ms a frame (frames 600-1300),
over the 16.7 of a frame, so the sound queue runs dry. Neither the GPU's clock (pinned at 800 MHz:
19.5 ms; the governor leaves it at 600) nor Skip GPU Readbacks (19.4) nor Panfrost without AFBC
(23.9) helps; Skip Buffer Effects makes it 2.2 ms and the screen white. Over 5 s nibcase's main
thread, where PPSSPP's GL commands run (inside `retro_run`), used 93 % of a core, its emulation
thread 30 %: the race is bound by the CPU's cost of driving Panfrost through OpenGL (the game's
effects drawn into textures, a render target after another), not by the GPU or the emulation.

**Resuming:** PPSSPP boots a game on a loader thread, so just after the load it has no states
(`retro_serialize_size` is 0) and the player didn't resume. The resume now waits after each frame
until the core has states (at most ten seconds), and quitting before then leaves the resume state
as it was.

**The race profiled (perf, 8 s of it, an unstripped core).** In nibcase's main thread `retro_run`
was 62 %, PPSSPP's `GLQueueRunner::PerformCopy` 25 % of it, with about 21 % in the kernel and 13 %
in `drmIoctl` under it, and `memcpy` 8 %; Mesa's driver 42 % of all samples. PPSSPP copies its
framebuffers into one another with glCopyImageSubData, which Panfrost (OpenGL ES 3.1, the copy an
extension, EXT/OES_copy_image) does on the CPU after waiting for the GPU. Hidden from the core
(`MESA_EXTENSION_OVERRIDE=-GL_EXT_copy_image -GL_OES_copy_image`, `systems::CORE_ENV`), it blits
on the GPU instead:

| Game (screen) | With the extension | Without |
|---|---|---|
| Ridge Racer 2 (a race, from the resume state) | 19.6 ms | 12.1-12.7 ms, worst 16.3 |
| God of War (the title) | 19.3 ms | 13.5 ms |
| LocoRoco (its menu) | 6.5 ms | 3.9 ms |
| Burnout Dominator | 4.8 ms | 4.8 ms |

Screenshots with and without match (LocoRoco exactly, the others within 0.16 % RMSE, a frame's
timing). Later in the same race, past frame 1200 without input, a block cost 21 ms: not yet looked
into.

**The display controller and the dma-buf (2026-11-07).** Importing the core's exported colour
buffer into SDL's display (KMS, card0) made the Rockchip display driver map it too:
`rockchip_gem_iommu_map: failed to map buffer: size=0` at every launch, harmless at first; after
about 80 launches `rockchip_gem_prime_import_sg_table: failed to import sg table: -12` and every
GPU game's frame was white until a reboot. The core's context is now made in the top renderer's
share group and its frames copied on the GPU: no buffer is imported, no error is logged. On the
panel the picture is right (looked at); a `--screenshot` of the player in this mode comes out
white, which isn't understood yet; `nibcase-test --bench --frame` reads frames back correctly.

**Mesa: the index bounds (nibOS's Mesa, `rootfs/mesa/0001-...patch`).** Profiled with an
unstripped build of nibOS's Mesa, the race's hottest function was Panfrost's fallback for a draw's
index bounds, `u_vbuf_get_minmax_index_mapped` (9 % of all samples): PPSSPP streams new indices
every frame, so Panfrost's bounds cache misses, and the scan reads them one at a time from a
write-combined mapping. The patch copies the draw's indices out with one memcpy and scans the
copy. From the race's resume state, three runs each, frames 600-1200: 15.1, 14.4, 15.0 ms without
it; 12.3, 12.4, 12.5 ms with it, every frame then on the panel's refresh (16.68 ms).

## Arcade through FinalBurn Neo (2026-11-07)

- **Sets:** MAME's free non-commercial sets from mamedev.org/roms that FinalBurn Neo's DAT lists
  (alienar, circus, crash, fax, gridlee, hardhat, ripcord, robby, robotbwl, sidetrac, spectar,
  targ, teetert), downloaded for testing only, never into this repository.
- **In the VM** (`nibcase-test --bench ... --system ARCADE --frames 1800`): eight played at
  0.1-0.4 ms a frame; `--state-check` continuation matched for gridlee, robby, teetert, hardhat
  and circus. Alien Arena's free set lacks `sg.snd`, which FinalBurn Neo's set wants: refused,
  a set mismatch (the core names the missing file).
- **On the DS+** (the fbneo-branch nibcase from `/tmp`, the core extracted beside it, DSlot
  stopped for the runs and started after): Robby Roto (352 x 240) the core 6.7 ms on average,
  Gridlee (256 x 240) 5.0, Teeter Torture (256 x 256) 7.2; 11 ms at worst, no frame over 16.7.
  The picture is at the cabinet's 4:3 by whole steps of height (Robby 960 x 720). Gridlee's
  EEPROM is written to the game's saves folder (`fbneo/gridlee.fs`).
- **DSlot** (headless, `--shot`): the Arcade page lists the 13 sets by their titles, year and
  maker from `arcade.tsv`; `neogeo.zip` beside them isn't shown.
- **Not checked yet:** Neo Geo and CPS games (they need BIOS sets and games the player owns),
  the six-button layout, vertical games on the panel, a RetroAchievements placard, the options
  in DSlot's settings (FinalBurn Neo declares its options only once a game is loaded, so the
  description has none).

## Sega's systems through PicoDrive (2026-11-07)

- **Core:** `libretro-picodrive`, built pinned at 1890c29 (PicoDrive 2.05) with
  `platform=unix -mcpu=cortex-a55`; the build's flags include `-DDRC_SH2` (the 32X's SH-2
  recompiler). Its description is written with priority 90, so blastem and gearsystem stay the
  Mega Drive's, Master System's, Game Gear's and SG-1000's defaults.
- **In the VM** (`nibcase-test --bench ... --frames 1800`): Sonic the Hedgehog (`MD`, 320 x 224)
  p50 0.20 ms, p99 0.30; Stalactites (`SMS`, homebrew, 256 x 192) p50 0.08 ms, p99 0.10.
  `--state-check`: Stalactites' video and audio continuation match; Sonic's video matches and
  its audio doesn't from the first sample (the count does, 14,700 of 14,700), as BlastEm's
  doesn't always: a resumed game's first moment of sound may differ.
- **On the DS+** (the picodrive-branch nibcase as `/usr/local/bin/nibcase-arcade`, DSlot stopped
  for the runs and started after; `NIBCASE_DEBUG=frames`, 25 s a game): Sonic the Hedgehog through
  PicoDrive the core 5.5 ms on average, 8.3 at worst, drawing 1.6; through BlastEm, for
  comparison, the core 9.7 ms on average, 16.9 at worst (1 frame of 360 over 16.7), drawing 6.8.
  Stalactites (SMS) through PicoDrive the core 4.2 ms on average, 6.5 at worst. The Mega-CD
  message below shows there too, and DSlot made `Roms/SEGACD`, `Roms/32X` and `Roms/PICO` with
  their READMEs (the Mega-CD's naming the three BIOS files).
- **8-bit, Gearsystem against PicoDrive on the DS+** (the same way, 25 s a game, the core's
  time a frame on average / at worst; no frame over 16.7 on either):

  | Game | Gearsystem | PicoDrive |
  |---|---|---|
  | Sonic the Hedgehog - Triple Trouble (GG) | 6.1 / 8.5 ms | 3.7 / 5.6 ms |
  | GG Aleste (GG) | 5.0 / 7.5 ms | 3.4 / 4.6 ms |
  | Streets of Rage 2 (GG) | 5.2 / 8.0 ms | 3.6 / 5.7 ms |
  | Stalactites (SMS, homebrew) | 5.2 / 7.9 ms | 4.3 / 5.8 ms |

  Gearsystem has half the frame to spare at worst, so it stays the 8-bit systems' default (the
  more accurate core there); PicoDrive is the Emulator row's other choice. Gunstar Heroes (GG)
  was refused by both, "corrupt deflate stream": the zip on that card is damaged (Python's
  zipfile can't read it either). No SG-1000 game was at hand.
- **Mega-CD without a BIOS:** the player stops before loading with "no Mega-CD BIOS in
  `<dir>`: add the one for the disc's region (bios_CD_U.bin, bios_CD_E.bin, bios_CD_J.bin)".
- **Not yet checked:** a Mega-CD disc (no BIOS here), a 32X game and a Pico game;
  RetroAchievements through PicoDrive (its description declares MD and GG, which were
  checked through BlastEm and Gearsystem, not PicoDrive).

## Virtual Boy, Pokémon Mini and Watara Supervision (2026-12-11)

Built and run in the aarch64 build machine only (an Apple silicon VM): **nothing here was run on
the RG DS+**, and a frame's cost there says nothing about the Cortex-A55, so none is given as
one. "Runs" below means it ran there.

- **Cores**, each built pinned with `platform=unix` and `-mcpu=cortex-a55` from
  `packaging/cores/`: Beetle VB 3d8052c (`mednafen_vb`, reports v1.31.0), PokeMini 132111b
  (`pokemini`, v0.60), Potator 227c5f6 (`potator`, 1.0.5). None is in Arch Linux ARM's
  repositories.
- **Test programs** (free, fetched from their authors' pages or built here; none committed):
  Virtual Boy, Capitán Sevilla 3D's public demo and the VUEngine Platformer Demo (VUEngine's
  releases, MIT); Pokémon Mini, deathtrap (gameblabla) and pokemon-mini-controller-test 1.0.0
  (gus33000, MIT); Supervision, cc65's `samples/supervision/hello.c` and an original pad test
  (a block for each pad bit, a bar moving every frame, a tone while A is held), both built with
  cc65's `-t supervision`. No Supervision homebrew game was found to download.
- **`nibcase-test --describe`**: each description names its one system (`VB`, `POKE`,
  `SUPERVISION`), priority 100, no `[achievements]`. Beetle VB: 6 of its 8 options (VR and Right
  analog to digital hidden). PokeMini: 12 of 13 (Controller Rumble Level hidden), Video Scale's
  default 5x. Potator: its 4.
- **`nibcase-test --bench ... --frames 1800 --state-check`**, all of which run:

  | Game | Picture | `--state-check` |
  |---|---|---|
  | Capitán Sevilla 3D demo (VB) | 384 x 224, 50.27 Hz | video and audio continuation match |
  | VUEngine Platformer Demo (VB) | 384 x 224 | the picture continues identically; the sound differs from the first sample (17,544 of 17,544 samples); Capitán Sevilla's at 900 frames differed by count alone (17,544 against 17,546, the common samples equal). The check stays strict and reports it: a resumed game's first moment of sound may differ, as PicoDrive's and BlastEm's does |
  | deathtrap, controller test (Pokémon Mini) | 480 x 320 (Video Scale 5x), 60 Hz | video and audio continuation match |
  | hello, pad test (Supervision) | 160 x 160, 60 Hz | video and audio continuation match |

- **The Virtual Boy's picture:** with the core's defaults a frame is red only (green and blue 0
  in every pixel). In a scene with depth (the Platformer Demo's first level, frame 1500) the
  default frame equals the left half of the core's Side-by-side frame exactly and differs from
  its right half: one eye's picture, flat. VR on or off, and Right analog to digital, change
  nothing in nibcase (identical frames): hidden.
- **The Virtual Boy's pad:** the core names the right D-pad on R2 (left), L2 (up), L3 (down) and
  R3 (right); the player's log then reads `...; the stick is the right D-pad`. The stick's route
  is unit-tested (`layout.rs`: each way, a diagonal, the dead zone, L2 and R2 silent); the bench
  passes no stick, so **it has not been played**.
- **The Pokémon Mini's picture:** Video Scale 5x gives 480 x 320 with no option passed, in the
  description and at load (the option is read at load). On the build machine the Dot Matrix
  filter at 5x costs about a tenth more a frame than no filter (p50 0.23 against 0.21 ms,
  deathtrap), and 5x about a third more than 4x (0.23 against 0.17 ms): small against 16.7 ms
  there, to be measured on the device.
- **The Pokémon Mini's rumble:** the core asks for `RETRO_ENVIRONMENT_GET_RUMBLE_INTERFACE`
  (call 23); nibcase logs `unsupported environment call 23` and the core `Rumble environment not
  supported`. Not passed on.
- **The Supervision's pad and sound:** with A and Right held the pad test fills the blocks of
  bits 5 and 0 (the console's A and Right) and the sound's hash changes (the tone).
- **The player, headless** (`SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy nibcase ...
  --screenshot`): the top panel shows the Virtual Boy at 768 x 448, the Pokémon Mini at 960 x
  640 and the Supervision at 640 x 640. Each quits with a resume state (`<game>.auto.state`);
  a second run resumes (its third frame differs from a fresh start's, and for the Virtual Boy
  equals where it was left); `--pause` draws the menu, with the Pokémon Mini's BIOS note; SIGTERM
  while playing saves the resume state and exits 0. Beetle VB keeps `<game>.srm` (65,536 bytes);
  PokeMini writes `<game>.eep` (8,192 bytes) in the game's saves folder itself.
- **The packaged cores** (`libretro-beetle-vb`, `libretro-pokemini`, `libretro-potator`, built
  with makepkg from `packaging/cores/`) give the same frames as the hand-built ones, from a
  `.zip` holding the game too; a Supervision game named `.bin` in a `SUPERVISION` folder is
  played by Potator.
- **Memory for RetroAchievements:** asked of each core through libretro with a game loaded
  (docs/retroachievements.md has the table).
- **Not checked:** anything on the RG DS+ (cost, the panels, sound, the stick, Back and the
  menu's buttons in hand); a commercial game of any of the three; the Pokémon Mini with the
  console's own `bios.min`; RetroAchievements beyond the memory each core shows.

## Atari 2600 and 7800 (2026-12-11)

Checked in the build machine only (an aarch64 Arch Linux ARM VM on Apple silicon): the RG DS+
was not used. Times from it say that a core runs and how two cores compare, not what either
costs on the DS+'s Cortex-A55.

- **Cores**, built from `packaging/cores/<core>/PKGBUILD` with `-mcpu=cortex-a55`:
  `libretro-stella` 20250102-1, Stella's own libretro port at its 7.0c release (c4016ea; it
  reports `Stella 7.0 c4016ea48`, 60 Hz, 31,440 Hz sound, 160 x 228), and `libretro-prosystem`
  20260822-1 (8a88014; `ProSystem 1.3e 8a88014`, 60 Hz, 320 x 223). Both GPL-2.0-or-later by
  their own licence files and source notices (ProSystem's BupChip sound, `bupboop/`, zlib-style).
  Neither is in Arch Linux ARM's repositories.
- **Games:** 2048 for the Atari 2600 (Carlos Duarte do Nascimento, MIT; `2048.bin` from
  https://github.com/unwiredben/2048-2600, sha256 `7f8d0bf2...6cdeae`), and two original test
  programs from `tools/atari-smoke.py` (`Smoke.a26`: 262 lines a frame, a background that changes
  every line and frame, a playfield coloured by the joystick port and widened by fire, a quiet
  tone; `Smoke.a78`: a display list list of sixteen zones, a block that moves every frame, a
  colour from the joystick port, a quiet tone, an A78 header). No free Atari 7800 game was
  used: the 7800basic samples come as source, and building them needs its compiler and dasm,
  which weren't built here. Stella's own repository carries homebrew for its profiling builds
  "by courtesy of" their authors, for that use only: not used.
- **Stella against stella2014** (`nibcase-test --bench`, 3600 frames, p50 / p99 ms, the VM):

  | Game | Stella 7.0c | stella2014 (7d1361e, Stella 3.9.3) |
  |---|---|---|
  | 2048 | 0.42 / 0.57 | 0.13 / 0.16 |
  | Smoke.a26 | 0.58 / 1.01 | 0.10 / 0.18 |

  The current Stella takes three to six times the old one's time a frame on these two, both
  far inside a frame in the VM. It is the one registered: its TIA is the accurate one, it
  knows the carts made since 2014 (the ARM-assisted ones among them, which neither of these
  games is), and it is maintained. stella2014 isn't packaged. **The DS+ has to say whether
  that holds there**: if Stella's p99 nears 16.7 ms on an ordinary game, stella2014 is the
  fallback (`libretro/stella2014-libretro` 7d1361e, GPL-2.0, `make platform=unix`; its names
  for the console's switches are Stella's, so the button table applies).
- **ProSystem**, `Smoke.a78`, 3600 frames: p50 0.16 ms, p99 0.46.
- **States** (`--state-check`): 2048's video and sound continue identically through Stella.
  Both test programs' video continues identically through Stella and ProSystem and their tone
  doesn't, from the first samples (the count matches, 10,480 of 10,480), as PicoDrive's and
  BlastEm's don't: a resumed game's first moment of sound may differ. (2048 is silent in the
  frames compared.)
- **Input:** a D-pad press or fire in the bench changes each test program's picture (Stella,
  stella2014 and ProSystem read port 0's joypad). Stella describes its buttons as B Fire, A
  Trigger, Y Booster, Select, Start Reset, L / R Left / Right Difficulty A, L2 / R2 Difficulty
  B, L3 Color, R3 Black/White; the player logs `buttons: Atari 2600 pad: X=Color
  Y=Black/White`. ProSystem: B 1, A 2, X Console Reset, Select Console Select, Start Console
  Pause, L / R Left / Right Difficulty, played as the core has them.
- **The player** (SDL's dummy drivers, `--frames 240 --screenshot`): 2048 and `Smoke.a26` are
  drawn 960 x 684 on the top panel (the test program's 192 lines 576 rows tall: 6 x 3 panel
  pixels each), `Smoke.a78` 960 x 669; the bottom panel dark. A paused screenshot shows the
  Play page with its Controls list. SIGTERM after 3 s: exit 0 and a resume state written
  (`2048.auto.state` 5,785 bytes, `Smoke.auto.state` 57,072 for the 7800), read again by the
  next run.
- **Zips:** `Smoke.a78.zip` plays through ProSystem. Stella refuses a zipped cart, `.a26` or
  `.bin` inside (`ERROR: Unrecognized ROM file type`: nibcase hands a cart core the bytes
  under the zip's name, and Stella goes by the name), so the Atari 2600 takes no zips.
- **Descriptions** (`nibcase-test --describe`): Stella's 11 options and ProSystem's 4 are
  declared for `A2600` and `A7800`, priority 100, no `[achievements]`.
- **Stella prints "File open/read error"** once at load on stderr; the game plays. Not looked
  into.
- **Unsupported environment calls**, logged once each: ProSystem 65, 66 and 65581; none for
  Stella.
- **Not checked:** anything on the DS+ (the cores' cost there, the picture on the panels, the
  buttons in hand, sound); a paddle game, a Booster Grip, keypad or driving-controller game;
  PAL games; ARM-assisted 2600 carts; any real 7800 game, the 7800's High Score Cartridge and
  its BIOS; DSlot starting a game of either; RetroAchievements
  ([RetroAchievements](retroachievements.md): nibkit has to name the consoles first).

## ColecoVision, Intellivision and Vectrex (2026-12-11)

Build machine only (aarch64 Arch Linux VM, Mesa's llvmpipe for OpenGL ES): nothing was
installed or run on the DS+. Only the Vectrex can play anything there: the other two need the
player's BIOS, and none was downloaded.

- **Cores**, built pinned with `-mcpu=cortex-a55` from `packaging/cores/`: Gearcoleco c6412a6
  (1.8.2 and 11 commits, GPL-3.0), FreeIntv 23fdc03 (GPL-2.0-or-later), vecx dccff54 (GPL-3.0,
  `HAS_GPU=1 HAS_GLES=1 GLES3=1`). `nibcase-test --describe` writes each one's description:
  `COLECO` with 8 of Gearcoleco's options (the ADAM's and spinners' hidden), `INTV` with 1,
  `VECTREX` with 12 (`vecx_res_hw` default 618x768, `vecx_res_multi` 2).
- **BIOS required.** With an empty folder: `nibcase: ColecoVision needs colecovision.rom in
  bios-empty (or use --bios DIR)`; `nibcase: Intellivision needs exec.bin and grom.bin in
  bios-empty (or use --bios DIR)`; with a placeholder `exec.bin` only, `Intellivision needs
  grom.bin in ...`. Without nibcase's check Gearcoleco refuses the game ("OS-7 BIOS missing")
  and FreeIntv starts and halts.
- **ColecoVision** with placeholders (8,192 zero bytes as `colecovision.rom`; a cart of zeros
  after the `AA 55` header): the core starts, 256 x 192 at 59.92 Hz, a run p50 0.19 ms, p99
  0.24; `--state-check`: video and audio continuation match. It asks for the pad's buttons
  (bitmask) and both sticks of ports 0 and 1; its descriptors are the layout `keypad.rs` sends
  ("Keypad 1" on Y ... "Keypad 8" on R3, `*` Start, `#` Select). In the player (dummy video
  driver, `--screenshot`), the bottom panel shows the game's name and the twelve keys. Resume
  point written at the end of a run and on SIGTERM, and loaded by the next start ("Loading
  state"). **No game was played, and no key press was seen to reach a game.**
- **Intellivision** with placeholders (zeros as `exec.bin` and `grom.bin`) and 4-Tris: the cart
  loads ("Cartridge database match: memory map 0"), 352 x 224 at 60 Hz, and the CPU halts at
  once, as it must on an empty Executive ROM. `--state-check` matches (of a halted machine);
  the resume point is written at the end of a run and on SIGTERM. **Nothing was played.**
- **Vectrex**, the core's built-in Mine Storm (a cart of zeros, which the system ROM turns down)
  and an original test cart (its header, then a loop that prints STICK, or FIRE while a button
  is held, at the stick's position), 1,800 frames each:

  | Run | Renderer | Size | p50 | p99 |
  |---|---|---|---|---|
  | Mine Storm | GPU (llvmpipe) | 618 x 768 | 2.99 ms | 13.9 ms |
  | Mine Storm | Software | 660 x 820 | 0.75 ms | 3.38 ms |
  | Test cart | GPU (llvmpipe) | 618 x 768 | 1.21 ms | 7.38 ms |

  llvmpipe draws on the CPU, so the GPU rows say nothing about the DS+'s Mali. The frames are
  upright, 618 x 768, lines with their glow, and the player shows them at that size in the
  middle of the top panel (Scale Fit), the bottom panel dark. On the test cart, 900 frames
  with `--press A@895` end on the word FIRE, and with `--press Right@895` or `Up@895` on the
  word moved (the D-pad as the stick at full tilt); the stick itself wasn't scripted. A resume point written after 1,500 frames of Mine Storm's
  demonstration starts the next run in the minefield, not at the title; SIGTERM writes one.
- **vecx's save states aren't sample-exact.** `--state-check` fails in both renderers:
  `save-state continuation differs: video_match=true, audio_match=false,
  audio_samples=75004/75002` (75004/75006 on the test cart). The picture continues the same;
  the sound after a load is two samples out over 20 frames. Resuming works; it is not the
  bit-for-bit continuation the other cores give.
- **Automated:** `systems.rs` (the three systems, their files, BIOS and defaults), `main.rs`
  (a system needing two BIOS files names the missing ones), `keypad.rs` (each key sent as
  Gearcoleco reads it, a tap held and let go, the stick kept from the core, keys found by
  touch), `settings.rs` (the defaults), `registration.rs` (the three descriptions).
- **Not checked:** everything on the DS+ (see the table above); any ColecoVision or
  Intellivision game; Gearcoleco's reading of 9 and 0 from the axes with a real game;
  RetroAchievements (see [RetroAchievements](retroachievements.md)).

## SuperGrafx, PC-FX and Neo Geo CD (2026-12-11)

Build machine only (the ARM VM); nothing here was run on the RG DS+.

- **Cores:** Beetle SuperGrafx from Arch Linux ARM's package (`20261006.014627.g9c11dcd213a7-1`,
  upstream 9c11dcd, "v1.29.0"); Beetle PC-FX built pinned at c1650ba ("v0.9.36.5") and NeoCD at
  b1e04c7 ("2022") from `packaging/cores/`, both with `-mcpu=cortex-a55`. `nibcase-test
  --describe` gives 27, 10 and 7 options, for `SGFX`, `PCFX` and `NEOCD` alone, priority 100.
- **SuperGrafx** (`sgx_test.sgx`, HuC's SuperGrafx example, built from pce-devel/huc 54f5c73):
  1800 frames, 256 x 240, p50 0.26 ms, p99 0.37; the picture shows "SGX hardware found" and
  both layers. The same file named `.pce`: plays as a PC Engine (the example halts, "SGX not
  hardware found"); with `sgx_forcesgx=enabled`, the same frames as the `.sgx`. Zipped: the same
  frames. Through Beetle PCE Fast: loads, no SuperGrafx hardware. A PC Engine game (HuC's shmup)
  through both cores: identical frames, p50 0.17 and 0.18 ms.
- **SuperGrafx states:** `--state-check` continues the picture identically; the sound is 2
  samples off in 10 frames (14744 / 14742), the same result Beetle PCE Fast gives here and on
  the device (above). In the player (SDL's dummy drivers): 768 x 672 on the top screen (3x), a
  resume state and the 2 KiB backup RAM written at exit and on SIGTERM (exit 0).
- **PC-FX without `pcfx.rom`:** "PC-FX needs pcfx.rom in `<dir>` (or use --bios DIR)". With a
  placeholder file (a megabyte of zeros, no BIOS at all) and a blank one-track cue made for the
  test, the core loads and runs 1800 frames (256 x 232, p50 1.39 ms, p99 3.13; a black picture:
  nothing boots). An `.m3u` naming the cue loads the same. `--state-check`: the picture
  continues, the sound 2 samples off in 10 frames as above. The player writes the resume state
  and a 64 KiB backup RAM, and says "PC-FX pad: Y=III B=II A=I X=IV L=V R=VI Select=Select
  Start=Run". No PC-FX program was run: the core needs the BIOS to boot anything, and none was
  used.
- **Neo Geo CD without a BIOS:** "no Neo Geo CD BIOS in `<dir>`/neocd: add your console's
  (neocd_z.rom, ...)", exit 1. With a placeholder in `BIOS/neocd/` (zeros) nibcase links it into
  its own folder (the link resolves; one left from another card is removed) and starts; the
  core passes the file over ("No BIOS found. Falling back to the built-in high level BIOS,
  which is incomplete") and, on the blank cue, "HLE BIOS: this is not an ISO 9660 disc": 1800
  frames of black, 304 x 224, p50 0.13 ms, `--state-check` matching. A loose `NEOCD_T.ROM` in
  `BIOS/` is found and linked. The core's memory card (`neocd.srm`, 8 KiB) lands in nibcase's
  folder, not the player's.
- **Not checked:** any PC-FX or Neo Geo CD game or homebrew (no BIOS was used, and no Neo Geo CD
  homebrew image could be fetched from its author's page: the 240p Test Suite's is behind
  itch.io's download page, Neo Thunder's site has a certificate that doesn't verify); the Neo
  Geo CD's 4:3 picture and the PC-FX's fitted one in a screenshot (both pictures were black: the
  shape rests on the core reporting 4:3 with `neocd_aspect_ratio = 4:3 DAR`, which `--describe`
  shows as the default, and on the PlayStation's fit path); the CD Speed Hack (off, as the core
  comes) and whether the device needs it; a real
  SuperGrafx game; everything on the device; RetroAchievements (see that page).

## Dreamcast through Flycast (2026-12-11)

Core: Arch Linux ARM's `libretro-flycast` 20261024.003748.ge88b0ced2243-1 (Flycast
v2.7-90-ge88b0ced2; the package's sha256
`e95722d937652298bda25ec6a67245fb4f8ed608f11503c79231072601afa06f`, its signature good), taken
from the mirror and unpacked beside the build, not installed. **Not run on the DS+**: the device
was off the network. Everything here is from the `rgbuild` VM (aarch64 Arch Linux ARM on Apple
silicon) on Mesa 26.2.4's llvmpipe, held to the DS+'s OpenGL ES 3.1 with
`MESA_GLES_VERSION_OVERRIDE=3.1`, with one free program read in place and never committed:
Artemio Urbina's 240p Test Suite for Dreamcast 2.03 (GPL, a `.cdi`). The times say only that it
runs; nothing here says how fast the Cortex-A55 and the Mali-G52 play a Dreamcast game.

- **The context it asks for:** `RETRO_HW_CONTEXT_OPENGLES3`, version 3.0, depth and stencil,
  bottom-left origin, no cached context. nibcase made "OpenGL ES 3.1 Mesa 26.2.4" and the core
  logged "OpenGL ES version 3.1" and "glBlitFramebuffer test successful".
- **Frames arrive:** `nibcase-test --bench flycast_libretro.so "Roms/DREAMCAST/240p Test Suite.cdi"
  --frames 1800`: `frames=1800 fps=59.82663 size=320x240 video=fa26d35d0a79f111 p50_ms=2.3273
  p99_ms=8.0124` (the suite's menu is 240p; the picture is its menu, right way up, in its
  colours). With Internal Resolution 1280x960 the frame is 640 x 480. The player with SDL's
  dummy drivers (`nibcase --core ... --system DREAMCAST --frames 600 --screenshot`) draws the same
  menu fitted to the top panel's 1024 x 768, the bottom panel blank, and exits 0.
- **Without a BIOS:** "Did not load BIOS, using reios" and the notice "No Dreamcast BIOS in
  BIOS/ on a card: playing with the core's own. Add dc_boot.bin for the best results". A link to
  a stand-in `dc_boot.bin` (2 MiB of noise, not a BIOS) in `BIOS/dc/` was read ("Loaded
  .../dc/dc_boot.bin as bootrom") and the file behind it was unchanged after the run (sha256
  before and after). No real BIOS was run. A file named another way (`DC_BOOT.BIN`) is linked
  as `dc_boot.bin`; Flycast's other name for it, `dc_bios.bin`, is not looked for.
- **The system folder:** the core made `~/.local/share/nibcase/DREAMCAST/dc/data/` and
  `dc/dc_nvmem.bin` there; nothing was written to the cards' side.
- **Memory card:** before the pad was plugged with all four ports named, no VMU existed at all
  (no file, no device). With it: "Initialising empty VMU A1" and `T0001.A1.bin` (131,072 bytes)
  in the game's saves folder. The suite's Controller Test shows "A0: Dreamcast Controller" and
  the other three ports empty.
- **Buttons:** the core's descriptors once plugged: `B=A A=B X=Y Y=X L2=L Trigger R2=R Trigger
  Start=Start` and the D-pad. Scripted presses (`--press Down@300 ... --press B@400`) walk the
  suite's menus; in its Controller Test a held L2 reads 255 (the core asks for the trigger as
  an analog button, gets none, and takes the digital L2 as fully down).
- **States:** a state is 37,781,592 bytes (36 MiB, under the 64 MiB kept). `--state-check` with
  Threaded Rendering off: "video and audio continuation match". With it on, the core's default:
  the video matches and the sound is the same samples in frames of other lengths
  (`audio_samples=16216/14672, first_audio_difference=None`), so the check reports a difference:
  the emulation thread doesn't stop at the same sample each `retro_run`.
- **Resume and SIGTERM:** the player sent SIGTERM after 6 s wrote the resume state and exited
  0; started again it showed the menu it was left on after 20 frames, where a fresh start
  (`--fresh`) is still booting.
- **Discs:** an `.m3u` naming the `.cdi` loads its first disc. **Not checked:** `.gdi`, `.chd`
  and `.cue` images (no free one was at hand; the suite is distributed as a `.cdi`), changing
  disc in a real two-disc game.
- **Per-Pixel alpha sorting on OpenGL ES 3.1:** the core logs "Current renderer does not
  support 'Per-Pixel' Alpha Sorting" and declares its options again without it. Chosen
  (`--option "reicast_alpha_sorting=per-pixel (accurate)"`), the player used to stop with
  "invalid value"; now it says "the core no longer offers per-pixel (accurate) for
  reicast_alpha_sorting: using per-triangle (normal)" and plays. On llvmpipe's 3.2 the choice
  stays and draws.
- **Closing the core:** every run ended in a segmentation fault after `retro_deinit`, in
  `dlclose`: a static destructor of the core's calling `glDeleteBuffers` through a
  libGLdispatch that nibcase had unloaded with its context. With EGL and GLES left loaded the
  runs exit 0. PPSSPP, the other GPU core, run again after the change (pspautotests'
  `cubevfpu.prx`, 1500 frames): `size=480x270`, exit 0.
- **Not checked in the player:** Back, the menu, and a state saved and loaded from it (the
  player takes no scripted presses; `nibcase-test` covered presses and states).
- **The description:** `nibcase-test --describe`: `[systems] DREAMCAST`, priority 100, 53 options,
  Per-Game VMUs defaulting to "VMU A1", no `[achievements]`.
- **RetroAchievements: not declared.** See [RetroAchievements](retroachievements.md).

**For the DS+, in order** (nothing below was done):

1. `nib battery`; `pgrep dsperate`; take the device lock.
2. Install `libretro-flycast` (pacman, with `libretro-core-info`, `libglvnd` and `libgomp` if
   they aren't there), then this branch's `nibcase` and `nibcase-flycast`. The hook should write
   `/usr/share/dslot/emulators/nibcase-flycast.toml` with `[systems] DREAMCAST`.
3. `NIBCASE_DEBUG=frames nibcase-test --bench /usr/lib/libretro/flycast_libretro.so GAME
   --system DREAMCAST --frames 3600` with a real game, saves and system folder in `/tmp`: the log should
   name Panfrost and "OpenGL ES 3.1", and p50 / p99 against 16.7 ms decide whether it is playable
   at 640x480. `nibcase-test` reads every frame back (about 10 ms a frame on Panfrost at PSP
   sizes), so judge speed in the player, where frames are copied on the GPU.
4. In the player from DSlot: the picture fills the top panel at 4:3; Back opens the menu; a
   state saves and loads; Menu quits and the game resumes; a save made in a game is in
   `Saves/DREAMCAST/<game>/<product>.A1.bin` and is there after a restart; L2 / R2 and the stick work.
5. If it is too slow, try in this order and write down each: Alpha Sorting Per-Strip, Frame
   Skipping / Auto Skip Frame, Anisotropic Filtering off (the core's default is 4), Mipmapping
   off, Delay Frame Swapping, then a pinned build of the core for the Cortex-A55 with LTO as
   PPSSPP's. Never SH4 underclocking by default: RetroAchievements refuses it.

## Saturn: two candidate cores, in the build machine only (2026-12-11)

Nothing here was run on the RG DS+, and a time below says only that the core runs: the build
machine is a VM on another CPU, drawing with llvmpipe. The Saturn is registered so that its two
candidates can be timed in the player on the device; it is dropped if neither is fast enough.

Game: Twelve Snakes 3.0.1 (homebrew, from its author's releases; a 2D game, a 500 KB data
track, no CD audio), as its `.cue` and `.iso`, as a `.cue` with a 2352-byte `.bin`, and as
`.chd` (chdman 0.289). No BIOS file: none was downloaded.

| Core | Runs with | 1800 frames from boot | Continues from a state |
|---|---|---|---|
| Yabause 0.9.15 (8926b0c, Arch Linux ARM's package) | no BIOS (its own) | 320x240, p50 0.66 ms, p99 2.9 ms | yes (`--state-check`) |
| YabaSanshiro 3.4.2 (10f50ef, the package built here) | an empty file as `saturn_bios.bin` and Force HLE BIOS, or it refuses the game | 320x240 on llvmpipe as OpenGL ES 3.2 and held to 3.1; p50 4.7 ms with Auto-frameskip off, 16.7 ms with it on (the core waits each frame out itself) | yes |

- **The picture** is the game's title, the same from both cores, the right way up; Start
  pressed twice reaches its lobby, the same from both (`--press`, `--frame`).
- **YabaSanshiro's recompiler runs** (`sh2coretype`: dynarec 2.4 ms a frame, interpreter 3.4,
  before the package's build), and its sound arrives once nibcase takes it from the core's
  thread: until then every run had no samples at all. The game is silent through its title in
  both cores, so **what sound is like isn't known**.
- **The player** (SDL's dummy drivers): both cores start, lay the pad out ("Saturn pad: Y=A B=B
  A=C X=X L=Y R=Z L2=L R2=R Start=Start"), and leave their backup memory in the saves folder
  (Yabause `game.srm`, 64 KiB; YabaSanshiro `yabasanshiro/backup.bin`, 8 MiB). **Neither leaves
  a resume state**: both declare their states single-session.
- **Discs:** `.cue` with `.iso` and with a raw `.bin`: both cores. `.m3u`: Yabause; refused for
  YabaSanshiro. **A `.chd` of one track fails in both**: Yabause refuses it ("Cannot initialize
  Game") and YabaSanshiro logs the same line and runs on without the game (a black 320x224
  picture, where the game gives 320x240). The same disc with a second (audio) track added plays as a `.chd` in
  both, the pictures the same as the `.cue`'s. The cause, in a debugger on Yabause built from
  the same commit: both cores' CHD reader (`ISOCDReadSectorFADFromCHD`, the same code in each)
  finds a sector's track by the start of the track after it, and for a disc's last track
  reads that from past the end of its track list (here it read 0, so sector 207 was in no
  track). So **the last track of any `.chd` is at the mercy of what lies after the list**: a
  one-track disc may not load, and a disc's last audio track may not play. A `.cue` is read
  by other code and has neither fault.
- **Not run:** Beetle Saturn (673f3e5 builds; it has no BIOS of its own and stops at "Cannot
  open BIOS file"), so it isn't registered; Kronos (its libretro core asks only for an OpenGL
  4.3 core context: ruled out from its build files, never built).

**To do on the device, in this order:** each core's cost per frame in a commercial game in
play, a 2D and a 3D one, with a real BIOS (Yabause with `nibcase-test --bench`; YabaSanshiro in
the player with `NIBCASE_DEBUG=frames`, since the bench reads every frame back from the GPU);
YabaSanshiro's Auto-frameskip off against on, and Yabause's thread count; whether the Mali's
OpenGL ES 3.1 draws YabaSanshiro's picture rightly (its polygon modes: the tessellation one
needs an extension); sound; memory use; the button table in the hand; a multi-disc game.

## Nintendo 64 through Mupen64Plus-Next (2026-12-11)

**Not run on the RG DS+.** Everything here is from the `rgbuild` VM (aarch64 Arch Linux ARM on
Apple silicon, Mesa 26.2.4's software drivers). The times are the VM's and say only that it
runs; nothing here says it is fast enough on the Cortex-A55.

- **Core:** `libretro-mupen64plus-next-nibos` 20261124-1, built by
  `packaging/cores/mupen64plus-next/PKGBUILD` at 8623e49: "Mupen64Plus-Next 3.0-GLES3 8623e490",
  linked to `libEGL` and `libGLESv2`. Its description: 61 options, `[systems] N64`, no
  achievements; the RDP choice is GLideN64 alone, the RSP's HLE or cxd4.
- **Candidates looked at first:** Arch Linux ARM's `libretro-mupen64plus-next` (1:20261022) asks
  for an OpenGL 3.3 core profile and its `libretro-parallel-n64` (20261023) for 4.3 core; both
  load and draw in the VM on llvmpipe's desktop GL, and neither can have its context from
  Panfrost. ParaLLEl N64 was not taken further.
- **The context:** the pinned build asks for `RETRO_HW_CONTEXT_OPENGLES3` (ES 3.0), depth, no
  stencil, bottom-left origin, cached context; nibcase's path for PPSSPP made it unchanged.
- **Test programs** (PeterLemon's N64 tests, Unlicense, fetched for the runs, not committed),
  `nibcase-test --bench CORE GAME --system N64 --state-check`:
  - llvmpipe (OpenGL ES 3.2), a program that draws with the CPU, 600 frames:
    `HelloWorldCPU ... size=640x480 video=b1c5471c45bfc325 p50_ms=12.3927`, "state-check: video
    and audio continuation match"; the picture is the right way up.
  - softpipe (OpenGL ES 3.1), programs that draw through the RDP, 120 frames each, every one
    "video and audio continuation match": CubeFillTriangle (`video=9aab20d931d34c15`),
    Cycle1ShadeTriangle, Cycle1TextureTriangle and HelloWorldRDP (`video=bd8cde6eea2a66e5`
    each), and the N64NICCC demo (`video=742a0703fa4da325`).
- **llvmpipe crashes on the RDP programs** with this build (SIGSEGV inside llvmpipe's own
  compiled shader code, with one thread and with the draw module's LLVM off too), which is why
  they were run on softpipe. Arch's desktop-GL build doesn't crash there. Taken as the VM
  driver's fault with GLideN64's OpenGL ES shaders; Panfrost is a different driver and has to
  be seen.
- **One picture is in doubt:** on softpipe this build draws CubeFillTriangle's six cubes black
  on yellow (their outlines right), where Arch's desktop-GL build draws them in colours on
  both software drivers. The shade, texture and RDP-text programs give one and the same frame
  (yellow, nothing else) on both builds, so they don't settle it. Either softpipe's OpenGL ES
  or GLideN64's ES path: **run the cube on the DS+ and look for coloured faces.**
- **Options tried** on N64NICCC (softpipe, 90 frames, state-check matching each time): RSP cxd4;
  CPU core cached interpreter and pure interpreter; 4:3 Resolution 320x240 (`size=320x240`) and
  960x720 (`size=960x720`). A value this build doesn't have (RSP parallel, RDP angrylion) is
  refused by `nibcase-test`. With an earlier build of the same commit, the Threaded Renderer
  ran 90 frames and then crashed (SIGSEGV): the option is hidden.
- **Byte orders and zip:** HelloWorldCPU as `.z64`, byte-swapped as `.v64` (`37 80 40 12`),
  word-reversed as `.n64` (`40 12 37 80`) and the `.z64` in a `.zip`, 600 frames each on
  llvmpipe: all four `video=b1c5471c45bfc325`.
- **Input:** the core reads joypad buttons 0 to 15 one by one and the left stick (and the right,
  which nibcase answers as centred). In the Input test program held D-pad directions move its
  dot.
- **The player** (SDL's dummy drivers, `--frames 180 --screenshot`): exit 0; the log's
  `buttons: Nintendo 64 pad: B=A Y=B X=C-Up A=C-Down L2=C-Left R2=C-Right L=Z Trigger R=R
  Shoulder Select=L Shoulder Start=Start`; the picture on the top panel; an `.auto.state`
  (16,796,139 bytes) and an `.srm` (296,960 bytes) in the saves folder. The core wrote nothing
  into the system folder.
- **SIGTERM and resume:** the player ended with 0 and left the state and the `.srm`; the next
  start resumed. Before the change to `Core::unserialize` it said "resume skipped: core
  rejected the save state": the core refuses a state before its first frame.
- **Environment calls the core makes that nibcase doesn't have:** subsystems (34), the perf
  interface (28), rumble (23) and one of its own (8388611); it goes on without each.
- **Not checked:** anything on Panfrost (speed, GLideN64's shaders, the cube's colours); a
  commercial game (none may be fetched; the test programs are tiny); a libdragon program; a
  game that saves (EEPROM, SRAM, flash, memory pak) across a restart; the stick's deflection
  (only the D-pad was pressed); the package hook's `--sync` on a real install; sound (the test programs are silent: every audio hash is the empty
  one); RetroAchievements (see [RetroAchievements](retroachievements.md)).
- **For the device, in this order:** install both packages; run the cube in the player and look
  at it; then time owned games in the player with `NIBCASE_DEBUG=frames` (a `--bench` reads
  every frame back, about 10 ms more on Panfrost, as the PSP showed) at 4:3 Resolution 320x240,
  640x480 and 960x720, and choose the default from that; if a game is over the frame, try
  the frame-buffer options (Copy colour/depth buffer to RDRAM off) before anything else.

## PICO-8 / FAKE-08 (2026-12-11)

Built and run in the aarch64 build machine only (an Apple silicon VM): **nothing here was run on
the RG DS+**, and a frame's cost there says nothing about the Cortex-A55, so none is given.
"Runs" means it ran there.

- **Core:** FAKE-08 814991a (2026-06-13; reports `fake-08 0.0.2.20a`, 60 Hz, 22,050 Hz sound,
  128 x 128), built from `packaging/cores/fake08/PKGBUILD` with its two patches, `platform=unix`
  and `-mcpu=cortex-a55`. Not in Arch Linux ARM's repositories.
- **Carts** (free, each from its author's own repository, none committed): Minima and Anteform
  (Feneric, GPL-3.0; `.p8.png`), Scumm-8's game (Liquidream, MIT; `.p8`), Crate (HarmonyHoney,
  Unlicense; `.p8`), Pico8Platformer (Enichan, MIT; `.p8.png`), Bongo Cat (aquova, CC0;
  `.p8.png`), FAKE-08's own `ld45.p8` (MIT) and Antsy Alien Attack Pico (Wimpy's World, MIT;
  `.p8.png`).
- **Played** (`nibcase-test --bench <core> <cart> --system PICO8 --frames 1800 --press ...`,
  frames looked at): seven run as they should, title to play, with input. **Antsy Alien Attack
  Pico** plays its title and first zone, then stops on a Lua error (`attempt to perform
  arithmetic on field 'wait' (a function value)`) and drops to FAKE-08's cart browser: the
  core's compatibility, not looked into further. One line of the seven, Scumm-8:
  `core=fake-08 version=0.0.2.20a frames=1800 fps=60.00000 size=128x128 video=b1a231a1f39a0bc8
  audio=ec571a63cab6b1e5`.
- **Zipped:** `Minima.p8.png.zip` gives the same picture as the cart itself (600 frames,
  `video=a2304a98e9acd57f` both).
- **Project sources aren't carts:** two `.p8` files whose code is `#include`d from `.lua` files
  beside them (2048 by rbits0, the Platformer's text cart) show a black screen, run in place
  too.
- **Save states:** `nibcase-test --state-check` says `core has no supported save states`, as
  meant (the patch). Before the patch, a state restored the picture but not the game: the core
  logged `PERSIST ERROR: attempt to persist a light C function` and a Lua state of 0 bytes.
- **In the player** (headless, `SDL_VIDEODRIVER=dummy`): Minima for 600 frames exits 0, and on
  SIGTERM exits 0; the log names the buttons (`B=Button O A=Button X Start=Button Pause`); the
  saves folder holds `cdata/minima0.p8d.txt` and no state; the screenshot shows the game 768 x
  768 in the middle of the top panel, the bottom panel blank.
- **The log survives a save:** before the first patch the process's `stderr` was closed when a
  cart with cartdata was unloaded (seen as `nibcase-test` ending with status 1 and no message).
- **Retro8** ddc06a1 (GPL-3.0), tried with the same carts: Bongo Cat and `ld45` right; the
  Platformer without its ground, Crate's timer stuck; the other four black or stopped on Lua
  errors; O and X the other way round; no save states. Not registered, not packaged.
- **Checks:** `make check` passes (the `pico8_carts_and_their_names` test covers the names,
  `registration.rs` the core's description).
- **Not checked:** anything on the device; sound by ear; carts that `load()` other carts.

## TIC-80 (2026-12-11)

Built and run in the aarch64 build machine only: **nothing here was run on the RG DS+**, and no
frame's cost is given. "Runs" means it ran there.

- **Core:** TIC-80 v1.4.1 (b3dbd59; reports `TIC-80 1.4.1 (b3dbd59)`, 60 Hz, 44,100 Hz sound,
  256 x 144), built from `packaging/cores/tic80/PKGBUILD` with its patch: CMake and Ninja,
  `MinSizeRel`, `-mcpu=cortex-a55`, every language but Ruby (`BUILD_WITH_RUBY=OFF`; mruby wants
  rake) and Forth (off in the release's own configuration here). Not in Arch Linux ARM's
  repositories.
- **Carts:** TIC-80's own demo carts (MIT, with TIC-80: `demos/`), as the `.tic` files its
  source carries packed in `build/assets/*.tic.dat`, unpacked here; none committed.
- **Played** (`nibcase-test --bench <core> <cart> --frames ... --press ...`, frames looked at):
  Tetris, Quest, Car and P3D run with input; the "Hello World" carts in Lua, JavaScript,
  MoonScript, Fennel, YueScript, Wren, Squirrel, Python, Janet, Scheme, Gravity, MiniScript and
  WebAssembly each draw theirs. The Ruby and Forth demos draw nothing (the Forth one logs a Lua
  syntax error: with no Forth built, the core takes it for Lua). One line, Tetris:
  `core=TIC-80 version=1.4.1 (b3dbd59) frames=600 fps=60.00000 size=256x144
  video=02ffa620c6d9b666 audio=3eec405aaa5807a5`.
- **Sound:** the Music demo is silent until a button starts it; with A pressed at frame 60 the
  sound's hash differs from the silent run's (`b316b8a212dc763d` against `3eec405aaa5807a5`).
  Not heard.
- **Save states:** before the patch `--state-check` passed for carts standing at a title and
  failed for P3D (`save-state continuation differs: video_match=false`): the core's state is
  the cart's `pmem` alone. With the patch: `core has no supported save states`, as meant.
- **In the player** (headless): Tetris for 600 frames exits 0, and on SIGTERM exits 0; the log
  names the buttons (`B=A A=B X=Y Y=X L=Slow Mouse L2=Mouse Right Click R2=Mouse Left Click`);
  the saves folder holds `tetris.srm` and no state; the screenshot shows the picture 1024 x 576
  on the top panel, the bottom panel blank.
- **Checks:** `make check` passes (`tic80_carts`, `registration.rs`).
- **Not checked:** anything on the device; the stick as the mouse (no stick on the build
  machine: only that the option is set and pad carts play the same); sound by ear;
  RetroAchievements (below, and docs/retroachievements.md).

## WASM-4 (2026-12-11)

Built and run in the aarch64 build machine only: **nothing here was run on the RG DS+**, and no
frame's cost is given.

- **Core:** WASM-4 a79314d (2026-11-17; reports `WASM-4 v1 a79314d`, 60 Hz, 44,100 Hz sound,
  160 x 160) with wasm3 d77cd81, built from `packaging/cores/wasm4/PKGBUILD` (CMake and Ninja,
  `-mcpu=cortex-a55`). Two things the package's build puts right: libm is named (the core's
  own build doesn't link it, and `nibcase-test` could not load it: `undefined symbol: powf`),
  and it is configured from inside the source, or the core reports `v1 unknown`.
- **Carts:** eight from the archive in WASM-4's own repository (`site/static/carts/`, licensed
  there CC BY-NC-SA 4.0): 2048, Antcopter, Cosmic Hopper, Disk-0 Madness, Formula 1, Glowfish
  Chess, Kittygame and Lakeshooter. None committed.
- **Played** (`nibcase-test --bench <core> <cart> --frames 900 --press ...`, frames looked at):
  all eight run and take input. One line, Antcopter: `core=WASM-4 version=v1 a79314d frames=900
  fps=60.00000 size=160x160 video=4502f6e420677ce9 audio=7999b34a59613435`.
- **Sound:** with the core's own default (Audio type "callback") every cart's sound is empty
  (no samples at all: `audio=cbf29ce484222325`); with "normal", the default here, each cart's
  differs. Not heard.
- **Save states** (`--state-check`): the picture continues the same after a load for all eight;
  the sound too for four, and for the other four it differs from the first sample (a note
  sounding when the state was made isn't in the state): `save-state continuation differs:
  video_match=true, audio_match=false`.
- **In the player** (headless): Antcopter for 600 frames exits 0, and on SIGTERM exits 0; the
  log has `Using normal audio` and the buttons (`A=X B=Z`); the saves folder holds
  `antcopter.srm` and `antcopter.auto.state`. The log also has `unsupported environment call
  65` and `66`, which the core asks and does without.
- **Checks:** `make check` passes (`wasm4_carts`, `registration.rs`).
- **Not checked:** anything on the device; sound by ear; a cart that saves to disk, across two
  runs; mouse carts (not playable).

## Arduboy / Ardens (2026-12-11)

Built and run in the aarch64 build machine only: **nothing here was run on the RG DS+**, and no
frame's cost is given.

- **Cores:** Ardens v0.25.15 (5653e15; reports `Ardens v0.25.15`, 60 Hz, 50,000 Hz sound,
  128 x 64), built from `packaging/cores/ardens/PKGBUILD` with its patch (CMake and Ninja,
  `-DARDENS_LIBRETRO=ON`, `-mcpu=cortex-a55`). Arduous 831b83e (GPL-3.0, with simavr) was built
  beside it to compare. Neither is in Arch Linux ARM's repositories.
- **Games** (the ones Ardens' own repository carries for its tests and benchmarks, by its
  author, Peter Brown, as their packages say: Ardens is MIT; `racing_game.hex` names no author;
  none committed): ArduChess, ArduGolf and the racing game (`.hex`); Return of the Ardu,
  Dazzle Dash and ArduGolf FX (`.arduboy`, the last two with FX data).
- **Played** (`nibcase-test --bench <core> <game> --frames 900 --press ...`, frames looked at):
  all six run in Ardens and take input, and each passes `--state-check` (`video and audio
  continuation match`). Return of the Ardu shows its greys. One line, ArduChess:
  `core=Ardens version=v0.25.15 frames=900 fps=60.00000 size=128x64 video=d0aadd730231b321
  audio=282cbef8c551e785`. The patched core gives the same pictures as the unpatched one.
- **Arduous:** the three `.hex` games run and pass `--state-check`, the pictures the same to
  look at; the three `.arduboy` packages don't load.
- **In the player** (headless): ArduGolf for 600 frames exits 0, and on SIGTERM exits 0; the
  buttons are the core's (`A=A B=B`); the saves folder holds `ardugolf.srm`, 1,024 bytes, and
  `ardugolf.auto.state`, 16,875,916 bytes (the core logs `Calculated serialize size:
  16870169`). With the unpatched core the `.srm` was 16,778,240 bytes. Dazzle Dash
  (`.arduboy`) the same way: exits 0 both times.
- **Zipped:** `arduchess.hex.zip` is refused (`Unsupported file type`, `core rejected the
  game`): nibcase unpacks it but the core is given the zip's name, by which it tells a game's
  type. Arduboy zips aren't taken (`System::takes`).
- **The core's own save file:** with buttons pressed in `nibcase-test`, ArduGolf and ArduGolf FX
  log `Saved to .../ardens_<hash>.save`; a second run that loads it wasn't made.
- **Checks:** `make check` passes (`arduboy_games`, `registration.rs`).
- **Not checked:** anything on the device; sound by ear; a save across two runs; how long the
  17 MB resume state takes to write to a card.

### Arduboy: small states (2026-12-12)

`libretro-ardens` 0.25.15-2, the core with its second patch
(`0002-libretro-state-size-is-the-state.patch`). Built and run in the aarch64 build machine
only: **nothing here was run on the RG DS+**, and no quit was timed on a card.

- **What it was:** a state never held the FX chip, only the sectors a game has written. The
  core gave as a state's size what one would take with all 4096 sectors written, and nibcase
  writes as many bytes as it is told: of ArduGolf's 16,875,914-byte resume state, the last
  byte that isn't zero is the 98,693rd.
- **Sizes** (the core's state, then the `.auto.state` file with its picture, after some 600
  frames in the player):

  | Game | Before: state | Before: file | After: state | After: file |
  |---|---|---|---|---|
  | ArduGolf (`.hex`) | 16,870,169 | 16,875,914 | 92,954 | 98,700 |
  | ArduGolf FX (`.arduboy`, 8 KiB FX save) | 16,841,510 | 16,847,255 | 101,166 | 106,912 |
  | Summer Camp (`.arduboy`, FX save of one sector) | 16,747,279 | 16,769,212 | 97,070 | 119,003 |

  ArduChess and the racing game: 92,954; Dazzle Dash 97,070; Return of the Ardu 97,077. Every
  `.arduboy` among the free games has FX data, so one without was made for this: ArduGolf's
  program alone, zipped with an `info.json` (not committed): 92,969.
- **State check** (`nibcase-test --bench ardens_libretro.so GAME --system ARDUBOY --frames 1800
  --state-check`): all eight print `state-check: video and audio continuation match`, with
  the pictures and sound of the build before, e.g. ArduGolf `video=6b06a7683a499678
  audio=b6ee0c5f44f741f5`, ArduGolf FX `video=6b06a7683a499678 audio=32c7b4e96ef10555`,
  Summer Camp `video=832da34aad53530e audio=b2b11c097f077125`.
- **After an FX save was written** (buttons pressed at random for 7,200 frames until the game
  wrote its FX save: ArduGolf FX both its sectors, Summer Camp its one, three times): the
  check matches for both, and the size didn't move (101,166 and 97,070): the room for the save
  area was already counted.
- **Across two runs:** in the player, 600 frames and quit, then a second run of one frame
  shows the picture of frame 601 of a run straight through, and a third that of frame 602
  (ArduGolf, ArduGolf FX), not the first frame's. With a small program that drives the core
  alone: Summer Camp, a state made at frame 2,000 after two FX saves, loaded before the first
  frame of a new process with the same saves folder, gives the pictures of the first run at
  frames 2,200, 2,400 and 2,599; ArduGolf FX the same from frame 3,600.
- **States of the build before:** a 17 MB resume state made with 0.25.15-1 is resumed by
  0.25.15-2 in the player (ArduGolf and ArduGolf FX: the picture is that of the frame after,
  not a first frame's), and the quit that follows writes the small one. Summer Camp's picture
  is still at that point, so with the core alone: a 16,747,279-byte state made by 0.25.15-1
  at frame 2,000, loaded by 0.25.15-2 in a new process, gives the first run's pictures at
  frames 2,200, 2,400 and 2,599. The state's bytes didn't change, only the padding went:
  nothing needs clearing. A state in a slot stays 17 MB until saved over.
- **A buffer too small** is refused (`Error during serialize: 92967 bytes given, 92974
  needed`); before, the state was cut short without a word.
- **Found, not changed here** (changed in 0.25.15-3: the next section, which also shows it on
  this build as shipped and says what it did to a save): loading a state doesn't put the FX
  chip back. Summer Camp, one process (a build of the patched core that prints a hash of the
  chip): FX save, state, a second FX save, load the state: the chip still holds the second
  save (the state's own list of written sectors goes back, the chip doesn't), and when the
  game then saves again its write lands on that newer chip, which ends up as in neither run.
- **Checks:** `make check` passes.
- **Not checked:** anything on the device, the time a quit takes there above all; a game that
  writes the FX chip outside its save area (none among the free ones: the size would grow by
  4 KiB a sector, and nibcase asks it before each state); a state made by 0.25.15-2 given to
  0.25.15-1.

### Arduboy: a state load puts the FX chip back (2026-12-12)

`libretro-ardens` 0.25.15-3, the core with its third patch
(`0003-libretro-state-load-restores-the-fx-chip.patch`). Built and run in the aarch64 build
machine only: **nothing here was run on the RG DS+**. The cases were run with a small program
that drives the core alone, pressing buttons from a list, on Summer Camp (its FX save is
written near frames 584 and 1,114 with that list) and looked at through the core's `.save`
file: S1 is the file after the first save, S2 after the second.

- **The fault, on 0.25.15-2 as shipped:** `load_savestate` (`src/absim_snapshot.cpp`) reads
  back the list of written sectors and nothing writes them to the chip.
  - A state at frame 800, the second save, the state loaded at 2,000, quit: the file is S2,
    the save the state didn't have. Played on from the load instead, the game saves again:
    the file is neither S1 nor S2, but S2 with a third record after it.
  - A state from frame 2,000 loaded at the start of a new run whose `.save` file is S1: the
    file stays S1, and with no file there is none. The second save, which the state's game
    has made, is on neither the chip nor the disk.
- **What nibcase does for the others:** it loads the battery file, then the resume point, and
  writes the file when the memory has changed; nothing compares their ages. Shown in the
  player (600 frames and quit, the `.srm` changed on disk, one frame and quit): the `.srm`
  holds the state's bytes again with Ardens (its EEPROM), WASM-4 and Beetle VB. The state
  wins, and the FX save now does the same.
- **With 0.25.15-3:**

  | Case | 0.25.15-2 | 0.25.15-3 |
  |---|---|---|
  | State at 800, second save, load at 2,000, quit | S2 | S1 |
  | The same, played on to 2,600 (the second save made again) | neither | S2, as a run straight through |
  | New run, file S2, state from 800 loaded at start, quit | S2 | S1 |
  | The same, played on to 2,600 | neither | S2 |
  | New run, file S1, state from 2,000 loaded at start | S1 | S2 |
  | New run, no file, state from 2,000 loaded at start | no file | S2 |

  The pictures at frames 2,400 and 2,599 are those of a run straight through in the cases
  played on, with both builds.
- **In the player** (the `.save` file S1, 600 frames with no buttons and quit, the file
  replaced by S2 on disk, then the resume): after one frame and a quit the file is S1 again,
  and the same when the player is ended by SIGTERM three seconds in (the core logs `Saved
  to`). With 0.25.15-2 it stays S2 both ways.
- **States of the builds before** (made with 0.25.15-1, 16,747,279 bytes, and with 0.25.15-2,
  97,070, each loaded by 0.25.15-3 at the start of a run and 120 frames into one, the file
  being S2):
  - a state made in a later run than the save, before that run saved (it lists no sector):
    the file stays S2. The save is kept.
  - a state made at frame 800 of the run that saved (it lists the sector as of the first
    save): the file becomes S1, the state's.
  - a 0.25.15-2 state of ArduGolf (no FX, 92,954 bytes, nothing after the state's own bytes)
    loads, and plays on to the same picture as with 0.25.15-2.
  - in the player, a resume point of 0.25.15-1 (ArduGolf FX, 16,847,255 bytes) and one of
    0.25.15-2 (ArduGolf, 98,699) are resumed: the picture of the frame after, and the next
    quit writes the new one.
- **A state made in a later run than the save** (file S2, state at frame 100, then that state
  loaded in a new run with no file): the file comes back as S2. With the builds before, such
  a state didn't hold the save.
- **After a reset** (two saves, reset at 1,500, state at 1,600, then that state in a new run
  with no file): the file is the first run's.
- **Nothing is written where nothing changed:** a state and a file that agree: the file is not
  rewritten. An FX game that has never saved (Dazzle Dash) and a game with no FX before it
  has written its EEPROM (ArduGolf): no `.save` file after a state load. ArduGolf with a state
  loaded: the file is written as often as without, and is the same.
- **The chip is always the game's FX data and the listed sectors:** in a build that checks it
  (the chip rebuilt from the list after every frame, after a game is loaded, after a reset and
  after a state load, and compared with what it was), no difference in any of the cases
  with the small program above (the long run 1,300 frames there, with both saves).
- **The way back:** a 0.25.15-3 state (97,078 bytes) loads in 0.25.15-2 and in 0.25.15-1 and
  plays on to the same picture: they don't read the mark.
- **Sizes:** eight bytes more than 0.25.15-2 (the mark): 92,962 for a `.hex`, 97,078 Dazzle
  Dash and Summer Camp, 101,174 ArduGolf FX, 97,085 Return of the Ardu.
- **State check** (`--frames 1800 --state-check`): the seven games and the package without FX
  data print `state-check: video and audio continuation match`, with the pictures and sound
  of 0.25.15-2; so do ArduGolf FX and Summer Camp after 7,200 frames in which they wrote
  their FX saves.
- **Checks:** `make check` passes.
- **Not checked:** anything on the device; a state loaded from a slot with Menu+L in the
  player (the core's call is the same as for the resume point, which was); a game that writes
  the FX chip outside its save area; an FX save cut short by a quit in the middle of a write;
  a state of a build before that lists one sector of a save of several (ArduGolf FX has two):
  it puts back the one and leaves the other as it is.

## The new systems on the RG DS+ (2026-12-11 and 12)

Run on the device (nibOS's dev card, Mali-G52 through Panfrost, Mesa 26.3.1) from the packages
built off the integration branch, with free test programs unless a game is named. A frame's
budget is 16.7 ms. Headless is `nibcase-test --bench CORE ROM --frames 1800`; the player is
`nibcase --frames N` with `NIBCASE_DEBUG=frames`, the core's time alone.

| System | Core | Headless p50 | Player | Save-state check |
|---|---|---|---|---|
| Virtual Boy | Beetle VB | 2.0 ms | about 6 ms | matches |
| Pokémon Mini | PokeMini | 2.8 ms | not run | matches |
| Supervision | Potator | 1.1 ms | not run | matches |
| Atari 2600 | Stella | 4.6 ms | not run | matches |
| Atari 7800 | ProSystem | 1.7 ms | not run | **the sound differs** (the picture matches; first at sample block 10) |
| Vectrex | vecx | 8.2 ms in software; 33 ms on the GPU headless | about 5 ms on the GPU, 10 ms in software | not run |
| SuperGrafx | Beetle SuperGrafx | 2.9 ms | not run | matches at 600 frames, **fails at 1800** |
| Dreamcast | Flycast | 8.5 ms (p99 100 ms); 12.4 ms with threaded rendering off | about 3 ms (a 2D test disc, the core's own BIOS) | matches with threaded rendering off |
| Nintendo 64 | Mupen64Plus-Next | 46.5 ms (N64NICCC, headless, drawing; 28.9 ms was the stopped demo) | 12 ms (a cube test), 12.6 ms (N64NICCC, drawing, with 20261124-2; 8 ms was the stopped demo), 4 ms (a texture test) | matches (N64NICCC) |
| PICO-8 | FAKE-08 | 1.5 ms | 3.6 ms | none (states are off) |
| TIC-80 | TIC-80 | 2.3 ms | 6.1 ms | none (states are off) |
| WASM-4 | WASM-4 | 1.2 ms | 11.7 ms (Antcopter) | matches (2048) |
| Arduboy | Ardens | 0.8 ms | 5.8 ms | matches |

- **Not run on the device:** ColecoVision, Intellivision, PC-FX and Neo Geo CD (each needs a
  BIOS or a game that wasn't to hand). No commercial game was run on any system above but the
  Saturn, so a real game's speed, the sound by ear, the buttons and the stick are unchecked.
- **Unexplained:** vecx's headless time on the GPU; Stella printing "File open/read error" as
  it starts (the cart then runs). N64NICCC's black frame 720 is explained below: the demo had
  stopped after its first triangle, so its times in the table are a stopped program's.
- **Nintendo 64:** the core's OpenGL ES default, legacy blending, drew flat-filled triangles
  black; `mupen64plus-EnableLegacyBlending=False` is nibcase's default for it, at the same
  12 ms on the cube test. A GPU core's alpha no longer reaches the panel (the N64 core leaves
  it 0 where it draws).
- **As the shelf starts a game** (`dslot --launch`): a Virtual Boy, a TIC-80, a Nintendo 64
  and an Arduboy game each started with DSlot's command, ran at the times above, saved and
  quit on Menu with status 0 (its `.srm`, and its `.auto.state` where the core has states, in
  `Saves/<system>/<game>/`). Back opened the pause menu on the TIC-80 and Nintendo 64 games,
  with the system's own tab.
- **Arduboy:** every resume state is about 17 MB; how long that takes to write on a slow card
  wasn't timed. (Since `libretro-ardens` 0.25.15-2 a state is about 100 KB: "Arduboy: small
  states", below the Arduboy section.)

### Nintendo 64: N64NICCC's black picture (2026-12-12)

**Build machine only** (softpipe, Mesa 26.2.4; llvmpipe still crashes on the RDP programs).
The core package is `libretro-mupen64plus-next-nibos` 20261124-2; nibcase is unchanged.

- **The fault:** the demo (256 x 200, two buffers) sends each polygon to the RDP as a list of
  its own, written to `DPC_START` and `DPC_END` from the CPU as KSEG0 addresses, then waits
  until `DPC_CURRENT` equals the end address masked to 24 bits. The core gave the registers
  back as written (`0x80...`), so the wait never ended: with a print in GLideN64, 20 frames
  gave one `SetColorImage`, one triangle and no change of `VI_ORIGIN`. The picture shown was
  the other, empty buffer. Not a dark moment and not an option: legacy blending, both copy
  settings, native resolution, cxd4's RSP and the interpreter all stayed black (4:3 Resolution
  320x240 and native resolution showed memory that isn't the picture at its edges).
- **The fix:** `0001-rdp-24-bit-command-registers.patch`: the CPU reads the three registers
  24 bits wide with the low three zero, as the console has them. Upstream mupen64plus-core has
  the fault too.
- **Before and after**, `nibcase-test --bench CORE N64NICCC.N64 --system N64 --frames N --frame
  PNG`, every 60 frames to 3000, 4:3 Resolution 320x240 to keep softpipe's time down: with
  20261124-1 all 50 frames are the empty buffer; with 20261124-2 all 50 are the demo's scenes,
  the Oxygene logo (yellow letters on black, as in the author's own picture) at frame 1680,
  and the opening scenes again from frame 1800 (frame 1920 is frame 120's blue tunnel). At
  the default 640x480: frame 120 was `video=742a0703fa4da325` (black) and is the blue tunnel,
  `video=045e725e120e651e`; frames 120 and 720 each "video and audio continuation match".
- **The player** (`nibcase --frames 240 --screenshot`, SDL's dummy drivers): black before, the
  tunnel on the top panel after; exit 0 both times. The stopped demo's `.auto.state`, written
  by 20261124-1, resumed with 20261124-2 and went on drawing.
- **The other test programs**, 120 frames at the defaults with `--state-check`, old core and
  new: the same `video=` each (CubeFillTriangle `d488a4a7dd7f6d71`, its cubes in colours;
  Cycle1ShadeTriangle, Cycle1TextureTriangle and HelloWorldRDP `bd8cde6eea2a66e5`, which on
  softpipe is yellow alone with either core; HelloWorldCPU `b1c5471c45bfc325`; InputRDP
  `a0020a9d2d180d41`), every one matching.
- **Speed:** the demo now draws every polygon, each a list and a draw call of its own. On
  softpipe at 640x480 its p50 is 645 ms a frame where the cube test's is 354 ms (26 ms while
  it was stopped); at 320x240, 116 ms and 95 ms. **Its 8 ms and 28.9 ms on the device were
  the stopped demo's: time it again there.** The patch itself is one comparison on a read of
  an RDP register; the other programs' times are as they were.
- **Seen and left:** the picture has a black strip at its left and bottom edges at 640x480
  (the cube test too, with either core), and at 4:3 Resolution 320x240 the strip holds a few
  pixels that change from run to run (the cube too, with either core): the core's own handling
  of the edge of the console's picture.
- **Not checked:** anything on the device (the picture on Panfrost, the time); the textured
  and shaded triangles' pictures, which softpipe doesn't draw with either core.

### Nintendo 64: tests that drew their background alone (2026-12-12)

**Build machine only** (softpipe, Mesa 26.2.4). The core package is
`libretro-mupen64plus-next-nibos` 20261124-3; nibcase is unchanged. PeterLemon's tests each
have the author's picture beside them, which is what "as the author's" means below.

- **The fault:** Cycle1ShadeTriangle, Cycle1TextureTriangle (RGBA16B) and HelloWorldRDP send
  one list to the RDP at the first vertical blank and then loop for ever. The list arrived
  whole (a print of each command in GLideN64: the fill, the modes, every triangle, the
  `Sync_Full`), so nothing was waiting as N64NICCC had been. GLideN64 had not yet read the
  picture's size: with prints, the list's frame buffer was made with `VI.width` 0 and the
  window's scale 0, at scale 1; the first vertical interrupt's `VI_UpdateSize` then erased it
  (`removeBuffers(320)`), and the buffer shown from then on was made from RDRAM, where only
  the fill rectangle had been written. Not an option: Copy Colour to RDRAM off, sync and
  async, legacy blending and Copy Depth off all gave the same yellow.
- **The fix:** `0002-rdp-list-before-first-vi.patch`: GLideN64 reads the size before a list
  sent straight to the RDP when it has not been read, as it does before a display list. The
  first buffer is then made at the window's scale and kept.
- **A second fault, in the triangles:** with 0002 alone the three tests drew, but not as the
  author's: the shade test's second triangle was missing and its third had the wrong
  colours, the textured arrows were cut in half, and Cycle1FillLine's eight lines were five
  large triangles. `LLETriangle::draw` took a triangle's corners to be where its edges
  cross. `0003-rdp-triangle-edges.patch` builds the two trapezoids the RDP walks (major and
  middle edge from YH to YM, major and low edge from YM to YL, as n64brew's page on the RDP's
  commands gives them), stopping one where its edge crosses the major edge. The old code
  stays for a textured triangle in perspective whose W reaches zero.
- **26 of the author's RDP tests**, 30 frames each at the defaults, with 20261124-2, with 0002
  alone (a build by hand) and with 20261124-3; pictures compared by eye with the author's, and
  by the share of pixels more than 40 in 255 from the author's picture stretched over ours
  (a right picture scores 2 to 4%: ours is 640 x 480 and smoothed).
  With 20261124-2 only CubeFillTriangle (16 and 32 bit) and FillRectangle drew anything.
  With 20261124-3, as the author's: Cycle1ShadeTriangle (16 and 32 bit; 13.0%, 8.0% with 0002
  alone, 3.5%), Cycle1FillTriangle (16 and 32 bit; 13.0%, 6.9%, 2.1%), Cycle1TextureTriangle
  I4B, IA8B, RGBA16B, RGBA32B and TLUT RGBA8B, and 32 bit RGBA16B and RGBA32B (RGBA16B: 6.0%,
  4.5%, 3.1%), Cycle1FillLine (33.7% with 0002 alone, 0.6%), HelloWorldRDP (4.0%, 2.5%) and
  CopyTextureRectangle.
  Drawn, but not as the author's: CopyTextureTriangle (copy mode: arrows in pieces),
  Cycle1TextureTriangle YUV16B (wrong colours), FillTriangle (fill mode: wrong colours) and
  FillRectangle (its first rectangle plain where the author's is striped).
  Still the background alone: Cycle1TextureRectangle (RGBA16B, TLUT RGBA8B),
  Cycle1FillZBufferTriangle (16 and 32 bit), HelloWorldRDP's 32 bit version, and
  Cycle1FillRectangle (black, its background). Their lists reach GLideN64 and a buffer of the
  right size is shown; legacy blending and native resolution change nothing. Not looked into.
- **What drew before**, 120 frames with `--state-check`, every one "video and audio
  continuation match": HelloWorldCPU `video=b1c5471c45bfc325` and InputRDP
  `video=a0020a9d2d180d41`, as before. With 0002 alone CubeFillTriangle and N64NICCC are
  also as before (`d488a4a7dd7f6d71`, `045e725e120e651e`). With 0003 the cube test differs
  in 25 pixels of 307,200, at triangle edges (`video=c7a0b17d217dc49e`), and N64NICCC's
  frame 120 in 212 (`video=acd175ae0a5411c9`). N64NICCC at frames 120 to 2700,
  4:3 Resolution 320x240, old core against new: the old one left polygons out at the
  picture's edges (a black wedge down the left of frame 720, corners of frames 1020 and
  2700); the new one draws them.
- **The three tests' frames:** Cycle1ShadeTriangle is `video=ccd255d2d2015572` at frames 120
  and 600. Cycle1TextureTriangle and HelloWorldRDP give a different `video=` each
  run: one to six pixels in the black strip at the picture's left and right edges change
  (the strip of the N64NICCC note above, now at 640x480 too). Compare their pictures, not
  their hashes.
- **The player** (`nibcase --fresh --frames 120 --screenshot`, SDL's dummy drivers),
  Cycle1TextureTriangle: yellow alone with 20261124-2, the arrows with 20261124-3; exit 0.
  A resume state written with 20261124-2 stays yellow with 20261124-3 (its picture was never
  in RDRAM, and the program draws once): start the test fresh.
- **Speed**, softpipe, 4:3 Resolution 320x240, 240 frames, p50: N64NICCC 127.6 ms with
  20261124-2 and 131.6 ms with both patches (it now draws the polygons it left out), the cube
  test 102.8 ms and 104.8 ms; taken one build of 0003 before the last, and later runs on a
  busy build machine spread wider than that (the cube test 107 to 146 ms with the old core).
  0002 is one comparison a list.
- **Not checked:** anything on the device. A game run with cxd4's RSP (RSP Plugin: cxd4)
  sends every triangle through `LLETriangle::draw`, with corners between scanlines and
  textures in perspective, which no test here has; none was run. The default HLE RSP draws
  games another way and doesn't reach either patch. The old code kept for W at zero was not
  reached by any test.

### Saturn: too slow, held back

With the player's own BIOS (`saturn_bios.bin`, US v1.00a) and two discs, 3600 frames each in
the player:

| Disc | Yabause | YabaSanshiro |
|---|---|---|
| Twelve Snakes (2D homebrew) | about 9.5 ms once started (28 ms spikes as it starts) | 8.6 to 14 ms, spikes of 47 to 53 ms, one 2.5 s stall at the start |
| Sega Rally Championship (USA), menus and logos | 10 to 21 ms | 12 to 17 ms |
| Sega Rally Championship (USA), the 3D attract races | **46 to 51 ms** (every frame over budget) | **29 to 39 ms** (half the frames over budget) |

Both draw the game correctly. At each core's defaults (no frameskip or other speed option
was tried) a 3D game runs at about a third of full speed on Yabause and about half on
YabaSanshiro, so neither core's `nibcase-` package is built. Also seen: without a BIOS
YabaSanshiro stops ("missing the bios") and Yabause runs on its own; `nibcase-test` crashes
(signal 11) as Yabause is unloaded, after its results are printed.

## Save states that keep the sound: Atari 7800 and SuperGrafx (2026-12-12)

Build machine only (the ARM VM): **nothing here was run on the RG DS+.** Both faults of the
table above were the cores', not the check's, which is unchanged; each core now carries a patch
(`packaging/cores/prosystem/`, `packaging/cores/beetle-supergrafx/`).

- **Atari 7800, ProSystem.** The state the core writes to a file (49,221 bytes) held the
  processor and memory and none of the TIA or POKEY: their registers, dividers and polynomial
  counters stayed as the running game had left them (it keeps them only in "fast" states,
  which a frontend asks for run-ahead and nibcase doesn't). `libretro-prosystem` 20260822-2
  adds them, and the low pass filter's last sample, in 140 bytes after the old state.
  `Smoke.a78` and a new `SmokePokey.a78` (`tools/atari-smoke.py`: the same cart with a POKEY at
  $450 playing a tone and noise), `nibcase-test --bench CORE ROM --system A7800 --frames 1800
  --state-check`:

  | Cart | 20260822-1 | 20260822-2 |
  |---|---|---|
  | Smoke.a78 | `video_match=true, audio_match=false, audio_samples=10480/10480, first_audio_difference=Some(6)` | `state-check: video and audio continuation match` |
  | SmokePokey.a78 | `video_match=true, audio_match=false, audio_samples=10480/10480, first_audio_difference=Some(0)` | `state-check: video and audio continuation match` |

  Both carts the same at 1, 7, 600, 1801, 3600 and 4321 frames, and at each with the core's
  low pass filter on (`--option prosystem_low_pass_filter=enabled`; before, `Smoke.a78`
  differed from sample 0 with it). The frames' own video and audio hashes are the old core's.
  A resume state the old core wrote loads in the new one (the player, headless); the new one's
  is refused by the old core ("core rejected the save state"), which then starts the game
  afresh.
- **SuperGrafx, Beetle SuperGrafx.** What failed at 1800 frames and passed at 600 was the sound:
  `video_match=true, audio_match=false, audio_samples=14744/14742,
  first_audio_difference=None` (at 3600 frames `14742/14744`). The test program is silent, so
  only the count could differ: the state didn't hold the fraction of an output sample the
  core's sound buffers carry from one frame to the next, and ten frames after a load could be
  one sample longer or shorter than the same ten without it; at 600 frames the two fractions
  happened to give the same count. This is the "2 samples off in 10 frames" noted above for
  this core, Beetle PCE Fast and Beetle PC-FX. With a program that sounds
  (`tools/pce-sound.c`, built with HuC: a square wave whose pitch follows the frame, and
  noise) the stock core's sound differed after every load, from the first sample: the state
  also lacked the filter's sum, the steps still to be read from the buffers and each PSG
  channel's last level. `libretro-beetle-supergrafx-nibos` 20261006-1 (the same commit as Arch
  Linux ARM's package, 9c11dcd, with the patch) keeps all four. `--system SGFX --frames 1800
  --state-check`:

  | Program | Arch Linux ARM's 20261006 | 20261006-1 here |
  |---|---|---|
  | sgx_test.sgx (silent) | `audio_samples=14744/14742, first_audio_difference=None` | `state-check: video and audio continuation match` |
  | pce-sound, as `.sgx` and as `.pce` | `audio_samples=14744/14742, first_audio_difference=Some(0)` | `state-check: video and audio continuation match` |

  All three the same at 1, 7, 600, 1801, 3600 and 4321 frames (the stock core fails the
  sounding program at each of 600, 1800 and 3600). The frames' own hashes are the stock core's.
  Resume states pass between the two cores in both directions (the player, headless: the frame
  counter on screen goes on from the state's each time).
- **A state loaded in another process**, as the resume point is (`--state-check` loads in the
  process that saved): a script that drives the core's library directly saved a state after 300
  and after 1800 frames and kept the next ten frames' sound; a new process loaded the state
  before its first frame, and another after five frames, and ran ten. Both patched cores give
  the saved run's sound byte for byte each time (`SmokePokey.a78`, 20,960 bytes; pce-sound,
  29,488 and 29,484); both unpatched cores differ within the first sample. The SuperGrafx
  core's buffers don't exist before the first frame, so its patch holds what the state had
  until that frame has made them.
- **Not checked:** anything on the device, or by ear; a commercial game on either system;
  installing `libretro-beetle-supergrafx-nibos` over Arch Linux ARM's package, which it
  conflicts with (pacman has to be let remove that one); a
  PAL 7800 cart; ProSystem's RIOT timer, the cycles it carries between lines and its BupChip
  music, none of which its state holds (the patch's README); the SuperGrafx core's CD sound,
  which nibcase doesn't use. Beetle PCE Fast and Beetle PC-FX, Arch Linux ARM's and the pinned
  build, have the same sound buffers and are as they were.

## The three core fixes on the RG DS+ (2026-12-12)

Each patched core was run on the device (nibOS 1.0.0-beta5, nibcase 0.3.2-5 from the tree that
became 0.4.0).

- **Arduboy, `libretro-ardens` 0.25.15-2** (installed): ArduChess started from DSlot
  (`dslot --launch`), left with Menu after seven seconds, three times. With 0.25.15-1 the
  resume state was 16,879,150 bytes and the quit took 5.5 s to the card's sync; 0.25.15-2
  loaded that state, wrote one of 101,935 bytes, and its next quit took 3.5 s. Exit 0 each
  time. Not looked at: that the board on screen was the one left.
  `libretro-ardens` 0.25.15-3 (installed after it): the same game resumed from the -2 state
  and from its own, exit 0 both times, the resume state 97,742 bytes; the first quit after
  the install took 7.0 s, the next 2.7 s. The FX chip's return on a state load needs presses
  in a game that saves and wasn't run here.
- **Atari 7800 and SuperGrafx** (the two `.so` files beside the installed ones, not
  installed), `nibcase-test --bench CORE GAME --frames N --state-check`: "video and audio
  continuation match" for `Smoke.a78` and `SmokePokey.a78` at 1800 frames, `sgx_test.sgx` at
  1800 and 3600, `pce-sound.sgx` at 1800, with the `video=` and `audio=` of the build
  machine. The installed cores on the same files: `SmokePokey.a78` and `pce-sound.sgx` both
  "audio_match=false, first_audio_difference=Some(0)".
- **Nintendo 64, `libretro-mupen64plus-next-nibos` 20261124-2** (installed): N64NICCC
  headless draws the blue tunnel at frame 120, the green one at 720 and the Oxygene logo at
  1680, state-check matching each time. In the player, started from DSlot, the core takes
  12.2 to 13.5 ms a frame on average, with four frames of 1320 over 16.7 ms: full speed.
  The cube test draws its six cubes in colour as before.
  The demo's picture was also seen in the player (two grabs of the top panel, both tunnels).
- **PC Engine, PC Engine CD and PC-FX** (the two `.so` files of `libretro-beetle-pce-fast-nibos`
  20261023-1 and `libretro-beetle-pcfx` 20260904-2 beside the installed ones, not installed),
  `--state-check`: "video and audio continuation match" for `pce-sound.pce` at 1800 frames,
  the ADPCM test at 120, the CD audio test at 1800 and the PC-FX PSG test at 1801, with the
  `video=` and `audio=` of the build machine. The installed cores on the same four:
  "audio_match=false, audio_samples=14744/14742, first_audio_difference=Some(0)" each time.
  The CD and PC-FX runs had a test program in the firmware's place, not a System Card or BIOS.
- **Was open on the device:** Cycle1TextureTriangle was yellow alone on Panfrost at frames
  120 and 600, with 20261124-1 and 20261124-2 alike (`video=bd8cde6eea2a66e5` each time, the
  frame it, Cycle1ShadeTriangle and HelloWorldRDP gave on softpipe), and in the player: its
  background and nothing on it, and the earlier note that this test draws was its speed, not
  its picture. The cause was found in the build machine and 20261124-3 draws it there
  ("Nintendo 64: tests that drew their background alone" above).
- **20261124-3 on the device** (installed): Cycle1ShadeTriangle shows its eight shaded
  triangles, Cycle1TextureTriangle its arrows and diamonds and HelloWorldRDP its five lines of
  text at frame 120, each "video and audio continuation match"; the texture test shows the
  same in the player, started from DSlot without a resume state. The cube test still draws
  its six cubes. N64NICCC at 720 frames matches, and in the player the core takes 12.3 to
  13.9 ms a frame on average, with 7 frames of 1680 over 16.7 ms: full speed still.

## Save states that keep the sound: PC Engine, PC Engine CD and PC-FX (2026-12-12)

Build machine only (the ARM VM): **nothing here was run on the RG DS+.** Beetle PCE Fast and
Beetle PC-FX had the gap the SuperGrafx core had, and each now carries a patch
(`packaging/cores/beetle-pce-fast/`, `packaging/cores/beetle-pcfx/`). No System Card and no
PC-FX BIOS was at hand, so each CD system was run with a test program of our own (or HuC's)
standing where the firmware would, in a folder of its own given to `--bios`; **no game on CD
was run on either system.**

- **PC Engine and PC Engine CD, Beetle PCE Fast.** The state lacked the two sound buffers'
  fraction of a sample, filter sum and steps still to be read, each PSG channel's last level,
  and on the CD side the ADPCM's last level and low-pass filter memory and the CD audio's last
  level on each side. `libretro-beetle-pce-fast-nibos` 20261023-1 (the commit of Arch Linux
  ARM's `libretro-beetle-pce-fast` 20261023, 4eee99c, with the patch) keeps them. Three
  programs: `pce-sound.pce` (the HuCard of the SuperGrafx check); HuC's ADPCM tester
  (`examples/asm/elmer/rom-core-okitest`, which plays samples through the ADPCM chip) as the
  System Card with its own data disc; and `tools/pce-cd-sound.c` as the System Card, which
  tells the drive to play the second track of the disc `tools/pce-cd-disc.py` writes (a
  sawtooth and noise). `--frames 1800 --state-check`, but 120 for the ADPCM tester, whose
  samples have ended by 1800:

  | Program | Arch Linux ARM's 20261023 | 20261023-1 here |
  |---|---|---|
  | pce-sound.pce (`--system PCE`) | `audio_match=false, audio_samples=14744/14742, first_audio_difference=Some(0)` | `state-check: video and audio continuation match` |
  | ADPCM tester (`--system PCECD`, 120 frames) | `audio_match=false, audio_samples=14744/14742, first_audio_difference=Some(0)` | `state-check: video and audio continuation match` |
  | CD audio (`--system PCECD`) | `audio_match=false, audio_samples=14744/14742, first_audio_difference=Some(0)` | `state-check: video and audio continuation match` |

  The patched core matches for all three at 1, 7, 600, 1800, 1801, 3600 and 4321 frames, the
  ADPCM tester also at 60, 120 and 200 and at those with the core's ADPCM low-pass option on.
  The frames' own hashes are the stock core's. That the CD names matter: a build with the
  buffers and the PSG levels kept and not the CD ones still failed while the ADPCM played
  (`audio_samples=14744/14744, first_audio_difference=Some(12)` at 60, 120 and 200 frames,
  low-pass on or off) and while the CD audio played (`first_audio_difference=Some(4)` or
  `Some(2)` at 60, 300, 1800 and 3000).
- **PC-FX, Beetle PC-FX.** Its sound goes through a resampler of its own, and the state lacked
  what that carries from one frame to the next (the buffer's sum, its place and phase in the
  input, the input samples not yet used up, the filter that removes the level's drift, the
  steps that reach past the frame's end), each PSG and ADPCM channel's last level, and the
  count its clock stands at between frames (0 to 11 cycles, which decides now and then
  whether a frame holds one more input sample). `libretro-beetle-pcfx` 20260904-2 keeps them.
  `tools/pcfx-sound.py` writes a megabyte that stands where the BIOS would and holds three PSG
  channels sounding (two square waves and noise; the picture stays black); the other run is
  the megabyte of zeros used before, which is silent. Any `.cue` starts the core; a blank one
  here. `--system PCFX --frames 1801 --state-check`:

  | BIOS stand-in | 20260904-1 | 20260904-2 |
  |---|---|---|
  | pcfx-sound | `audio_match=false, audio_samples=14744/14742, first_audio_difference=Some(0)` | `state-check: video and audio continuation match` |
  | zeros (silent) | `audio_match=false, audio_samples=14744/14742, first_audio_difference=None` | `state-check: video and audio continuation match` |

  The patched core matches for both at 1, 7, 600, 1800, 1801, 3600 and 4321 frames, and for
  the sounding one with the core's Sound Quality at 0 and at 5. With the buffers and levels
  kept and not the clock's count, the silent run still failed at 1801 frames
  (`audio_samples=14744/14742`) and passed at the others. The resampler's part of a state is
  taken only at the Sound Quality it was saved at: a state saved at 3 and loaded at 5 loads,
  and its sound settles as the unpatched core's does.
- **A state loaded in another process**, before the first frame as the resume point is and
  after 37 frames (the script of the section above, the state saved at 600 frames for the
  HuCard and the PC-FX, 300 for the CD audio, 120 for the ADPCM, and 1801 for the PC-FX too):
  each patched core gives the saved run's next ten frames byte for byte; each unpatched core
  differs. Neither core needs the SuperGrafx patch's wait: both make their buffers when the
  game is loaded.
- **Old and new states.** A state the unpatched core saved loads in the patched one, and one
  the patched core saved loads in the unpatched one, on each sounding program above; the sound after
  either is the unpatched core's (it differs from the saved run's as before). A PCE Fast
  state grows by 391 bytes (463 with a CD), a PC-FX state by 66,649 (to 3,689,509).
- **Not checked:** anything on the device, or by ear; any game, HuCard or CD; a real System
  Card or PC-FX BIOS; a `.chd`; the Arcade Card; CD audio fading or paused; the PC-FX's ADPCM
  (its last levels are kept by reading the code alone) and its CD audio (the steps past the
  frame's end are kept by reading alone; the rest of the CD audio's state was already kept);
  installing `libretro-beetle-pce-fast-nibos` over Arch Linux ARM's package, which it
  conflicts with (pacman has to be let remove that one, as for the SuperGrafx core).
