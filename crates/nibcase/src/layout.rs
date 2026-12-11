//! The DS+'s buttons laid out as a system's own pad. A core puts the console's buttons on
//! RetroPad buttons of its choosing (a Mega Drive core may put C, the button most games jump
//! with, on R) and names each in its input descriptors ("A", "C", "Mode"). For a system in
//! [`TABLES`], nibcase reads those names and puts each of the pad's buttons where it sits on
//! the system's pad: a Mega Drive's A, B and C along the DS+'s Y, B and A, as on the console's
//! own pad, whatever RetroPad buttons the core chose. The D-pad, and any button a table doesn't
//! name, go through as they are; a system without a table, or a core whose names don't match
//! it, plays as the core lays it out.
use nibcase_libretro::ffi::*;

/// A system's pad: which of the console's buttons (by the name a core gives it) each DS+ button
/// (as its RetroPad id: the printed face button, L, R, Select, Start) is, and the names a core
/// must give for the table to be used.
pub struct Table {
    pub system: &'static str,
    pub label: &'static str,
    pub keys: &'static [(u32, &'static str)],
    pub required: &'static [&'static str],
}

/// The systems laid out by name. Mega Drive: the six-button pad's A, B, C on the DS+'s left,
/// bottom and right face buttons (the row a Mega Drive pad has under the thumb), X, Y, Z on X,
/// L and R, Mode on Select. Atari 2600: the console's TV type switch, which Stella puts on L3
/// and R3, buttons the DS+ doesn't have, on X (Color) and Y (Black/White); Y was the Booster
/// Grip's second button, which gives way. Fire, Select, Reset and the difficulty switches (L and
/// R their A, L2 and R2 their B) stay where the core has them.
///
/// PC-FX: the pad's lower row, III, II and I, along the DS+'s left,
/// bottom and right face buttons, and its upper row, IV, V and VI, on X, L and R (Beetle PC-FX
/// puts III on X and IV on Y, which breaks the row).
///
/// Saturn: its pad is the Mega Drive's six-button pad with two shoulder buttons, so it is laid
/// out the same way, and a Sega game's buttons are where they are for the Mega Drive: A, B, C
/// (the row nearly every game plays with) on Y, B and A, X, Y, Z on X, L and R, and the pad's
/// own L and R on L2 and R2. The cores put A and B on the DS+'s B and A, X and Y on Y and X,
/// and C and Z on the shoulders, each the other way round (Yabause C on R, YabaSanshiro C on
/// L): the same game would change hands with the core.
///
/// Nintendo 64: ten buttons on the DS+'s ten, the stick the N64's and the D-pad its D-pad. A and
/// B on the DS+'s bottom and left buttons (A is below and right of B on the pad, the thumb's two
/// main buttons). Z, under the pad's grip and held with nearly everything, on L, and R on R: the
/// two large shoulder buttons. The C buttons, a second diamond the DS+ has no room for: C-Up on
/// the top button and C-Down on the right one (the two left over), C-Left and C-Right on L2 and
/// R2 (the pair that turns the camera in most 3D games, one a hand). The pad's L, which few
/// games use (the hand that would press it holds the stick), on Select. Used when the core names
/// the four C buttons, which Mupen64Plus-Next does with Independent C-button Controls on
/// (nibcase's default for it); with it off the core's own layout plays: C buttons on the face
/// buttons while R2 is held.
pub const TABLES: &[Table] = &[
    Table {
        system: "MD",
        label: "Mega Drive",
        keys: &[
            (RETRO_DEVICE_ID_JOYPAD_Y, "A"),
            (RETRO_DEVICE_ID_JOYPAD_B, "B"),
            (RETRO_DEVICE_ID_JOYPAD_A, "C"),
            (RETRO_DEVICE_ID_JOYPAD_X, "X"),
            (RETRO_DEVICE_ID_JOYPAD_L, "Y"),
            (RETRO_DEVICE_ID_JOYPAD_R, "Z"),
            (RETRO_DEVICE_ID_JOYPAD_SELECT, "Mode"),
            (RETRO_DEVICE_ID_JOYPAD_START, "Start"),
        ],
        required: &["A", "B", "C"],
    },
    Table {
        system: "A2600",
        label: "Atari 2600",
        keys: &[
            (RETRO_DEVICE_ID_JOYPAD_X, "Color"),
            (RETRO_DEVICE_ID_JOYPAD_Y, "Black/White"),
        ],
        required: &["Fire", "Color", "Black/White"],
    },
    Table {
        system: "PCFX",
        label: "PC-FX",
        keys: &[
            (RETRO_DEVICE_ID_JOYPAD_Y, "III"),
            (RETRO_DEVICE_ID_JOYPAD_B, "II"),
            (RETRO_DEVICE_ID_JOYPAD_A, "I"),
            (RETRO_DEVICE_ID_JOYPAD_X, "IV"),
            (RETRO_DEVICE_ID_JOYPAD_L, "V"),
            (RETRO_DEVICE_ID_JOYPAD_R, "VI"),
            (RETRO_DEVICE_ID_JOYPAD_SELECT, "Select"),
            (RETRO_DEVICE_ID_JOYPAD_START, "Run"),
        ],
        required: &["I", "II", "III"],
    },
    Table {
        system: "SATURN",
        label: "Saturn",
        keys: &[
            (RETRO_DEVICE_ID_JOYPAD_Y, "A"),
            (RETRO_DEVICE_ID_JOYPAD_B, "B"),
            (RETRO_DEVICE_ID_JOYPAD_A, "C"),
            (RETRO_DEVICE_ID_JOYPAD_X, "X"),
            (RETRO_DEVICE_ID_JOYPAD_L, "Y"),
            (RETRO_DEVICE_ID_JOYPAD_R, "Z"),
            (RETRO_DEVICE_ID_JOYPAD_L2, "L"),
            (RETRO_DEVICE_ID_JOYPAD_R2, "R"),
            (RETRO_DEVICE_ID_JOYPAD_START, "Start"),
        ],
        required: &["A", "B", "C", "X", "Y", "Z"],
    },
    Table {
        system: "N64",
        label: "Nintendo 64",
        keys: &[
            (RETRO_DEVICE_ID_JOYPAD_B, "A"),
            (RETRO_DEVICE_ID_JOYPAD_Y, "B"),
            (RETRO_DEVICE_ID_JOYPAD_X, "C-Up"),
            (RETRO_DEVICE_ID_JOYPAD_A, "C-Down"),
            (RETRO_DEVICE_ID_JOYPAD_L2, "C-Left"),
            (RETRO_DEVICE_ID_JOYPAD_R2, "C-Right"),
            (RETRO_DEVICE_ID_JOYPAD_L, "Z Trigger"),
            (RETRO_DEVICE_ID_JOYPAD_R, "R Shoulder"),
            (RETRO_DEVICE_ID_JOYPAD_SELECT, "L Shoulder"),
            (RETRO_DEVICE_ID_JOYPAD_START, "Start"),
        ],
        required: &["C-Up", "C-Down", "C-Left", "C-Right"],
    },
];

