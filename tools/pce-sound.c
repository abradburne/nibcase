/* An original PC Engine test program for save states: a square wave whose pitch follows the
 * frame, and noise, with the frame's number on screen. Built with HuC (pce-devel/huc):
 *
 *     PCE_INCLUDE=<huc>/include/huc PATH=<huc>/bin:$PATH huc pce-sound.c
 *
 * in a copy's folder: it writes pce-sound.pce there; name a copy .sgx for the SuperGrafx.
 *
 * The PSG is the console's own at $0800 to $0807: channel select, main volume, frequency (two
 * bytes), control, balance, waveform data, noise. No game or library sound code is used.
 * The ROM is a temporary test artefact, never packaged. */
#include "huc.h"

main()
{
    int i;
    char f;

    set_color(0, 0);
    set_color(1, 511);
    set_font_color(1, 0);
    load_default_font();
    put_string("PSG state test", 2, 2);

    poke(0x0801, 0xFF);     /* main volume */
    poke(0x0800, 0);        /* channel 0 */
    poke(0x0804, 0x40);     /* wave index reset */
    poke(0x0804, 0x00);
    for (i = 0; i < 32; i++)
        poke(0x0806, i < 16 ? 0x1F : 0x00);
    poke(0x0805, 0xFF);
    poke(0x0802, 0xFE);
    poke(0x0803, 0x00);
    poke(0x0804, 0x9F);     /* on, full volume */
    poke(0x0800, 4);        /* channel 4: noise */
    poke(0x0805, 0xFF);
    poke(0x0807, 0x85);
    poke(0x0804, 0x8C);
    f = 0;
    for (;;) {
        vsync();
        f++;
        poke(0x0800, 0);
        poke(0x0802, f);
        put_number(f, 3, 2, 4);
    }
}
