# RetroAchievements

nibcase earns [RetroAchievements](https://retroachievements.org) in Casual (softcore) for the
systems below, through nibkit's `nib-cheevos`: rcheevos, the service's own library, for the
session, the game's identity and the console's memory. It shows what happens the way every
nibOS emulator does (nibkit's toasts and indicators), and logs it on stderr, where DSlot's bug
report picks it up. Code: `crates/nibcase/src/achievements.rs`.

| System | Earns | Checked on the DS+ with (placard) |
|---|---|---|
| SNES | yes | Donkey Kong Country: Casual, 0 of 71 unlocked |
| NES | yes | Contra: 0 of 40; Super Mario Bros. 3: 0 of 89 |
| Mega Drive | yes | Aladdin: 0 of 21; Sonic the Hedgehog: 0 of 35 |
| Game Gear | yes | Crystal Warriors: 0 of 73 |
| Atari Lynx | yes | California Games: 0 of 14 |
| PlayStation | yes | Gran Turismo (a `.chd`): 0 of 68 |
| PSP | yes (placard not yet seen) | four owned CSOs identified, each a game the service knows (LocoRoco: 10523); the memory mapped as below in a VM; a game's placard still to see on the DS+ |
| Master System, Neo Geo Pocket, WonderSwan, PC Engine | not yet | only homebrew to hand, which the service doesn't know: signed in, identified, the memory mapped, "does not recognise this dump" |
| SG-1000, Disk System, PC Engine CD | not yet | no game with a set to hand |
| Nintendo 64 | not yet | nibkit's nib-cheevos has no Nintendo 64 in its console list; the memory was looked at in a VM (below) |
| Game & Watch | no | rcheevos 12.4 has no hash rule for `.mgw` units |
| Virtual Boy, Pokémon Mini, Watara Supervision | not yet | no session can start: nib-cheevos doesn't name these consoles yet. rcheevos' side and each core's memory were checked ([below](#virtual-boy-pokémon-mini-and-watara-supervision)) |
| Atari 2600, Atari 7800 | not yet | no session can start: nib-cheevos' console table has no `A2600` or `A7800` (below); the memory each core shows was checked in the build machine |
| ColecoVision, Intellivision, Vectrex | not yet | no session can start: nib-cheevos 0.4.1 doesn't know these folders (below) |
| SuperGrafx, PC-FX, Neo Geo CD | not yet | nib-cheevos has no console for their folders yet, and no game with a set to hand: see below |
| Saturn | not yet | nibkit's nib-cheevos has no `SATURN` console yet (see "The Saturn" below); then a game with a set, through Yabause |
| PICO-8 | no | not a console the service has: rcheevos 12.4 has no id for it (`RC_CONSOLE_PICO`, 68, is Sega's Pico) and no hash rule for `.p8` or `.p8.png` |
| TIC-80 | not yet | no session can start: nib-cheevos doesn't name the console yet. rcheevos' side and the core's memory were read ([below](#the-fantasy-consoles-and-the-arduboy)) |
| WASM-4 | not yet | the same: nib-cheevos doesn't name the console yet |
| Arduboy | not yet | the same; and an `.arduboy` package can't be hashed by nib-cheevos as it is built (no zip hashing) |

A system earns once a game of it has been played to its set's placard; until then the core's
DSlot description leaves it out. The memory and hashing are rcheevos' for every system, so the
rest should need only that check: play one game with a set (DSlot's command, with its RA
environment; `NIBCASE_DEBUG=cheevos`), see the placard, and add the system to
`System::achievements` in `crates/nibcase-libretro/src/systems.rs`.

Since nibkit 0.6.2 (2026-12-12) nib-cheevos names every system marked "not yet" above (`VB`,
`POKE`, `SUPERVISION`, `A2600`, `A7800`, `COLECO`, `INTV`, `VECTREX`, `SGFX`, `PCFX`, `NEOCD`,
`DREAMCAST`, `SATURN`, `N64`, `TIC80`, `WASM4`, `ARDUBOY`), and nibcase builds against it: where a
row or a section below says the console table is what is missing, only the placard check is
left. An Arduboy `.arduboy` package and a Dreamcast `.cdi` still have no hash.

## ColecoVision, Intellivision and Vectrex

Checked in rcheevos 12.4's source (nib-cheevos' copy) and against the cores in a VM, not with
the service:

- rcheevos knows all three: `RC_CONSOLE_COLECOVISION` (44), `RC_CONSOLE_INTELLIVISION` (45)
  and `RC_CONSOLE_VECTREX` (46). Each is hashed as the whole file (`hash.c`), so a zip's first
  member hashes as the loose cart does.
- Memory (`consoleinfo.c`): the ColecoVision's 1 KiB of RAM at $6000 (and the Super Game
  Module's); the Intellivision's from the core's system RAM; the Vectrex's 1 KiB at $C800.
  Gearcoleco gives a memory map (and asks for achievement support), with 1 KiB as its system
  RAM; vecx gives 1 KiB by memory id; FreeIntv gives 64 KiB by memory id, which rcheevos' map
  reads from (untested: it should be compared with a known game's set).
- **What stops them:** nib-cheevos' console table (`hash.rs`, `CONSOLES`) has no `COLECO`,
  `INTV` or `VECTREX` row, so `console_id` is none and nibcase starts no session. It needs
  three rows in nibkit (`cart("COLECO", 44, ...)` with `col`, `rom`, `bin`; `cart("INTV", 45,
  ...)` with `int`, `bin`, `rom`; `cart("VECTREX", 46, ...)` with `vec`, `gam`, `bin`), and
  DSlot's shelf reads the same table.
- **Then, on the DS+:** one game with a set for each (any licensed ColecoVision and
  Intellivision game the player owns; for the Vectrex, a cart with a set, Mine Storm being
  built in and not a file), `NIBCASE_DEBUG=cheevos`, the placard seen, and the system added to
  `System::achievements`.

## The sign-in

DSlot signs in (the password never reaches nibcase) and starts a game with `RA_TOKEN_FILE` (the
token file: the username, then the token), `RA_USERNAME` and `RA_HARDCORE`, only for the systems a
core's description declares: `nibcase-test --sync` writes `[achievements] systems = [...]` for the
systems above. Without `RA_TOKEN_FILE` there is no session and nothing is logged. Hardcore isn't
offered yet (the service hasn't approved nibOS's emulators): with `RA_HARDCORE=1` nibcase says so
and plays Casual.

The User-Agent names nibcase and the core: `nibcase/0.2.0 (nibOS; linux aarch64) snes9x/1.63
rcheevos/12.4` (the core's file name and the first word of its version).

## The game

The game is identified as DSlot identifies it, by rhash (`nib_cheevos::hash::file`): a zip is its
first entry with one of the console's extensions, a cartridge's copier header is left out by
rhash's own rule, a disc is read from its cue sheet, a `.m3u` from its first disc, and a `.chd`
through nib-cheevos' CHD reader. DSlot's shelf and nibcase therefore agree on a game's hash.

## The console's memory

rcheevos lays out each console's memory in the service's address space
(`src/rcheevos/consoleinfo.c`), and `rc_libretro` reads it over a core's own: through the core's
memory map (`RETRO_ENVIRONMENT_SET_MEMORY_MAPS`, which nibcase now answers and keeps) when it gives
one, else through `retro_get_memory_data` / `retro_get_memory_size`. nib-cheevos' `libretro`
module is the Rust face of it. The regions are built over the core's memory in place, and built
again whenever the core gives a new map or a memory moves or changes size (some show their battery
RAM only after a frame). What each core gave on the DS+:

| Core | How | Regions |
|---|---|---|
| Snes9x | memory ids | work RAM 128 KiB, the cartridge's RAM (2 KiB for Donkey Kong Country) |
| Nestopia | memory ids | 2 KiB of RAM (and its mirrors), the cartridge's RAM when it has some |
| BlastEm | memory ids | 64 KiB of work RAM, the cartridge's RAM when it has some |
| Gearsystem | memory ids | 8 KiB of RAM, 32 KiB of cartridge RAM |
| Handy | memory ids | 64 KiB |
| PCSX ReARMed | memory map | 2 MiB of RAM, the scratchpad |
| PPSSPP | memory ids | 32 MiB of user RAM at the service's $000000 ($800000 on is the game's), the upper 32 MiB of a 64 MiB model as filler |
| Beetle PCE Fast | memory map | 8 KiB (PC Engine); with the CD's RAMs and the battery RAM (CD) |
| Beetle NeoPop, Beetle Cygne | memory ids | 16 KiB; 64 KiB |

BlastEm gives the Mega Drive's RAM as the service expects it, each 16-bit word's bytes swapped:
Sonic the Hedgehog's game mode (0x04 on the title screen, at the 68000's $FFF600) reads at the
service's $F601, which is where the game's set reads it (`NIBCASE_PEEK=F600` logs 4 bytes at an
address once a second, for a check like this).

## Play

- The set is checked after every frame the core runs, fast-forward's too; while the menu is open
  the session is kept alive (`rc_client_idle`).
- Reset starts the set's progress over. A save state keeps the progress (a version 2 state, its
  fourth section rcheevos' bytes; a state without a session is version 1 as before), and loading
  one restores it, or starts over for a state without any, so a jump in the machine's memory
  can't unlock anything. The resume point too.
- rcheevos' rules for libretro cores hold: a core it rules out for a console earns nothing there
  (`rc_libretro_is_system_allowed`), and while one of the core's options has a value it rules out
  (`rc_libretro_is_setting_allowed`: a PAL region for Snes9x or PCSX ReARMed, a graphics layer
  turned off, PCSX ReARMed's CPU underclocked) the set isn't evaluated, and a notice says why
  ("Achievements paused -- Console Region (Reload Core): PAL is not allowed"). Options are checked
  at the start and whenever play resumes from the menu; put back, the progress starts over.
- Shown over the game on the top screen: the placard as play begins (the game's title, "Casual:
  12 of 40 unlocked, 3 unsupported"), unlocks with their badges (fetched into the badge cache
  DSlot shares), the game completed, problems (a refused sign-in says to sign in again in DSlot);
  bottom left, the progress of a measured achievement and the badges of challenges that can be
  earned now. Leaderboards run only in hardcore: logged, not shown.
- Offline: rcheevos holds an unlock it couldn't send and retries it ("Offline", then
  "Reconnected"). It isn't kept past the session: nib-cheevos has no outbox on disk yet.

## Logs

`cheevos: <what> -- <detail>`, as DSperate and inkdot log them: `cheevos: Donkey Kong Country --
Casual: 0 of 71 unlocked`, `cheevos: Achievement unlocked: ... (5 points) -- ...`.
`NIBCASE_DEBUG=cheevos` adds every request, rcheevos' own messages, the game's hash and how
`rc_libretro` mapped the console.

## Atari 2600 and 7800

Neither earns yet, and neither can until nibkit names them: `nib_cheevos::hash::console_id`
knows a console by its `Roms/` folder, and its table (`CONSOLES` in nib-cheevos' `hash.rs`) has
no `A2600` (rcheevos' `RC_CONSOLE_ATARI_2600`, 25) or `A7800` (`RC_CONSOLE_ATARI_7800`, 51), so
nibcase starts no session for them and DSlot hashes nothing. That is a change to nibkit (two
`cart(...)` lines: `a26`, `bin` and `a78`, `bin`), not made here. What could be checked without
it, in the build machine (rcheevos 12.4 as nibkit vendors it; a small program that loads a core
and a game and prints `retro_get_memory_size` and any memory map):

- **Atari 2600:** rcheevos' memory is one region, 128 bytes of RAM at $0000 (the console's
  $80-$FF). Stella gives no memory map; its system RAM memory id is 128 bytes, and the test
  program's frame counter, kept at the console's $80, reads at its byte 0. So the region is the
  core's RAM in place. The hash is the whole file (`.a26` or `.bin`). rc_libretro has no rules
  for Stella's options.
- **Atari 7800:** rcheevos lays out the whole 64 KiB: the hardware at $0000, RAM at $1800 and
  its mirrors, cartridge RAM at $4000 (as save RAM), the cartridge at $8000. ProSystem gives no
  memory map; its system RAM memory id is 65,536 bytes, the console's address space as it is
  (the test program's counter at $0040 reads at byte $40), so every region but one falls at its
  own address. The cartridge RAM region is asked of the save RAM memory id, which ProSystem
  doesn't have (0 bytes): rcheevos fills $4000-$7FFF with nothing, and a set that reads a
  cart's own RAM there would see zeros. The hash leaves out a 128-byte A78 header (`ATARI7800`
  at its byte 1) and is the whole file otherwise, so a headered `.a78` and its bare `.bin` are
  one game. rc_libretro has no rules for ProSystem's options.

To declare them, once nibkit knows the folders: play one game of each with a set on the DS+
(DSlot's sign-in, `NIBCASE_DEBUG=cheevos`), see the placard, and add them to
`System::achievements`. For the 7800 choose a game whose set reads RAM below $4000, and try one
with RAM on the cart ($4000) to see what the zeros cost. Each needs a game the service has a
set for, the player's own: the free game and the test programs used here weren't looked up.

## The PSP

The PSP earns from this release, though no game with a set has been played on the DS+ yet; the
hash and the memory were checked in an aarch64 VM with homebrew, signed in with a token the
service refused. A UMD is identified by rhash's rule, its `PARAM.SFO` and `EBOOT.BIN`, from an ISO,
a CSO (nib-cheevos' CSO reader) or a DVD CHD (its CHD reader); a PSN download by its whole
`EBOOT.PBP`. rcheevos' only rule for PPSSPP is that cheats be off: the option is hidden. The core
has RetroAchievements of its own built in, unused: nibcase's session is the one signed in.

## Virtual Boy, Pokémon Mini and Watara Supervision

None earns yet, and none is in `System::achievements`. What was checked (2026-12-11, on the
build machine; rcheevos 12.4 as nibkit vendors it):

- **rcheevos knows all three**: `RC_CONSOLE_VIRTUAL_BOY` (28), `RC_CONSOLE_POKEMON_MINI` (24)
  and `RC_CONSOLE_SUPERVISION` (63). Each game's hash is the MD5 of its whole file
  (`rc_hash_whole_file`). `rc_libretro.c` rules out no core and no option of Beetle VB, PokeMini
  or Potator.
- **The cores show the memory rcheevos maps** (`consoleinfo.c`), asked through libretro with a
  game loaded:

  | Console | rcheevos' regions | What the core gives |
  |---|---|---|
  | Virtual Boy | $000000 system RAM 64 KiB (the console's $05000000), $010000 cartridge RAM 64 KiB ($06000000) | Beetle VB, memory ids: system RAM 65,536 bytes, save RAM 65,536 bytes; no memory map |
  | Pokémon Mini | $0000 BIOS RAM 4 KiB, $1000 system RAM 4 KiB | PokeMini, memory ids: system RAM 8,192 bytes (no save RAM: the EEPROM isn't mapped); no memory map |
  | Watara Supervision | $0000 system RAM 8 KiB, $2000 registers 8 KiB, $4000 video RAM 8 KiB | Potator, a memory map: $0000, $2000 and $4000, 8 KiB each, and the ROM at $8000; no memory ids |

- **What is missing is in nibkit**: nib-cheevos' `hash::CONSOLES` names the consoles nibOS plays
  by their folders, and has no `VB`, `POKE` or `SUPERVISION`. nibcase asks it for the
  console's id (`hash::console_id`) and gets none, so no session starts, and DSlot's shelf
  doesn't look these games up. Three entries would do it: `VB` 28 (`vb`, `vboy`), `POKE`
  24 (`min`), `SUPERVISION` 63 (`sv`, `bin`). `NIBCASE_DEBUG=cheevos` therefore shows nothing
  for these systems yet.
- **Then, on the device**, one game with a set each, played to its placard with
  `NIBCASE_DEBUG=cheevos` (which logs how `rc_libretro` mapped the regions above): the player's
  own Virtual Boy game (Wario Land, say), Pokémon Mini game (Pokémon Party mini) and Supervision
  game. The homebrew used for the other checks isn't known to the service.

## SuperGrafx, PC-FX and Neo Geo CD

Not earned yet, and not declared. What was checked (2026-12-11, by reading rcheevos 12.4 as
nib-cheevos vendors it, and the cores; nothing was played against the service):

- **SuperGrafx**: the service has no SuperGrafx console. Its games are filed under the PC
  Engine, `RC_CONSOLE_PC_ENGINE` (8): rhash gives `.sgx` to the PC Engine's rule (the whole
  file, a 512-byte copier header left out). The PC Engine's memory in rcheevos is 8 KiB of
  system RAM and the CD's RAM; the SuperGrafx has 32 KiB, which Beetle SuperGrafx shows as its
  system RAM (and 2 KiB of backup RAM as save RAM). rcheevos has no rule against any of the
  core's settings.
- **PC-FX**: `RC_CONSOLE_PCFX` (49), hashed from the disc's boot program (`rc_hash_pcfx_cd`);
  2 MiB of system RAM and the internal and external backup RAM. Beetle PC-FX shows 2 MiB as its
  system RAM and its backup RAM as save RAM, through the memory ids. No setting is ruled out.
- **Neo Geo CD**: `RC_CONSOLE_NEO_GEO_CD` (56), hashed from the disc's `IPL.TXT` and the
  programs it names; the 68000's work RAM. NeoCD gives a memory map
  (`RETRO_ENVIRONMENT_SET_MEMORY_MAPS`) and the memory ids. rcheevos rules out one setting, the
  Universe BIOS (`neocd_bios` beginning `uni-bios`), which is why nibcase doesn't ask for that
  file; the CD Speed Hack and Skip CD Loading are allowed.

What is missing: **nib-cheevos' console table** (`nib_cheevos::hash::CONSOLES`, nibkit 0.4.1 and
0.5.0) has no entry for `SGFX`, `PCFX` or `NEOCD`, so nibcase logs "SGFX has no RetroAchievements
console" and DSlot can't hash their games. It needs `SGFX` as id 8 (`sgx`, `pce`), `PCFX` as 49
and `NEOCD` as 56 (discs). After that, each system needs one game with a set played to its
placard on the device with `NIBCASE_DEBUG=cheevos` (for the SuperGrafx one of its own games, which use the
memory past the PC Engine's 8 KiB; any PC-FX and Neo Geo CD game the service knows), the memory lines
checked against the above, and then the system added to `System::achievements`.

## The Dreamcast

Not declared: the Dreamcast earns nothing yet, and can't until nibkit knows the console.
Checked on 2026-12-11, in rcheevos as nib-cheevos vendors it (nibkit v0.4.1, the tag nibcase
builds against) and in an aarch64 VM:

- **The console:** `RC_CONSOLE_DREAMCAST` (40). Its memory is one region, 16 MiB of system RAM
  at the service's $000000 (the console's $0C000000). Flycast gives exactly that by memory id
  (`RETRO_MEMORY_SYSTEM_RAM`, 16 MiB; it sets no memory map), so rcheevos' map over the core's
  should need nothing new. Not seen mapped: a session can't start (below).
- **The hash** (`rc_hash_dreamcast`): the first 256 bytes of `IP.BIN`, from track 3 of a GD-ROM
  or the first data track of a MIL-CD, then the boot file it names (`1ST_READ.BIN`), whole.
  rhash reads the tracks of a `.gdi` and a `.cue` itself. It has **no reader for `.cdi`**: a
  `.cdi` can't be identified, by any frontend. A **`.chd` needs nib-cheevos' CHD reader, which
  leaves GD-ROMs out** (`chd.rs`: "Not here: ... GD-ROMs"): a GD-ROM CHD's tracks are `CHGD`
  entries, and its high-density area starts at sector 45000.
- **What stops it first:** nib-cheevos' `hash::CONSOLES` has no `DREAMCAST`, so `console_id("DREAMCAST")` is
  none and nibcase logs "DREAMCAST has no RetroAchievements console" before anything else.
- **rcheevos' rule for Flycast** (`rc_libretro`): SH4 CPU under/overclock below 200 is not
  allowed. nibcase leaves it at the core's 200.

**It needs, in nibkit:** `DREAMCAST` in `hash::CONSOLES` (id 40; `gdi`, `cue`, `chd`, `m3u`; a disc
console) and GD-ROM tracks in the CHD reader. **Then, on the DS+:** a Dreamcast game with a set,
as a `.gdi` or `.chd` (not a `.cdi`), played to its placard with `NIBCASE_DEBUG=cheevos`, before
`System::achievements` declares it.


## The Saturn

Not declared, and not yet possible: three things were checked in the build machine (2026-12-11),
none on the device.

- **rcheevos has the console** (`RC_CONSOLE_SATURN`, 39): its memory is two regions, Work RAM
  Low (1 MiB, the Saturn's $00200000, the service's $000000) and Work RAM High (1 MiB,
  $06000000, the service's $100000); a disc is hashed by the Mega-CD's rule (the first 512
  bytes of its data track; an `.m3u` by its first disc). It rules out no Saturn core and none
  of their options.
- **nibkit's nib-cheevos doesn't know the folder**: its console table (`hash.rs`) has no
  `SATURN` entry, so a session stops at `cheevos: SATURN has no RetroAchievements console`
  (seen with DSlot's environment and a made-up token file, before any request is made). It
  needs `SATURN` there as console 39, a disc system with `cue`, `chd` and `m3u`: a change to
  nibkit, not made here.
- **The cores' memory:** Yabause gives a memory map of exactly those two regions (`LowWram` at
  $0200000 and `HighWram` at $6000000, 1 MiB each: its `SET_MEMORY_MAPS` call), so it should
  need nothing more. YabaSanshiro gives no memory map and no memory ids (its
  `retro_get_memory_data` returns nothing): rcheevos has nothing to read through it, and it
  can't earn without a change to the core.

Still needed: the nibkit entry, then one Saturn game with a set played through Yabause on the
DS+ to its placard (and Yabause fast enough to play it), before `SATURN` joins
`System::achievements`. A save state can't carry the set's progress here: neither core keeps
states across sessions.

## The Nintendo 64

Not earned, and it can't be yet: nib-cheevos' console list (`nib-cheevos/src/hash.rs`, up to nibkit 0.6.1)
has no `N64`, so nibcase has no console to give the session. That is nibkit's to add (rcheevos'
`RC_CONSOLE_NINTENDO_64`, 2, for `.z64`, `.n64` and `.v64`); nothing here works around it.

What was checked, in an aarch64 VM with free test programs (`nibcase-test`, no session):

- **The hash:** rhash's rule for the Nintendo 64 takes the whole cart in the `.z64` byte order,
  turning a `.v64` or `.n64` round by its first byte (0x80, 0x37, 0x40). The dumps tried were
  `.z64`-ordered (`80 37 12 40`).
- **The memory:** rcheevos' Nintendo 64 is three regions of system RAM at 0x80000000 (2 MiB,
  2 MiB and the Expansion Pak's 4 MiB). Mupen64Plus-Next gives a memory map once (18
  descriptors, the first `start=0x80000000 len=0x800000 select=0x20000000`), and its system RAM
  (`RETRO_MEMORY_SYSTEM_RAM`) is 8,388,608 bytes, so the regions can be laid over it. The core
  holds that memory as the host's 32-bit words (the first bytes of a cart that begins
  `3c 0b b0 00` read `00 b0 0b 3c`) and doesn't flag it big-endian; `rc_libretro.c` has no rule
  for this core. Whether the service's sets address the memory in that order is not known
  from here: the first achievement that unlocks, or doesn't, says.

To do once nib-cheevos knows the console: play an owned game with a set through DSlot (signed
in, `NIBCASE_DEBUG=cheevos`), see the placard and one unlock, then add `System::N64` to
`System::achievements`.

## The fantasy consoles and the Arduboy

None earns yet, and none is in `System::achievements`. What was checked (2026-12-11; rcheevos
12.4 as nibkit vendors it), by reading rcheevos and each core's source: no session could be
started to see `rc_libretro` map the memory, because nib-cheevos' `hash::CONSOLES` has no entry
for these folders, so `hash::console_id` gives nibcase no console and DSlot's shelf looks
nothing up. That list is nibkit's to change.

- **PICO-8** is not a console the service has: rcheevos has no id for it (`RC_CONSOLE_PICO`,
  68, is Sega's Pico) and no hash rule for `.p8` or `.p8.png`. Nothing to do.
- **TIC-80**: `RC_CONSOLE_TIC80` (65). A cart's hash is the MD5 of its whole file (`.tic`).
  rcheevos maps 96 KiB at $000000-$017FFF, all of it read from libretro's system RAM (the 1 KiB
  of persistent memory at $014004 too); the core gives system RAM of 96 KiB (`tic->ram->data`,
  `TIC_RAM_SIZE`: 16 KiB of video RAM and 80 KiB), which is that layout, and the persistent
  memory again as save RAM. `rc_libretro.c` rules out no option of the core. Needed in nibkit:
  `cart("TIC80", 65, "TIC-80", &["tic"])`. Then, on the device, one cart with a set, played to
  its placard with `NIBCASE_DEBUG=cheevos`: the player's own, from the service's TIC-80 list
  (TIC-80's demo carts aren't known to it).
- **WASM-4**: `RC_CONSOLE_WASM4` (72). A cart's hash is the MD5 of its whole file (`.wasm`).
  rcheevos maps one region, 64 KiB of system RAM at $000000 (the disk isn't mapped: a game
  can't read it without loading it into its memory); the core gives system RAM of 64 KiB (the
  cart's linear memory) and the 1,024-byte disk as save RAM. `rc_libretro.c` rules out no
  option. Needed in nibkit: `cart("WASM4", 72, "WASM-4", &["wasm"])`. Then one cart with a
  set, played to its placard on the device.
- **Arduboy**: `RC_CONSOLE_ARDUBOY` (71). A `.hex` is hashed as text (`rc_hash_text`: the MD5
  of the file with its line endings normalised). An `.arduboy` is hashed as a zip
  (`rc_hash_arduboy` hands it to `rc_hash_arduboyfx`, part of rcheevos' zip code), and **nib-cheevos is built with
  `RC_HASH_NO_ZIP`** (its `build.rs` leaves `hash_zip.c` out), so an `.arduboy` gets no hash
  there. rcheevos maps the registers ($000-$0FF) and RAM ($100-$AFF) from system RAM and the
  EEPROM ($B00-$EFF) from save RAM; Ardens gives system RAM of 2,816 bytes (the AVR's data
  space: 256 bytes of registers, then 2,560 of RAM), and, with the package's patch, the
  1,024-byte EEPROM itself as save RAM (before it, a copy that went stale). `rc_libretro.c`
  rules out no option. Needed in nibkit: `cart("ARDUBOY", 71, "Arduboy", &["hex",
  "arduboy"])`, and zip hashing for `.arduboy`. Then one game with a set, played to its
  placard on the device.