/// A console's second D-pad on the DS+'s stick: the system, and the names a core gives that
/// D-pad's left, right, up and down. The Virtual Boy's pad has a D-pad under each thumb; the
/// DS+ has one D-pad and one stick, and its four face buttons can't be the second D-pad without
/// taking the pad's A and B off them. Beetle VB puts the right D-pad on L2, R2, L3 and R3, of
/// which the DS+ has only the first two: with the stick as that D-pad (Stick as D-pad off, the
/// Virtual Boy's default) those buttons press nothing, rather than half a D-pad.
pub const STICKS: &[(&str, [&str; 4])] = &[(
    "VB",
    [
        "Right D-Pad Left",
        "Right D-Pad Right",
        "Right D-Pad Up",
        "Right D-Pad Down",
    ],
)];

/// How far the stick is pushed before it presses a direction, as for Stick as D-pad (input.rs).
const STICK_PRESSED: i16 = 12000;

/// A RetroPad id's name on the DS+ (its printed button), for the log.
fn ds_name(id: u32) -> &'static str {
    match id {
        RETRO_DEVICE_ID_JOYPAD_A => "A",
        RETRO_DEVICE_ID_JOYPAD_B => "B",
        RETRO_DEVICE_ID_JOYPAD_X => "X",
        RETRO_DEVICE_ID_JOYPAD_Y => "Y",
        RETRO_DEVICE_ID_JOYPAD_L => "L",
        RETRO_DEVICE_ID_JOYPAD_R => "R",
        RETRO_DEVICE_ID_JOYPAD_SELECT => "Select",
        RETRO_DEVICE_ID_JOYPAD_START => "Start",
        RETRO_DEVICE_ID_JOYPAD_UP => "Up",
        RETRO_DEVICE_ID_JOYPAD_DOWN => "Down",
        RETRO_DEVICE_ID_JOYPAD_LEFT => "Left",
        RETRO_DEVICE_ID_JOYPAD_RIGHT => "Right",
        RETRO_DEVICE_ID_JOYPAD_L2 => "L2",
        RETRO_DEVICE_ID_JOYPAD_R2 => "R2",
        RETRO_DEVICE_ID_JOYPAD_L3 => "L3",
        RETRO_DEVICE_ID_JOYPAD_R3 => "R3",
        _ => "?",
    }
}

