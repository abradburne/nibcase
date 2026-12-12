# PC Engine and PC Engine CD through Beetle PCE Fast

The core is a separate package, `libretro-beetle-pce-fast-nibos`, built from this directory's
PKGBUILD at the commit Arch Linux ARM's `libretro-beetle-pce-fast` is built from, with one patch
(GPL-2.0; the library is `mednafen_pce_fast_libretro.so`). It takes that package's place: the
two can't be installed together. The core stays a separate shared library; nibcase keeps its own
licence. Installing or upgrading `nibcase-beetle-pce-fast` registers its options with DSlot for
PC Engine / TurboGrafx-16 HuCards (`Roms/PCE`: `.pce` or a `.zip` holding one) and CD-ROM² discs
(`Roms/PCECD`: `.cue` with its tracks, or `.chd`).

HuCards need no BIOS. CD games need your own System Card image, `syscard3.pce`, in `BIOS/` at
the root of either card; nibcase won't start a CD game without it. No firmware is distributed.

**The patch** (`0001-states-keep-the-sound-buffers.patch`): the core's save state held the sound
chips and not the buffers their sound is drawn into, nor the level each source last drew. After
a load the sound was not the saved game's (a step in its level, fading over a fraction of a
second), and a frame could come out one sample longer or shorter. A state now also holds, for
each of the two buffers, the fraction of a sample left over between frames, the high-pass
filter's sum and the 18 values still to be read; each PSG channel's last level; and for CD
games the ADPCM's last level and its low-pass filter's memory, and the CD audio's last level on
each side. They are new names in sections the state already had, so a state made before the
patch still loads (its sound as before) and one made with it loads in the unpatched core.
Checked with a HuCard that sounds, with HuC's ADPCM tester and with a disc of made-up sound
(`tools/pce-cd-sound.c`), each standing in for the System Card; no game on CD was run.
