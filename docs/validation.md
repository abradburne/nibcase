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
| Mega-CD, 32X, Pico (PicoDrive) | Sonic the Hedgehog and Stalactites through PicoDrive (the Mega Drive and Master System paths); no Mega-CD, 32X or Pico game yet | the core 5.5 ms on average on the DS+ (Sonic; BlastEm 9.7), 4.2 (Stalactites); no frame over 16.7 | a Mega-CD disc with its BIOS, a 32X and a Pico game, a placard through PicoDrive |
| PICO-8 (FAKE-08) | eight free carts, on the build machine only | not run on the DS+ yet: registered, built, played headless in the VM | everything on the device: the cost a frame, the panel, sound, a long game |
| TIC-80 | TIC-80's own demo carts, on the build machine only | not run on the DS+ yet: registered, built, played headless in the VM | everything on the device: the cost a frame, the panel, sound, the stick as the mouse, a placard (needs nibkit) |
| WASM-4 | eight carts from WASM-4's own archive, on the build machine only | not run on the DS+ yet: registered, built, played headless in the VM | everything on the device: the cost a frame, the panel, sound, a placard (needs nibkit) |
| Arduboy (Ardens) | six free games from Ardens' own tests, on the build machine only | not run on the DS+ yet: registered, built, played headless in the VM | everything on the device: the cost a frame, the panel, sound, how long a 17 MB state takes to write, a placard (needs nibkit) |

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