/// A core's name for a button, as compared: lower case, without "button" around it.
fn plain(name: &str) -> String {
    let n = name.trim().to_ascii_lowercase();
    let n = n.strip_suffix(" button").unwrap_or(&n);
    n.strip_prefix("button ").unwrap_or(n).trim().to_owned()
}

/// How the DS+'s buttons reach the core: for each DS+ RetroPad id, the core's RetroPad ids it
/// presses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    routes: [u16; 16],
    /// The core's buttons for the stick pushed left, right, up and down ([`STICKS`]); none
    /// where the system has no second D-pad or the core doesn't name it.
    stick: [u16; 4],
    /// What it is, for the log: the table's pad and each DS+ button's, or the core's own
    /// names.
    pub said: String,
}

impl Layout {
    /// Each DS+ button its own RetroPad button, as the core lays them out; `descriptors`
    /// (`Core::input_descriptors`) only say what each does.
    pub fn core(descriptors: &[(u32, String)]) -> Layout {
        let mut routes = [0u16; 16];
        for (id, route) in routes.iter_mut().enumerate() {
            *route = 1 << id;
        }
        let names: Vec<String> = descriptors
            .iter()
            .filter(|(id, _)| *id < 16)
            .map(|(id, what)| format!("{}={what}", ds_name(*id)))
            .collect();
        Layout {
            routes,
            stick: [0; 4],
            said: if names.is_empty() {
                "the core's (it names none)".into()
            } else {
                format!("the core's: {}", names.join(" "))
            },
        }
    }

