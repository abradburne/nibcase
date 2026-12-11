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
| Game & Watch | no | rcheevos 12.4 has no hash rule for `.mgw` units |
| ColecoVision, Intellivision, Vectrex | not yet | no session can start: nib-cheevos 0.4.1 doesn't know these folders (below) |

A system earns once a game of it has been played to its set's placard; until then the core's
DSlot description leaves it out. The memory and hashing are rcheevos' for every system, so the
rest should need only that check: play one game with a set (DSlot's command, with its RA
environment; `NIBCASE_DEBUG=cheevos`), see the placard, and add the system to
`System::achievements` in `crates/nibcase-libretro/src/systems.rs`.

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

## The PSP

The PSP earns from this release, though no game with a set has been played on the DS+ yet; the
hash and the memory were checked in an aarch64 VM with homebrew, signed in with a token the
service refused. A UMD is identified by rhash's rule, its `PARAM.SFO` and `EBOOT.BIN`, from an ISO,
a CSO (nib-cheevos' CSO reader) or a DVD CHD (its CHD reader); a PSN download by its whole
`EBOOT.PBP`. rcheevos' only rule for PPSSPP is that cheats be off: the option is hidden. The core
has RetroAchievements of its own built in, unused: nibcase's session is the one signed in.
