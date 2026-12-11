//! Layered frontend settings and the core options shared with DSlot's installed description.
use nibcase_libretro::{Core, OptionDef};
use nibkit::settings::{Def, Kind, Levels, Scope, Settings, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub fn stem(path: &Path) -> String {
    nibcase_libretro::systems::game_name(path)
}
pub fn core_id(path: &Path) -> String {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    format!(
        "nibcase-{}",
        name.strip_suffix("_libretro").unwrap_or(&name)
    )
}
fn choice(key: &str, label: &str, values: &[(&str, &str)], default: &str) -> Def {
    Def {
        key: key.into(),
        label: label.into(),
        kind: Kind::choice(values),
        levels: Levels::CONSOLE_AND_GAME,
        default: Some(Value::from(default)),
    }
}
/// nibcase's own settings for a game of `system`. A Game & Watch unit is a photograph, not a
/// raster of pixels, so it is fitted to the panel by default rather than scaled by whole steps,
/// and it can be shown whole or as its LCDs alone. A PlayStation game changes resolution as it
/// goes (320 x 240, 512 x 240, 640 x 480) on a 4:3 television, so it is fitted at the TV's
/// shape; its pad is the player's choice. A Saturn game does the same (320 or 352 across, 224 or
/// 240 lines, 640 or 704 x 448 or 480 interlaced, often a menu in one and the game in another),
/// so it is fitted at the TV's shape too. A PSP game's 480 x 272 is twice as large on the panel
/// (960 x 544) by whole steps with square pixels, as every cartridge's is; its stick is the PSP's.
/// An arcade board's picture is the shape of its cabinet's 4:3 monitor (3:4 for an upright one),
/// whatever its pixels: Neo Geo's 320 x 224 and CPS's 384 x 224 alike, by whole steps.
/// The Virtual Boy's 384 x 224 (one eye's picture) is twice as large by whole steps, 768 x 448,
/// with square pixels; its second D-pad is the stick, so Stick as D-pad is off as for the PSP.
/// The Pokémon Mini's 96 x 64 LCD comes from the core five times as large with the LCD's dot
/// gaps drawn (480 x 320: `HANDHELD_DEFAULTS`) and is doubled by whole steps to 960 x 640; the
/// Supervision's 160 x 160 LCD is four times as large, 640 x 640. Both LCDs' pixels are square.
/// An Atari 2600's 160 pixels a line are each about twice as wide as tall on a television, so
/// it is shown at the shape the core gives (Stella: each pixel two wide, 320 : 228 for the whole
/// frame) rather than with square pixels, which would make the picture taller than wide. By
/// whole steps that is 6 x 3 panel pixels for each of the game's, 960 x 684 of the panel's 1024
/// x 768: every column and line the same size, which fitting to the panel's height (3.37 rows a
/// line) would not give, and its pictures are bands of colour a line or two tall. An Atari
/// 7800's 320 x 223 is within a tenth of square, so it keeps square pixels by whole steps (960 x
/// 669) as the other cartridges do: its 320-wide text stays even.
/// A Vectrex draws lines, not pixels, on an upright 33:41 tube: it is fitted to the panel's
/// height in its own shape (the core draws it at that size, `HANDHELD_DEFAULTS`), and its stick
/// is the Vectrex's analog stick. A ColecoVision's 256 x 192 is the panel's 1024 x 768 at four
/// times, by whole steps; its bottom panel is on in play, for the controller's keypad
/// (keypad.rs). An Intellivision's 352 x 224 goes twice into the panel by whole steps (Fit
/// fills its width); its stick is the controller's 16-direction disc.
/// whatever its pixels: Neo Geo's 320 x 224 and CPS's 384 x 224 alike, by whole steps. A Neo Geo
/// CD game is the arcade Neo Geo's picture on a television: the same. A PC-FX game changes
/// resolution too (256 or 341 pixels across, 240 or 480 lines, its video at others) on a 4:3
/// television: fitted at the TV's shape, as the PlayStation's. A SuperGrafx game is a PC
/// Engine's picture: whole steps, square pixels.
/// A Dreamcast game draws 640 x 480 for a 4:3 television (some menus and 2D games 320 x 240,
/// and the core's Internal Resolution multiplies either), so it is fitted at the TV's shape,
/// the panel's own 4:3: 1024 x 768, 1.6 times, smoothly. Its stick is the Dreamcast's.
/// A Nintendo 64 game is drawn by the GPU at the size the core's 4:3 Resolution option says
/// (640 x 480 by default, not the console's own 320 x 240), for a 4:3 television, the panel's
/// own shape: it is fitted at the TV's shape and fills the panel whatever that size is (by whole
/// steps 640 x 480 would stay at 1x). Its stick is the N64's.
/// A PICO-8 cart's 128 x 128 is six times its size by whole steps (768 x 768, the top panel's
/// height) with square pixels, as it is drawn: the defaults, nothing of its own.
/// A TIC-80 cart's picture is 256 x 144 with the border the core draws round its 240 x 136, four
/// times its size by whole steps (1024 x 576, the panel's full width): the defaults too.
/// A WASM-4 cart's 160 x 160 is four times its size (640 x 640), square: the defaults again.
/// The Arduboy's 128 x 64 is eight times its size (1024 x 512, the panel's width), and again.
pub fn frontend(system: &str) -> Vec<Def> {
    let mut defs = vec![
        choice(
            "scale",
            "Scale",
            &[("integer", "Integer"), ("fit", "Fit")],
            if matches!(
                system,
                "GW" | "PS" | "VECTREX" | "PCFX" | "DREAMCAST" | "SATURN" | "N64"
            ) {
                "fit"
            } else {
                "integer"
            },
        ),
        choice(
            "aspect",
            "Aspect",
            &[("square", "Square pixels"), ("tv", "Console TV shape")],
            if matches!(
                system,
                "PS" | "ARCADE" | "A2600" | "PCFX" | "NEOCD" | "DREAMCAST" | "SATURN" | "N64"
            ) {
                "tv"
            } else {
                "square"
            },
        ),
        choice(
            "timing",
            "Timing",
            &[("smooth", "Smooth"), ("exact", "Exact speed")],
            "smooth",
        ),
        choice(
            "bottom",
            "Bottom screen in play",
            &[("off", "Off"), ("on", "On")],
            if crate::keypad::pad(system).is_some() {
                "on"
            } else {
                "off"
            },
        ),
        Def {
            key: "resume".into(),
            label: "Resume where I left off".into(),
            kind: Kind::Toggle,
            levels: Levels::CONSOLE_AND_GAME,
            default: Some(true.into()),
        },
        // A Virtual Boy has a second D-pad: the stick is that (layout.rs, `STICKS`).
        // A PSP has an analog stick of its own: the stick is that, and the D-pad the D-pad. So
        // has a Vectrex; an Intellivision's disc has 16 directions, which the stick gives it.
        // So has a Dreamcast pad.
        // The Nintendo 64's pad too.
        Def {
            key: "stick".into(),
            label: "Stick as D-pad".into(),
            kind: Kind::Toggle,
            levels: Levels::CONSOLE_AND_GAME,
            default: Some(
                (!matches!(
                    system,
                    "PSP" | "VB" | "INTV" | "VECTREX" | "DREAMCAST" | "N64"
                ))
                .into(),
            ),
        },
    ];
    if system == "PS" {
        defs.insert(
            0,
            choice(
                "pad",
                "Controller",
                &[
                    ("digital", "Digital pad"),
                    ("dualshock", "DualShock (analog stick)"),
                ],
                "digital",
            ),
        );
    }
    if system == "GW" {
        // Game & Watch: the whole unit as photographed, or its LCDs alone (unit.rs).
        defs.insert(
            0,
            choice(
                "show",
                "Show",
                &[("unit", "Whole unit"), ("screen", "Screen only")],
                "unit",
            ),
        );
        defs.insert(
            1,
            choice(
                "lcd",
                "LCD in Screen only",
                &[("bright", "Brighter"), ("photo", "As photographed")],
                "bright",
            ),
        );
    }
    defs
}
pub fn core_def(core: &str, option: &OptionDef) -> Def {
    Def {
        key: format!("{core}.{}", option.key),
        label: option.label.clone(),
        kind: Kind::Choice(
            option
                .values
                .iter()
                .map(|(v, l)| (Value::from(v.clone()), l.clone()))
                .collect(),
        ),
        levels: Levels::CONSOLE_AND_GAME,
        default: Some(nibcase_libretro::systems::option_default(core, option).into()),
    }
}
pub struct Preferences {
    pub id: String,
    pub system: String,
    pub name: String,
    own: Settings,
    shared: Option<Settings>,
    declared: BTreeSet<String>,
    cli: BTreeMap<String, String>,
    /// Core option defaults this game's own bytes call for (`systems::rom_defaults`): below
    /// every setting, above the core's default.
    pub rom_defaults: BTreeMap<String, String>,
}
impl Preferences {
    pub fn new(core: &Path, system: &str, name: &str, cli: BTreeMap<String, String>) -> Self {
        let id = core_id(core);
        let own = Settings::load(
            nibkit::paths::AppDirs::new("nibcase")
                .config
                .join("settings.toml"),
        );
        #[cfg(feature = "dslot")]
        let (shared, declared) = {
            let descriptions = nibkit::dslot::Emulators::load(&nibkit::dslot::description_dirs());
            let declared = descriptions
                .get(&id)
                .map(|e| e.options_for(system).map(|o| o.def.key.clone()).collect())
                .unwrap_or_default();
            (nibkit::dslot::settings_file().map(Settings::load), declared)
        };
        #[cfg(not(feature = "dslot"))]
        let (shared, declared) = (None, BTreeSet::new());
        Self {
            id,
            system: system.into(),
            name: name.into(),
            own,
            shared,
            declared,
            cli,
            rom_defaults: BTreeMap::new(),
        }
    }
    pub fn scope(&self, game: bool) -> Scope {
        if game {
            Scope::Game(Scope::game_key(&self.system, &self.name))
        } else {
            Scope::Console(self.system.clone())
        }
    }
    fn chain(&self, game: bool) -> Vec<Scope> {
        if game {
            vec![self.scope(true), self.scope(false)]
        } else {
            vec![self.scope(false)]
        }
    }
    fn store(&self, key: &str) -> &Settings {
        if self.declared.contains(key) {
            self.shared.as_ref().unwrap_or(&self.own)
        } else {
            &self.own
        }
    }
    fn store_mut(&mut self, key: &str) -> &mut Settings {
        if self.declared.contains(key) {
            self.shared.as_mut().unwrap_or(&mut self.own)
        } else {
            &mut self.own
        }
    }
    pub fn value(&self, def: &Def, game: bool) -> Value {
        let chain = self.chain(game);
        let store = self.store(&def.key);
        // Set at no level: what the game says about itself, before the option's default.
        let from_game = store
            .source(&chain, def)
            .is_none()
            .then(|| def.key.strip_prefix(&format!("{}.", self.id)))
            .flatten()
            .and_then(|key| self.rom_defaults.get(key))
            .map(|v| Value::from(v.as_str()))
            .filter(|v| def.accepts(v));
        from_game
            .or_else(|| store.value(&chain, def))
            .or_else(|| def.default.clone())
            .unwrap_or(Value::String(String::new()))
    }
    pub fn set_here(&self, def: &Def, game: bool) -> bool {
        self.store(&def.key)
            .get(&self.scope(game), &def.key)
            .is_some()
    }
    pub fn show(&self, def: &Def, game: bool) -> nibkit::menu::Value {
        let value = self.value(def, game);
        let shown = def.show(&value);
        if self.set_here(def, game) {
            nibkit::menu::Value::Text(shown)
        } else {
            nibkit::menu::Value::Inherited(format!(
                "Use {} ({shown})",
                if game {
                    self.system.as_str()
                } else {
                    "default"
                }
            ))
        }
    }
    pub fn change(&mut self, def: &Def, game: bool, step: i32) -> Result<(), String> {
        if let Some(key) = def.key.strip_prefix(&format!("{}.", self.id)) {
            self.cli.remove(key);
        }
        let scope = self.scope(game);
        let current = self.value(def, game);
        let next = if self.set_here(def, game) {
            def.step(Some(&current), step)
        } else {
            current
        };
        let store = self.store_mut(&def.key);
        store.set(scope, &def.key, next);
        store.save().map_err(|e| e.to_string())
    }
    pub fn reset(&mut self, def: &Def, game: bool) -> Result<(), String> {
        if let Some(key) = def.key.strip_prefix(&format!("{}.", self.id)) {
            self.cli.remove(key);
        }
        let scope = self.scope(game);
        let store = self.store_mut(&def.key);
        store.reset(&scope, &def.key);
        store.save().map_err(|e| e.to_string())
    }
    pub fn text(&self, key: &str) -> String {
        frontend(&self.system)
            .into_iter()
            .find(|d| d.key == key)
            .map(|d| self.value(&d, true).as_str().unwrap_or("").into())
            .unwrap_or_default()
    }
    pub fn enabled(&self, key: &str) -> bool {
        frontend(&self.system)
            .into_iter()
            .find(|d| d.key == key)
            .and_then(|d| self.value(&d, true).as_bool())
            .unwrap_or(false)
    }
    pub fn apply(&self, core: &mut Core, _initial: bool) -> Result<(), String> {
        let options: Vec<_> = core.options().cloned().collect();
        for option in options {
            let def = core_def(&self.id, &option);
            let value = self.value(&def, true);
            let value = self
                .cli
                .get(&option.key)
                .cloned()
                .unwrap_or_else(|| value.as_str().unwrap_or(&option.default).into());
            // A value the core doesn't offer (any more: Flycast's Per-Pixel alpha sorting on
            // OpenGL ES 3.1) leaves the core's own choice.
            if core.value(&option.key) != Some(value.as_str())
                && option.values.iter().any(|v| v.0 == value)
            {
                core.set_option(&option.key, &value)?;
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The PC-FX is fitted at the television's shape, as the PlayStation; the Neo Geo CD is the
    /// arcade's 4:3 by whole steps; the SuperGrafx is the PC Engine's whole steps of square
    /// pixels.
    #[test]
    fn display_defaults_by_system() {
        let default = |system: &str, key: &str| {
            frontend(system)
                .into_iter()
                .find(|d| d.key == key)
                .and_then(|d| d.default)
        };
        for (system, scale, aspect) in [
            ("PCFX", "fit", "tv"),
            ("PS", "fit", "tv"),
            ("NEOCD", "integer", "tv"),
            ("ARCADE", "integer", "tv"),
            ("SGFX", "integer", "square"),
            ("PCE", "integer", "square"),
        ] {
            assert_eq!(
                default(system, "scale"),
                Some(Value::from(scale)),
                "{system}"
            );
            assert_eq!(
                default(system, "aspect"),
                Some(Value::from(aspect)),
                "{system}"
            );
        }
    }
    #[test]
    fn early_consoles_defaults() {
        let default = |system: &str, key: &str| {
            let def = frontend(system).into_iter().find(|d| d.key == key).unwrap();
            def.default.unwrap()
        };
        // The Vectrex fitted in its own shape, its stick the Vectrex's; the Intellivision's
        // stick its disc; the ColecoVision's stick its joystick, its keypad on the bottom.
        assert_eq!(default("VECTREX", "scale"), Value::from("fit"));
        assert_eq!(default("VECTREX", "aspect"), Value::from("square"));
        assert_eq!(default("VECTREX", "stick"), Value::from(false));
        assert_eq!(default("INTV", "stick"), Value::from(false));
        assert_eq!(default("INTV", "scale"), Value::from("integer"));
        assert_eq!(default("COLECO", "stick"), Value::from(true));
        assert_eq!(default("COLECO", "scale"), Value::from("integer"));
        assert_eq!(default("COLECO", "bottom"), Value::from("on"));
        assert_eq!(default("INTV", "bottom"), Value::from("off"));
        assert_eq!(default("SFC", "bottom"), Value::from("off"));
        assert_eq!(default("SFC", "stick"), Value::from(true));
    }
    /// A Nintendo 64 game fills the 4:3 panel at the TV's shape, and the stick is its own.
    #[test]
    fn a_nintendo_64_game_is_fitted_and_keeps_its_stick() {
        let default = |system: &str, key: &str| {
            frontend(system)
                .into_iter()
                .find(|d| d.key == key)
                .and_then(|d| d.default)
        };
        assert_eq!(default("N64", "scale"), Some(Value::from("fit")));
        assert_eq!(default("N64", "aspect"), Some(Value::from("tv")));
        assert_eq!(default("N64", "stick"), Some(false.into()));
        assert_eq!(default("SFC", "scale"), Some(Value::from("integer")));
        assert_eq!(default("SFC", "stick"), Some(true.into()));
    }
    #[test]
    fn names_match_dslot() {
        for name in [
            "Moon Bay.sfc",
            "Moon Bay.smc.zip",
            "Moon Bay.SFC.ZIP",
            "Moon Bay.md.zip",
            "Moon Bay.GG.ZIP",
            "Moon Bay.lnx.zip",
            "Moon Bay.NES.ZIP",
            "Moon Bay.unif.zip",
        ] {
            assert_eq!(stem(Path::new(name)), "Moon Bay");
        }
        assert_eq!(
            core_id(Path::new("/usr/lib/libretro/nestopia_libretro.so")),
            "nibcase-nestopia"
        );
        assert_eq!(
            core_id(Path::new("/usr/lib/libretro/snes9x_libretro.so")),
            "nibcase-snes9x"
        );
    }
    /// The Virtual Boy's stick is its second D-pad and the PSP's its own, so neither doubles the
    /// D-pad by default; the Pokémon Mini and Supervision are scaled by whole steps with square
    /// pixels, as cartridges are.
    #[test]
    fn virtual_boy_pokemon_mini_and_supervision_defaults() {
        let default = |system: &str, key: &str| {
            frontend(system)
                .into_iter()
                .find(|d| d.key == key)
                .and_then(|d| d.default)
        };
        assert_eq!(default("VB", "stick"), Some(false.into()));
        for system in ["POKE", "SUPERVISION", "SFC"] {
            assert_eq!(default(system, "stick"), Some(true.into()), "{system}");
        }
        for system in ["VB", "POKE", "SUPERVISION"] {
            assert_eq!(default(system, "scale"), Some("integer".into()), "{system}");
            assert_eq!(default(system, "aspect"), Some("square".into()), "{system}");
        }
    }
    /// A Saturn game changes resolution as it goes, as a PlayStation game does: fitted, at the
    /// television's shape. No pad to choose: the core's is the Saturn's own.
    #[test]
    fn a_saturn_game_is_fitted_at_the_tvs_shape() {
        let default = |system: &str, key: &str| {
            frontend(system)
                .into_iter()
                .find(|d| d.key == key)
                .and_then(|d| d.default)
        };
        assert_eq!(default("SATURN", "scale"), Some(Value::from("fit")));
        assert_eq!(default("SATURN", "aspect"), Some(Value::from("tv")));
        assert_eq!(default("SATURN", "stick"), Some(true.into()));
        assert!(default("SATURN", "pad").is_none());
        assert_eq!(default("MD", "scale"), Some(Value::from("integer")));
    }
}