    /// The layout for `system` with a core that describes its buttons as `descriptors`: the
    /// system's table when it has one and the core names its required buttons, else the
    /// core's own.
    pub fn new(system: &str, descriptors: &[(u32, String)]) -> Layout {
        let mut layout = Layout::core(descriptors);
        let find = |name: &str| {
            descriptors
                .iter()
                .find(|(id, what)| *id < 16 && plain(what) == plain(name))
                .map(|(id, _)| *id)
        };
        // A second D-pad the core names whole is the stick's; the buttons the core had it on
        // press nothing.
        if let Some((_, names)) = STICKS.iter().find(|(s, _)| *s == system) {
            let ids: Vec<u32> = names.iter().filter_map(|n| find(n)).collect();
            if ids.len() == names.len() {
                for (way, id) in ids.iter().enumerate() {
                    layout.stick[way] = 1 << id;
                    layout.routes[*id as usize] = 0;
                }
                layout.said += "; the stick is the right D-pad";
            }
        }
        let Some(table) = TABLES.iter().find(|t| t.system == system) else {
            return layout;
        };
        if !table.required.iter().all(|n| find(n).is_some()) {
            layout.said = format!(
                "{} (the core doesn't name {}; {})",
                table.label,
                table.required.join(", "),
                layout.said
            );
            return layout;
        }
        let mut said = Vec::new();
        for (key, name) in table.keys {
            // A button the core doesn't have presses nothing rather than something else.
            let to = find(name);
            layout.routes[*key as usize] = to.map_or(0, |id| 1 << id);
            if to.is_some() {
                said.push(format!("{}={name}", ds_name(*key)));
            }
        }
        layout.said = format!("{} pad: {}", table.label, said.join(" "));
        layout
    }

    /// The core's buttons for the DS+'s stick at `analog` (x, y; down and right positive), where
    /// the stick is the console's second D-pad; none otherwise.
    pub fn stick(&self, analog: [i16; 2]) -> u16 {
        let mut out = 0;
        for (axis, negative, positive) in [(0, 0, 1), (1, 2, 3)] {
            if analog[axis] < -STICK_PRESSED {
                out |= self.stick[negative];
            } else if analog[axis] > STICK_PRESSED {
                out |= self.stick[positive];
            }
        }
        out
    }

