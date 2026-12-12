/* An original PC Engine CD test program for save states: it stands in for the System Card,
 * tells the CD drive to play the disc's second track as sound, and shows the frame's number.
 * It uses no System Card code: the drive is spoken to through the CD interface's own
 * registers ($1800 bus signals and select, $1801 data, $1802 acknowledge, $1804 reset, $180F
 * fader), with
 * the drive's "set audio playback start position" command ($D8, by track, playing).
 *
 * Built with HuC (pce-devel/huc), in a copy's folder:
 *
 *     PCE_INCLUDE=<huc>/include/huc PATH=<huc>/bin:$PATH huc pce-cd-sound.c
 *
 * The .pce it writes goes, named syscard3.pce, in a folder of its own given to
 * `nibcase-test --bios` (never a card's BIOS folder: it is no System Card), with the disc
 * tools/pce-cd-disc.py writes. Test artefacts, never packaged. */
#include "huc.h"

char cmd[10];

/* One byte to the drive: wait for its request, put the byte on the bus, acknowledge. */
send(v)
char v;
{
    while (!(peek(0x1800) & 0x40)) ;
    poke(0x1801, v);
    poke(0x1802, 0x80);
    while (peek(0x1800) & 0x40) ;
    poke(0x1802, 0x00);
}

/* One byte from the drive (its status, then its message). */
take()
{
    char v;

    while (!(peek(0x1800) & 0x40)) ;
    v = peek(0x1801);
    poke(0x1802, 0x80);
    while (peek(0x1800) & 0x40) ;
    poke(0x1802, 0x00);
    return v;
}

main()
{
    int i;
    char f;

    set_color(0, 0);
    set_color(1, 511);
    set_font_color(1, 0);
    load_default_font();
    put_string("CD sound state test", 2, 2);

    poke(0x1804, 0x02);     /* reset the drive */
    vsync(2);
    poke(0x1804, 0x00);
    vsync(2);
    poke(0x180F, 0x00);     /* the fader: none, the CD's sound at its full level */

    for (i = 0; i < 10; i++)
        cmd[i] = 0;
    cmd[0] = 0xD8;          /* set audio playback start position */
    cmd[1] = 0x01;          /* and play */
    cmd[2] = 0x02;          /* track 2 (BCD) */
    cmd[9] = 0x80;          /* the position is a track */

    poke(0x1801, 0x81);     /* select the drive */
    poke(0x1800, 0x81);
    for (i = 0; i < 10; i++)
        send(cmd[i]);
    put_hex(take(), 2, 2, 6);   /* status: 00 is good */
    put_hex(take(), 2, 5, 6);   /* message */

    f = 0;
    for (;;) {
        vsync();
        f++;
        put_number(f, 3, 2, 4);
    }
}
