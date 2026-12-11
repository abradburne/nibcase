//! Controllers with a 12-key keypad: the ColecoVision's and the Intellivision's.
//!
//! Games of both are started, and their levels chosen, on the keypad. Each core puts what it can
//! of it on RetroPad buttons, named in its input descriptors and its documentation:
//!
//! - **Gearcoleco** (ColecoVision): 1 to 8 on Y, X, L, R, L2, R2, L3, R3, `*` on Start, `#` on
//!   Select, and 9 and 0 on the left stick's Y and X axes. The DS+ has no L3 or R3, and its
//!   stick is the joystick, so 7 to 0 have no button: the bottom panel carries the whole keypad
//!   as touch keys ([`Pad`]), each sent as the button or axis the core reads it from. The real
//!   stick is never passed to this core as an analog stick, or every push of it would be a 9 or
//!   a 0.
//! - **FreeIntv** (Intellivision): its own mini keypad, drawn over the game while L or R is
//!   held (the D-pad moves, a face button presses), reaches all twelve; X repeats the last key,
//!   L2 and R2 are Clear and Enter. It reads 1 to 9 from the right stick, which nibcase doesn't
//!   have, so it has no touch keypad here yet ([`CONTROLS`] says how it is played).
//!
//! A touch key is a tap: the key is held for [`HOLD`] frames, then let go.

use nibcase_libretro::ffi::*;

/// What the core reads a key from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Send {
    /// A RetroPad button, by its id.
    Button(u32),
    /// The left stick pushed along X.
    AxisX,
    /// The left stick pushed along Y.
    AxisY,
}

/// A system's keypad: its twelve keys in the controller's order, four rows of three, each with
/// its label and what the core reads it from.
pub struct Pad {
    pub system: &'static str,
    pub keys: [(&'static str, Send); 12],
}

/// The keypads with touch keys. ColecoVision, as Gearcoleco's input descriptors name them
/// ("Keypad 1" on Y ... "Keypad 9" on the left stick's Y, "Keypad 0" on its X).
pub const PADS: &[Pad] = &[Pad {
    system: "COLECO",
    keys: [
        ("1", Send::Button(RETRO_DEVICE_ID_JOYPAD_Y)),
        ("2", Send::Button(RETRO_DEVICE_ID_JOYPAD_X)),
        ("3", Send::Button(RETRO_DEVICE_ID_JOYPAD_L)),
        ("4", Send::Button(RETRO_DEVICE_ID_JOYPAD_R)),
        ("5", Send::Button(RETRO_DEVICE_ID_JOYPAD_L2)),
        ("6", Send::Button(RETRO_DEVICE_ID_JOYPAD_R2)),
        ("7", Send::Button(RETRO_DEVICE_ID_JOYPAD_L3)),
        ("8", Send::Button(RETRO_DEVICE_ID_JOYPAD_R3)),
        ("9", Send::AxisY),
        ("*", Send::Button(RETRO_DEVICE_ID_JOYPAD_START)),
        ("0", Send::AxisX),
        ("#", Send::Button(RETRO_DEVICE_ID_JOYPAD_SELECT)),
    ],
}];

/// The touch keypad of `system` (its folder name), if it has one.
pub fn pad(system: &str) -> Option<&'static Pad> {
    PADS.iter().find(|p| p.system == system)
}

/// How a system with a keypad is played on the DS+, for the menu's Play page and the bottom
/// panel: what, and what it does.
pub const CONTROLS: &[(&str, &[(&str, &str)])] = &[
    (
        "COLECO",
        &[
            ("D-pad, stick", "The joystick"),
            ("B, A", "The left and right fire buttons"),
            ("Y, X, L, R", "Keypad 1, 2, 3, 4"),
            ("L2, R2", "Keypad 5, 6"),
            ("Start, Select", "Keypad * and #"),
            ("Bottom screen", "The whole keypad, by touch"),
        ],
    ),
    (
        "INTV",
        &[
            ("Stick", "The disc, 16 directions (D-pad: 8)"),
            ("A, B, Y", "The left, right and top action buttons"),
            ("L or R held", "Keypad: D-pad chooses, A presses"),
            ("X", "The keypad key pressed last"),
            ("L2, R2", "Keypad Clear, Enter"),
            ("Start", "Pause"),
            ("Select", "Swap the left and right controllers"),
        ],
    ),
    (
        "VECTREX",
        &[
            ("Stick", "The Vectrex's analog stick (D-pad: full tilt)"),
            ("A, B, X, Y", "Buttons 1, 2, 3, 4"),
        ],
    ),
];

/// [`CONTROLS`] for `system`; none for a system played with its pad as it is.
pub fn controls(system: &str) -> &'static [(&'static str, &'static str)] {
    CONTROLS
        .iter()
        .find(|(s, _)| *s == system)
        .map_or(&[], |(_, c)| c)
}