    /// The core's buttons for the DS+'s `pad` (a RetroPad mask).
    pub fn apply(&self, pad: u16) -> u16 {
        (0..16)
            .filter(|id| pad & (1 << id) != 0)
            .fold(0, |out, id| out | self.routes[id])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn described(list: &[(u32, &str)]) -> Vec<(u32, String)> {
        list.iter().map(|(id, n)| (*id, (*n).to_owned())).collect()
    }

    const A: u32 = RETRO_DEVICE_ID_JOYPAD_A;
    const B: u32 = RETRO_DEVICE_ID_JOYPAD_B;
    const X: u32 = RETRO_DEVICE_ID_JOYPAD_X;
    const Y: u32 = RETRO_DEVICE_ID_JOYPAD_Y;
    const L: u32 = RETRO_DEVICE_ID_JOYPAD_L;
    const R: u32 = RETRO_DEVICE_ID_JOYPAD_R;
    const SELECT: u32 = RETRO_DEVICE_ID_JOYPAD_SELECT;
    const START: u32 = RETRO_DEVICE_ID_JOYPAD_START;
    const UP: u32 = RETRO_DEVICE_ID_JOYPAD_UP;
    const L2: u32 = RETRO_DEVICE_ID_JOYPAD_L2;
    const R2: u32 = RETRO_DEVICE_ID_JOYPAD_R2;

    fn press(layout: &Layout, ids: &[u32]) -> u16 {
        layout.apply(ids.iter().fold(0, |m, id| m | 1 << id))
    }

    /// A Mega Drive core that puts A on Y, B on B, C on R and X, Y, Z on L, X, A (as some do):
    /// the DS+'s Y, B, A are the pad's A, B, C, its X, L, R the pad's X, Y, Z.
    #[test]
    fn a_mega_drive_pad_is_laid_out_by_its_names() {
        let core = described(&[
            (Y, "A"),
            (B, "B"),
            (R, "C"),
            (L, "X"),
            (X, "Y"),
            (A, "Z"),
            (SELECT, "Mode"),
            (START, "Start"),
        ]);
        let layout = Layout::new("MD", &core);
        assert_eq!(press(&layout, &[A]), 1 << R, "the DS+'s A is C, the jump");
        assert_eq!(press(&layout, &[Y]), 1 << Y, "Y is the pad's A");
        assert_eq!(press(&layout, &[B]), 1 << B);
        assert_eq!(press(&layout, &[X]), 1 << L, "X is X");
        assert_eq!(press(&layout, &[L]), 1 << X, "L is Y");
        assert_eq!(press(&layout, &[R]), 1 << A, "R is Z");
        assert_eq!(press(&layout, &[SELECT, START]), 1 << SELECT | 1 << START);
        assert_eq!(
            press(&layout, &[UP, A]),
            1 << UP | 1 << R,
            "the D-pad goes through"
        );
        assert_eq!(
            layout.said,
            "Mega Drive pad: Y=A B=B A=C X=X L=Y R=Z Select=Mode Start=Start"
        );
    }

    /// The Saturn's two cores name the pad's buttons alike and put C and Z on opposite
    /// shoulders (their input descriptors, read with `nibcase-test --bench`): the DS+'s buttons
    /// are the same Saturn buttons with either.
    #[test]
    fn a_saturn_pad_is_the_same_with_either_core() {
        let yabause = described(&[
            (B, "A"),
            (A, "B"),
            (R, "C"),
            (Y, "X"),
            (X, "Y"),
            (L, "Z"),
            (L2, "L"),
            (R2, "R"),
            (START, "Start"),
        ]);
        let sanshiro = described(&[
            (A, "B"),
            (L, "C"),
            (Y, "X"),
            (B, "A"),
            (X, "Y"),
            (R, "Z"),
            (L2, "L"),
            (R2, "R"),
            (START, "Start"),
        ]);
        let said = "Saturn pad: Y=A B=B A=C X=X L=Y R=Z L2=L R2=R Start=Start";
        for (core, c, z) in [(&yabause, R, L), (&sanshiro, L, R)] {
            let layout = Layout::new("SATURN", core);
            assert_eq!(layout.said, said);
            assert_eq!(press(&layout, &[Y]), 1 << B, "Y is the pad's A");
            assert_eq!(press(&layout, &[B]), 1 << A, "B is B");
            assert_eq!(press(&layout, &[A]), 1 << c, "A is C");
            assert_eq!(press(&layout, &[X]), 1 << Y, "X is X");
            assert_eq!(press(&layout, &[L]), 1 << X, "L is Y");
            assert_eq!(press(&layout, &[R]), 1 << z, "R is Z");
            assert_eq!(press(&layout, &[L2, R2]), 1 << L2 | 1 << R2);
            assert_eq!(press(&layout, &[UP, START]), 1 << UP | 1 << START);
            assert_eq!(press(&layout, &[SELECT]), 1 << SELECT, "not the pad's");
        }
    }

    /// Names are compared without case or "button"; a three-button core has no X, Y, Z, and the
    /// DS+'s X, L, R then press nothing.
    #[test]
    fn a_three_button_core_leaves_the_rest_unpressed() {
        let core = described(&[(Y, "A Button"), (B, "button b"), (A, "c"), (START, "START")]);
        let layout = Layout::new("MD", &core);
        assert_eq!(press(&layout, &[A]), 1 << A);
        assert_eq!(press(&layout, &[Y, B]), 1 << Y | 1 << B);
        assert_eq!(press(&layout, &[X, L, R, SELECT]), 0);
        assert_eq!(press(&layout, &[START]), 1 << START);
    }

    /// Stella's names for an Atari 2600's buttons and switches: the TV type switch comes to X
    /// and Y from L3 and R3; everything else stays where the core has it.
    #[test]
    fn an_atari_2600s_tv_type_switch_is_on_x_and_y() {
        const L2: u32 = RETRO_DEVICE_ID_JOYPAD_L2;
        const L3: u32 = RETRO_DEVICE_ID_JOYPAD_L3;
        const R3: u32 = RETRO_DEVICE_ID_JOYPAD_R3;
        let core = described(&[
            (A, "Trigger"),
            (B, "Fire"),
            (Y, "Booster"),
            (SELECT, "Select"),
            (START, "Reset"),
            (L, "Left Difficulty A"),
            (R, "Right Difficulty A"),
            (L2, "Left Difficulty B"),
            (L3, "Color"),
            (R3, "Black/White"),
        ]);
        let layout = Layout::new("A2600", &core);
        assert_eq!(press(&layout, &[X]), 1 << L3, "X is Color");
        assert_eq!(press(&layout, &[Y]), 1 << R3, "Y is Black/White");
        assert_eq!(
            press(&layout, &[B, A, SELECT, START, L, R, L2, UP]),
            1 << B | 1 << A | 1 << SELECT | 1 << START | 1 << L | 1 << R | 1 << L2 | 1 << UP,
            "the rest as the core has them"
        );
        assert_eq!(layout.said, "Atari 2600 pad: X=Color Y=Black/White");
        // A core that doesn't name the switches plays as it lays itself out.
        let other = Layout::new("A2600", &described(&[(B, "Fire")]));
        assert_eq!(press(&other, &[X, Y]), 1 << X | 1 << Y);
    }

    /// Beetle PC-FX's own layout (III on X, IV on Y): the DS+'s Y, B, A are the pad's lower
    /// row, III, II, I, and its X, L, R the upper row, IV, V, VI. The mode switches go through.
    #[test]
    fn a_pc_fx_pad_keeps_its_rows() {
        const L2: u32 = RETRO_DEVICE_ID_JOYPAD_L2;
        let core = described(&[
            (B, "II"),
            (A, "I"),
            (X, "III"),
            (Y, "IV"),
            (L, "V"),
            (R, "VI"),
            (L2, "MODE 1 (Switch)"),
            (SELECT, "Select"),
            (START, "Run"),
        ]);
        let layout = Layout::new("PCFX", &core);
        assert_eq!(press(&layout, &[Y]), 1 << X, "Y is III");
        assert_eq!(press(&layout, &[X]), 1 << Y, "X is IV");
        assert_eq!(press(&layout, &[B, A]), 1 << B | 1 << A);
        assert_eq!(press(&layout, &[L, R]), 1 << L | 1 << R);
        assert_eq!(press(&layout, &[L2, START]), 1 << L2 | 1 << START);
        assert_eq!(
            layout.said,
            "PC-FX pad: Y=III B=II A=I X=IV L=V R=VI Select=Select Start=Run"
        );
    }

    /// Mupen64Plus-Next with Independent C-button Controls on names every button of the N64
    /// pad (C-Left and C-Right on L and R, Z on L2, R on R2, L on Select): Z and R go to the
    /// DS+'s L and R, the C buttons to X, A, L2 and R2, the pad's L to Select.
    #[test]
    fn a_nintendo_64_pad_is_laid_out_by_its_names() {
        let core = described(&[
            (B, "A Button"),
            (Y, "B Button"),
            (R, "C-Right"),
            (L, "C-Left"),
            (A, "C-Down"),
            (X, "C-Up"),
            (L2, "Z Trigger"),
            (R2, "R Shoulder"),
            (SELECT, "L Shoulder"),
            (START, "Start"),
        ]);
        let layout = Layout::new("N64", &core);
        assert_eq!(press(&layout, &[B, Y]), 1 << B | 1 << Y, "A and B");
        assert_eq!(press(&layout, &[L]), 1 << L2, "L is Z");
        assert_eq!(press(&layout, &[R]), 1 << R2, "R is R");
        assert_eq!(press(&layout, &[X, A]), 1 << X | 1 << A, "C-Up, C-Down");
        assert_eq!(press(&layout, &[L2]), 1 << L, "L2 is C-Left");
        assert_eq!(press(&layout, &[R2]), 1 << R, "R2 is C-Right");
        assert_eq!(press(&layout, &[SELECT, START]), 1 << SELECT | 1 << START);
        assert_eq!(
            layout.said,
            "Nintendo 64 pad: B=A Y=B X=C-Up A=C-Down L2=C-Left R2=C-Right L=Z Trigger \
             R=R Shoulder Select=L Shoulder Start=Start"
        );
        // With the option off the core names no C button (they are on the right stick, or the
        // face buttons while R2 is held): it plays as the core lays it out.
        let own = described(&[
            (B, "A Button (C3)"),
            (Y, "B Button (C2)"),
            (A, "(C1)"),
            (X, "(C4)"),
            (R2, "C Buttons Mode"),
            (L2, "Z Trigger"),
        ]);
        let layout = Layout::new("N64", &own);
        assert_eq!(press(&layout, &[L, R2, A]), 1 << L | 1 << R2 | 1 << A);
        assert!(layout
            .said
            .starts_with("Nintendo 64 (the core doesn't name"));
    }

    /// A core that doesn't name A, B and C plays as it lays itself out; so does a system
    /// without a table.
    #[test]
    fn otherwise_the_core_lays_out_its_own_pad() {
        let odd = described(&[(B, "Jump"), (A, "Fire")]);
        let layout = Layout::new("MD", &odd);
        assert_eq!(press(&layout, &[A, R]), 1 << A | 1 << R);
        assert!(layout
            .said
            .starts_with("Mega Drive (the core doesn't name A, B, C;"));
        let nes = Layout::new("FC", &described(&[(B, "B"), (A, "A")]));
        assert_eq!(press(&nes, &[A, B, X]), 1 << A | 1 << B | 1 << X);
        assert_eq!(nes.said, "the core's: B=B A=A");
        assert_eq!(Layout::new("SFC", &[]).said, "the core's (it names none)");
    }

    /// Beetle VB's pad as the core describes it: the right D-pad on R2, L2, L3 and R3. The
    /// stick is that D-pad; L2 and R2 press nothing; the rest goes through.
    #[test]
    fn a_virtual_boys_right_d_pad_is_the_stick() {
        const L2: u32 = RETRO_DEVICE_ID_JOYPAD_L2;
        const R2: u32 = RETRO_DEVICE_ID_JOYPAD_R2;
        const L3: u32 = RETRO_DEVICE_ID_JOYPAD_L3;
        const R3: u32 = RETRO_DEVICE_ID_JOYPAD_R3;
        let core = described(&[
            (UP, "Left D-Pad Up"),
            (B, "B"),
            (A, "A"),
            (L, "L"),
            (R, "R"),
            (R2, "Right D-Pad Left"),
            (L2, "Right D-Pad Up"),
            (L3, "Right D-Pad Down"),
            (R3, "Right D-Pad Right"),
            (SELECT, "Select"),
            (START, "Start"),
        ]);
        let layout = Layout::new("VB", &core);
        assert_eq!(layout.stick([0, 0]), 0);
        assert_eq!(layout.stick([-20000, 0]), 1 << R2, "left");
        assert_eq!(layout.stick([20000, 0]), 1 << R3, "right");
        assert_eq!(layout.stick([0, -20000]), 1 << L2, "up");
        assert_eq!(layout.stick([0, 20000]), 1 << L3, "down");
        assert_eq!(
            layout.stick([20000, -20000]),
            1 << R3 | 1 << L2,
            "a diagonal"
        );
        assert_eq!(layout.stick([9000, -9000]), 0, "not pushed far enough");
        assert_eq!(
            press(&layout, &[L2, R2]),
            0,
            "no half D-pad on the triggers"
        );
        assert_eq!(
            press(&layout, &[UP, A, B, L, R, SELECT, START]),
            1 << UP | 1 << A | 1 << B | 1 << L | 1 << R | 1 << SELECT | 1 << START
        );
        assert!(layout.said.ends_with("; the stick is the right D-pad"));
        // A core that doesn't name the whole D-pad, and a system without one, keep the stick
        // out of it.
        let half = Layout::new("VB", &described(&[(R2, "Right D-Pad Left"), (A, "A")]));
        assert_eq!(half.stick([-20000, 20000]), 0);
        assert_eq!(press(&half, &[R2]), 1 << R2);
        assert_eq!(Layout::new("MD", &core).stick([-20000, 20000]), 0);
    }
}