/// Frames a tapped key is held: long enough for a game that reads its keypad every few frames.
pub const HOLD: u32 = 8;

/// The key a tap is holding, and for how many more frames.
#[derive(Debug, Default)]
pub struct Taps {
    held: Option<(usize, u32)>,
}

impl Taps {
    /// Key `key` (its place in [`Pad::keys`]) tapped: held from the next frame, in place of
    /// any key still held.
    pub fn tap(&mut self, key: usize) {
        if key < 12 {
            self.held = Some((key, HOLD));
        }
    }

    /// The key being held, to light it.
    pub fn held(&self) -> Option<usize> {
        self.held.map(|(key, _)| key)
    }

    /// No key held (a state was loaded, the game restarted).
    pub fn clear(&mut self) {
        self.held = None;
    }

    /// The buttons and the left stick for the next frame of a game with keypad `pad`: the
    /// player's `buttons` with the held key's on top. The stick is the held key's axis and
    /// nothing else where the core reads keys from it (the player's stick is the joystick
    /// then, through the D-pad's buttons); elsewhere it is the player's `stick`.
    pub fn frame(&mut self, pad: &Pad, buttons: u16, stick: [i16; 2]) -> (u16, [i16; 2]) {
        let axes = pad
            .keys
            .iter()
            .any(|(_, send)| matches!(send, Send::AxisX | Send::AxisY));
        let mut out = (buttons, if axes { [0; 2] } else { stick });
        if let Some((key, left)) = self.held {
            match pad.keys[key].1 {
                Send::Button(id) => out.0 |= 1 << id,
                Send::AxisX => out.1[0] = i16::MAX,
                Send::AxisY => out.1[1] = i16::MAX,
            }
            self.held = (left > 1).then_some((key, left - 1));
        }
        out
    }
}

/// A key's box `(x, y, w, h)` on the bottom panel, in its 1024 x 768 units: four rows of three,
/// in the middle.
pub fn key_box(key: usize) -> (f32, f32, f32, f32) {
    let (column, row) = ((key % 3) as f32, (key / 3) as f32);
    (
        KEYS_X + column * (KEY_W + GAP),
        KEYS_Y + row * (KEY_H + GAP),
        KEY_W,
        KEY_H,
    )
}

const KEY_W: f32 = 190.0;
const KEY_H: f32 = 118.0;
const GAP: f32 = 18.0;
const KEYS_X: f32 = (1024.0 - 3.0 * KEY_W - 2.0 * GAP) / 2.0;
const KEYS_Y: f32 = 150.0;

/// Which key is under `(x, y)` on the bottom panel.
pub fn hit(x: f32, y: f32) -> Option<usize> {
    (0..12).find(|&key| {
        let (bx, by, bw, bh) = key_box(key);
        x >= bx && x < bx + bw && y >= by && y < by + bh
    })
}

/// The bottom panel in play: the game's name, the keypad (the held key lit) and how the rest of
/// the controller is played.
pub fn card(pad: &Pad, name: &str, held: Option<usize>) -> Vec<nibkit::menu::Draw> {
    use nibkit::menu::{colour, Draw};
    let text =
        |text: &str, size: f32, bold: bool, x: f32, y: f32, anchor: f32, colour| Draw::Text {
            text: text.into(),
            size,
            bold,
            x,
            y,
            anchor,
            colour,
        };
    let mut out = vec![text(name, 34.0, true, 512.0, 56.0, 0.5, colour::WHITE)];
    for (key, (label, _)) in pad.keys.iter().enumerate() {
        let (x, y, w, h) = key_box(key);
        let lit = held == Some(key);
        out.push(Draw::Round {
            x,
            y,
            w,
            h,
            radius: 22.0,
            colour: colour::PANEL,
        });
        out.push(Draw::Frame {
            x,
            y,
            w,
            h,
            radius: 22.0,
            width: 3.0,
            colour: if lit { colour::WHITE } else { colour::GOLD },
        });
        out.push(text(
            label,
            52.0,
            true,
            x + w / 2.0,
            y + h / 2.0 - 34.0,
            0.5,
            if lit { colour::GOLD } else { colour::WHITE },
        ));
    }
    let hint = "Tap elsewhere for the menu";
    out.push(text(hint, 24.0, false, 512.0, 716.0, 0.5, colour::DIM));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const Y: u16 = 1 << RETRO_DEVICE_ID_JOYPAD_Y;
    const R3: u16 = 1 << RETRO_DEVICE_ID_JOYPAD_R3;
    const START: u16 = 1 << RETRO_DEVICE_ID_JOYPAD_START;
    const SELECT: u16 = 1 << RETRO_DEVICE_ID_JOYPAD_SELECT;
    const UP: u16 = 1 << RETRO_DEVICE_ID_JOYPAD_UP;

    /// The ColecoVision's keys are where Gearcoleco reads them: its descriptors' "Keypad 1" on
    /// Y through "Keypad 8" on R3, `*` on Start, `#` on Select, 9 and 0 on the stick's axes.
    #[test]
    fn the_colecovision_keypad_is_sent_as_gearcoleco_reads_it() {
        let pad = pad("COLECO").unwrap();
        let labels: Vec<&str> = pad.keys.iter().map(|(l, _)| *l).collect();
        assert_eq!(
            labels,
            ["1", "2", "3", "4", "5", "6", "7", "8", "9", "*", "0", "#"]
        );
        let press = |key: usize| {
            let mut taps = Taps::default();
            taps.tap(key);
            taps.frame(pad, 0, [0; 2])
        };
        assert_eq!(press(0), (Y, [0, 0]));
        assert_eq!(press(7), (R3, [0, 0]));
        assert_eq!(press(8), (0, [0, i16::MAX]), "9 is the stick's Y axis");
        assert_eq!(press(9), (START, [0, 0]));
        assert_eq!(press(10), (0, [i16::MAX, 0]), "0 is the stick's X axis");
        assert_eq!(press(11), (SELECT, [0, 0]));
        // Every key is sent as something of its own.
        let mut seen: Vec<Send> = pad.keys.iter().map(|(_, s)| *s).collect();
        seen.dedup();
        assert_eq!(seen.len(), 12);
        assert!(super::pad("SFC").is_none() && super::pad("INTV").is_none());
    }

    /// A tap holds its key for HOLD frames over the player's own buttons, then lets go; the
    /// player's stick never reaches a core that reads keys from it.
    #[test]
    fn a_tap_is_held_then_let_go_and_the_stick_is_kept_from_the_keys() {
        let pad = pad("COLECO").unwrap();
        let mut taps = Taps::default();
        // The stick pushed hard: no 9, no 0.
        assert_eq!(taps.frame(pad, UP, [30000, -30000]), (UP, [0, 0]));
        taps.tap(0);
        assert_eq!(taps.held(), Some(0));
        for _ in 0..HOLD {
            assert_eq!(taps.frame(pad, UP, [30000, 0]), (UP | Y, [0, 0]));
        }
        assert_eq!(taps.held(), None);
        assert_eq!(taps.frame(pad, UP, [0, 0]), (UP, [0, 0]));
        // A second tap takes over from the first; a load lets go.
        taps.tap(0);
        taps.tap(8);
        assert_eq!(taps.frame(pad, 0, [0; 2]), (0, [0, i16::MAX]));
        taps.clear();
        assert_eq!(taps.frame(pad, 0, [0; 2]), (0, [0, 0]));
        taps.tap(12);
        assert_eq!(taps.held(), None);
    }

    /// The keys are on the panel, apart, and found by where they are; between and around them
    /// is no key (a tap there opens the menu).
    #[test]
    fn keys_are_found_by_touch() {
        for key in 0..12 {
            let (x, y, w, h) = key_box(key);
            assert!(x >= 0.0 && y >= 0.0 && x + w <= 1024.0 && y + h <= 768.0);
            assert_eq!(hit(x + w / 2.0, y + h / 2.0), Some(key));
            assert_eq!(hit(x + 1.0, y + 1.0), Some(key));
        }
        let (x, y, w, h) = key_box(0);
        assert_eq!(hit(x + w + GAP / 2.0, y + h / 2.0), None);
        assert_eq!(hit(20.0, 20.0), None);
        assert_eq!(hit(512.0, 740.0), None);
        // The middle of the bottom row is 0, as on the controller.
        let (x, y, w, h) = key_box(10);
        assert_eq!((x + w / 2.0, y < 768.0 - h), (512.0, true));
    }

    #[test]
    fn controls_are_listed_for_the_keypad_systems() {
        assert_eq!(controls("COLECO").len(), 6);
        assert!(controls("INTV")
            .iter()
            .any(|(what, _)| *what == "L or R held"));
        assert_eq!(controls("VECTREX").len(), 2);
        assert!(controls("SFC").is_empty());
        let draws = card(pad("COLECO").unwrap(), "Coast", Some(3));
        // The name, twelve keys of three draws each, and the hint.
        assert_eq!(draws.len(), 1 + 12 * 3 + 1);
    }
}
