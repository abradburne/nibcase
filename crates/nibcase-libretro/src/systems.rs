//! The systems nibcase plays (cartridge consoles and Game & Watch), shared by the player and
//! the DSlot descriptor generator.
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Snes,
    Nes,
    MegaDrive,
    GameGear,
    Lynx,
    /// Nintendo's Game & Watch, as MADrigal's simulators converted to `.mgw` (gw-libretro).
    GameAndWatch,
    MasterSystem,
    /// PC Engine / TurboGrafx-16 HuCards.
    PcEngine,
    /// PC Engine CD-ROM² discs; the player's System Card (`syscard3.pce`) in `BIOS/`.
    PcEngineCd,
    /// Neo Geo Pocket and Pocket Color.
    NeoGeoPocket,
    /// WonderSwan and WonderSwan Color.
    WonderSwan,
    /// Famicom Disk System; the player's `disksys.rom` in `BIOS/`.
    DiskSystem,
    /// Sega SG-1000. Its folder is `SG1000`.
    Sg1000,
    /// Sony PlayStation: discs as `.chd`, `.cue` with its tracks, `.pbp`, or an `.m3u` listing a
    /// game's discs. The BIOS is the player's own and optional (the core has its own, HLE).
    PlayStation,
    /// Sony PSP: UMDs as `.iso`, `.cso` or `.chd`, and PSN downloads as `EBOOT.PBP` (often in a
    /// folder of their own). No BIOS: the core has its own firmware (HLE). The core draws with the
    /// GPU (OpenGL ES 3).
    Psp,
    /// Arcade boards (Neo Geo, CPS-1/2/3, Toaplan, Cave and the others FinalBurn Neo plays):
    /// each game a MAME-style set, a `.zip` or `.7z` the core reads whole, named by its set
    /// (`mslug.zip`). A board's BIOS set (`neogeo.zip`) is the player's own, in `BIOS/` or beside
    /// the games.
    Arcade,
    /// Sega's Mega-CD (Sega CD): discs as `.chd`, `.cue` with its tracks, `.iso`, or an `.m3u`
    /// listing a game's discs. Its folder is `SEGACD`. The BIOS is the player's own, for the
    /// disc's region ([`System::bios_one_of`]).
    MegaCd,
    /// Sega's 32X: `.32x` carts, played on a Mega Drive. Its folder is `32X`.
    Sega32x,
    /// Sega's Pico, the children's console: its carts are Mega Drive dumps (`.md`), so known by
    /// their folder, `PICO`.
    Pico,
    /// PICO-8 carts, played by a reimplementation (FAKE-08; Lexaloffle's own PICO-8 is not
    /// used): `.p8` text carts and `.p8.png` carts, a PNG picture of the cartridge with the
    /// game hidden in its pixels ([`is_p8_png`]). Its folder is `PICO8`; `PICO` is Sega's.
    Pico8,
    /// TIC-80, the fantasy computer, by its own libretro core: `.tic` carts. Its folder is
    /// `TIC80`.
    Tic80,
    /// WASM-4, the WebAssembly fantasy console, by its own libretro core: `.wasm` carts. Its
    /// folder is `WASM4`.
    Wasm4,
    /// The Arduboy, by Ardens: `.hex` programs and `.arduboy` packages (a zip the core opens
    /// itself: the program, its FX data, its details). Its folder is `ARDUBOY`.
    Arduboy,
}
/// A core nibcase registers with DSlot: `/usr/lib/libretro/<name>_libretro.so`, described as
/// `nibcase-<name>`, playing these systems (the first is the one it is inferred for).
#[derive(Clone, Copy)]
pub struct CoreSpec {
    pub name: &'static str,
    pub systems: &'static [System],
}
pub const CORES: &[CoreSpec] = &[
    CoreSpec {
        name: "snes9x",
        systems: &[System::Snes],
    },
    CoreSpec {
        name: "nestopia",
        systems: &[System::Nes, System::DiskSystem],
    },
    CoreSpec {
        name: "blastem",
        systems: &[System::MegaDrive],
    },
    CoreSpec {
        name: "gearsystem",
        systems: &[System::GameGear, System::MasterSystem, System::Sg1000],
    },
    CoreSpec {
        name: "handy",
        systems: &[System::Lynx],
    },
    CoreSpec {
        name: "gw",
        systems: &[System::GameAndWatch],
    },
    CoreSpec {
        name: "mednafen_pce_fast",
        systems: &[System::PcEngine, System::PcEngineCd],
    },
    CoreSpec {
        name: "mednafen_ngp",
        systems: &[System::NeoGeoPocket],
    },
    CoreSpec {
        name: "mednafen_wswan",
        systems: &[System::WonderSwan],
    },
    CoreSpec {
        name: "pcsx_rearmed",
        systems: &[System::PlayStation],
    },
    CoreSpec {
        name: "ppsspp",
        systems: &[System::Psp],
    },
    CoreSpec {
        name: "fbneo",
        systems: &[System::Arcade],
    },
    // The Mega Drive's default, over blastem (half the time a frame on the RG DS+); second to
    // gearsystem for the 8-bit systems, which it has time to spare for and plays more
    // accurately. The only core for the Mega-CD, 32X and Pico ([`priority`]).
    CoreSpec {
        name: "picodrive",
        systems: &[
            System::MegaDrive,
            System::MegaCd,
            System::Sega32x,
            System::Pico,
            System::MasterSystem,
            System::GameGear,
            System::Sg1000,
        ],
    },
    // PICO-8, by FAKE-08. retro8, the other reimplementation with a libretro core, ran two of
    // the eight carts tried as they should be and isn't registered (docs/validation.md).
    CoreSpec {
        name: "fake08",
        systems: &[System::Pico8],
    },
    // TIC-80's own core.
    CoreSpec {
        name: "tic80",
        systems: &[System::Tic80],
    },
    // WASM-4's own native runtime, with wasm3.
    CoreSpec {
        name: "wasm4",
        systems: &[System::Wasm4],
    },
    // The Arduboy, by Ardens (MIT), which plays `.arduboy` packages and FX games too; Arduous
    // (GPL-3.0) plays `.hex` alone and isn't registered (docs/validation.md).
    CoreSpec {
        name: "ardens",
        systems: &[System::Arduboy],
    },
];
/// Its description's priority: DSlot plays a system in the installed emulator with the highest,
/// and so does the player without `--core` ([`System::default_core`]). 100; PicoDrive 90, below
/// gearsystem's for the 8-bit systems; blastem 80, below PicoDrive's for the Mega Drive: on the
/// RG DS+ blastem's Sonic takes 9.7 ms a frame and now and then more than 16.7, PicoDrive's 5.5
/// (docs/validation.md).
pub fn priority(core: &str) -> i64 {
    match core {
        "picodrive" => 90,
        "blastem" => 80,
        _ => 100,
    }
}
/// Core options whose default on the RG DS+ isn't the core's own, by core: (key, value). Each is
/// measured on the device (docs/validation.md); a value the core doesn't offer is ignored.
pub const HANDHELD_DEFAULTS: &[(&str, &[(&str, &str)])] = &[
    (
        "ppsspp",
        &[
            // nibcase's context is OpenGL ES; there is no Vulkan to try first.
            ("ppsspp_backend", "opengl"),
            // The 32 MB PSP-1000, which every UMD game runs on: a state is half the size (the
            // core's states hold the PSP's memory whole; over 64 MiB they aren't kept).
            ("ppsspp_psp_model", "psp_1000"),
        ],
    ),
    // A TIC-80 cart that uses the mouse gets the stick as one (R2 and L2 its buttons, L to
    // slow it): the core's own default is a real mouse, which a handheld hasn't.
    ("tic80", &[("tic80_pointer_device", "left_analog")]),
    // WASM-4's sound through the frames (libretro's batch of samples). The core's default is
    // libretro's audio callback, which nibcase doesn't offer a core: it played silent.
    ("wasm4", &[("wasm4_audio_type", "normal")]),
];

/// Core options never shown, in the player's menu or DSlot's, by core: keys, or the start of
/// keys ending in `*`. PPSSPP's networking (a MAC address and a server's address digit by digit,
/// for ad hoc play nibcase has no way to set up), its backend (nibcase's context is OpenGL ES
/// only) and its cheats (RetroAchievements refuses a game played with them). WASM-4's Audio
/// type, whose other choice (libretro's audio callback) is silence here.
pub const HIDDEN_OPTIONS: &[(&str, &[&str])] = &[
    (
        "ppsspp",
        &[
            "ppsspp_backend",
            "ppsspp_cheats",
            "ppsspp_change_mac_address*",
            "ppsspp_pro_ad_hoc_server_address*",
            "ppsspp_change_pro_ad_hoc_server_address",
            "ppsspp_enable_builtin_pro_ad_hoc_server",
            "ppsspp_enable_wlan",
            "ppsspp_wlan_channel",
            "ppsspp_enable_upnp",
            "ppsspp_upnp_use_original_port",
            "ppsspp_port_offset",
            "ppsspp_forced_first_connect",
            "ppsspp_minimum_timeout",
        ],
    ),
    ("wasm4", &["wasm4_audio_type"]),
];

/// Whether a core's option is never shown ([`HIDDEN_OPTIONS`]).
pub fn hidden_option(core: &str, key: &str) -> bool {
    HIDDEN_OPTIONS
        .iter()
        .filter(|(c, _)| *c == core)
        .flat_map(|(_, keys)| keys.iter())
        .any(|k| match k.strip_suffix('*') {
            Some(start) => key.starts_with(start),
            None => key == *k,
        })
}

/// Environment a core's process needs, by core: (variable, words added to it). Set before the
/// first GL context (SDL's renderer's, or the core's own), when Mesa reads it.
///
/// PPSSPP copies framebuffers into one another for its effects with glCopyImageSubData where the
/// driver offers it (EXT/OES_copy_image, on OpenGL ES 3.1); Panfrost does that copy on the CPU,
/// waiting for the GPU first, which made a Ridge Racer 2 race 19.6 ms a frame. Without the
/// extension the core blits, on the GPU: 12.7 ms, the picture the same (docs/validation.md).
pub const CORE_ENV: &[(&str, &[(&str, &str)])] = &[(
    "ppsspp",
    &[
        (
            "MESA_EXTENSION_OVERRIDE",
            "-GL_EXT_copy_image -GL_OES_copy_image",
        ),
        ("MESA_NO_ERROR", "1"),
    ],
)];

/// [`CORE_ENV`] for the core at `path` set in this process, added to what is there (`MESA_EXTENSION_OVERRIDE`
/// appends words; scalar toggles respect an explicit caller override). Call it while the process
/// has one thread, before any GL context.
pub fn apply_core_env(path: &Path) {
    let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
        return;
    };
    let core = stem.strip_suffix("_libretro").unwrap_or(stem);
    for (key, words) in CORE_ENV
        .iter()
        .filter(|(c, _)| *c == core)
        .flat_map(|(_, env)| env.iter())
    {
        let value = match std::env::var(key) {
            Ok(old) if !old.trim().is_empty() && *key == "MESA_EXTENSION_OVERRIDE" => {
                format!("{old} {words}")
            }
            Ok(old) if !old.trim().is_empty() => continue,
            _ => (*words).to_owned(),
        };
        std::env::set_var(key, value);
    }
}

/// The RG DS+'s default for a core's option, where it isn't the core's.
pub fn handheld_default(core: &str, key: &str) -> Option<&'static str> {
    HANDHELD_DEFAULTS
        .iter()
        .find(|(c, _)| *c == core)
        .and_then(|(_, options)| options.iter().find(|(k, _)| *k == key))
        .map(|(_, v)| *v)
}
impl System {
    pub const ALL: [Self; 23] = [
        Self::Snes,
        Self::Nes,
        Self::MegaDrive,
        Self::GameGear,
        Self::Lynx,
        Self::GameAndWatch,
        Self::MasterSystem,
        Self::PcEngine,
        Self::PcEngineCd,
        Self::NeoGeoPocket,
        Self::WonderSwan,
        Self::DiskSystem,
        Self::Sg1000,
        Self::PlayStation,
        Self::Psp,
        Self::Arcade,
        Self::MegaCd,
        Self::Sega32x,
        Self::Pico,
        Self::Pico8,
        Self::Tic80,
        Self::Wasm4,
        Self::Arduboy,
    ];
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.id() == id)
    }
    /// Its folder under `Roms/` and `Saves/`, as the stock OS names them.
    pub fn id(self) -> &'static str {
        match self {
            Self::Snes => "SFC",
            Self::Nes => "FC",
            Self::MegaDrive => "MD",
            Self::GameGear => "GG",
            Self::Lynx => "LYNX",
            Self::GameAndWatch => "GW",
            Self::MasterSystem => "SMS",
            Self::PcEngine => "PCE",
            Self::PcEngineCd => "PCECD",
            Self::NeoGeoPocket => "NGP",
            Self::WonderSwan => "WS",
            Self::DiskSystem => "FDS",
            Self::Sg1000 => "SG1000",
            Self::PlayStation => "PS",
            Self::Psp => "PSP",
            Self::Arcade => "ARCADE",
            Self::MegaCd => "SEGACD",
            Self::Sega32x => "32X",
            Self::Pico => "PICO",
            Self::Pico8 => "PICO8",
            Self::Tic80 => "TIC80",
            Self::Wasm4 => "WASM4",
            Self::Arduboy => "ARDUBOY",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Snes => "SNES",
            Self::Nes => "NES",
            Self::MegaDrive => "Mega Drive",
            Self::GameGear => "Game Gear",
            Self::Lynx => "Lynx",
            Self::GameAndWatch => "Game & Watch",
            Self::MasterSystem => "Master System",
            Self::PcEngine => "PC Engine",
            Self::PcEngineCd => "PC Engine CD",
            Self::NeoGeoPocket => "Neo Geo Pocket",
            Self::WonderSwan => "WonderSwan",
            Self::DiskSystem => "Disk System",
            Self::Sg1000 => "SG-1000",
            Self::PlayStation => "PlayStation",
            Self::Psp => "PSP",
            Self::Arcade => "Arcade",
            Self::MegaCd => "Mega-CD",
            Self::Sega32x => "32X",
            Self::Pico => "Pico",
            Self::Pico8 => "PICO-8",
            Self::Tic80 => "TIC-80",
            Self::Wasm4 => "WASM-4",
            Self::Arduboy => "Arduboy",
        }
    }
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Snes => &["sfc", "smc"],
            Self::Nes => &["nes", "unf", "unif"],
            Self::MegaDrive => &["md", "gen", "bin", "smd"],
            Self::GameGear => &["gg"],
            Self::Lynx => &["lnx"],
            Self::GameAndWatch => &["mgw"],
            Self::MasterSystem => &["sms"],
            Self::PcEngine => &["pce"],
            // A disc's tracks are listed in its .cue; a .chd holds them all.
            Self::PcEngineCd => &["cue", "chd"],
            Self::NeoGeoPocket => &["ngp", "ngc"],
            Self::WonderSwan => &["ws", "wsc"],
            Self::DiskSystem => &["fds"],
            Self::Sg1000 => &["sg"],
            // An .m3u lists a game's discs; .cue lists a disc's tracks (the .bin files).
            Self::PlayStation => &["m3u", "chd", "cue", "pbp"],
            // A UMD (plain, CSO-compressed or a DVD CHD), or a PSN download's EBOOT.PBP.
            Self::Psp => &["iso", "cso", "chd", "pbp"],
            // A set is its archive: nothing inside it is a game of its own ([`System::sets`]).
            Self::Arcade => &[],
            // .chd and .cue are the other disc systems' too: the folder decides.
            Self::MegaCd => &["m3u", "chd", "cue", "iso"],
            Self::Sega32x => &["32x"],
            // A Pico cart is a Mega Drive dump: its folder decides.
            Self::Pico => &["md", "bin"],
            // And `.p8.png`, which only its two extensions together name ([`is_p8_png`]): a
            // `.png` alone is a picture.
            Self::Pico8 => &["p8"],
            Self::Tic80 => &["tic"],
            Self::Wasm4 => &["wasm"],
            Self::Arduboy => &["hex", "arduboy"],
        }
    }
    /// The core that plays it by default: of those that play it, the one with the highest
    /// [`priority`], as in DSlot; the first listed of equals.
    pub fn default_core(self) -> &'static str {
        CORES
            .iter()
            .filter(|c| c.systems.contains(&self))
            .rev()
            .max_by_key(|c| priority(c.name))
            .map(|c| c.name)
            .expect("every system has a core")
    }
    /// Whether its games say something about themselves that sets a core option
    /// ([`rom_defaults`]): only these are read before loading.
    pub fn has_rom_defaults(self) -> bool {
        self == Self::WonderSwan
    }
    /// BIOS files it plays better with but doesn't need (the core has its own), any one of them
    /// in `BIOS/`: the PlayStation's, as libretro's PCSX ReARMed page lists them.
    pub fn optional_bios(self) -> &'static [&'static str] {
        match self {
            Self::PlayStation => &[
                "scph5501.bin",
                "scph1001.bin",
                "scph7001.bin",
                "scph101.bin",
                "PSXONPSP660.bin",
            ],
            _ => &[],
        }
    }
    /// Whether its games are sets: archives (`.zip`, `.7z`) the core reads whole, named by the
    /// set, so known by their folder alone.
    pub fn sets(self) -> bool {
        self == Self::Arcade
    }
    /// The list naming its sets for DSlot (`[games]`: set, title, model, year, maker), where its
    /// core's package installs one.
    pub fn games_list(self) -> Option<&'static str> {
        match self {
            Self::Arcade => Some("/usr/share/libretro-fbneo/arcade.tsv"),
            _ => None,
        }
    }
    /// Whether its games are discs (never zipped, often several files).
    pub fn discs(self) -> bool {
        matches!(
            self,
            Self::PcEngineCd | Self::PlayStation | Self::Psp | Self::MegaCd
        )
    }
    /// Whether its games earn RetroAchievements in nibcase: DSlot passes the sign-in to a core
    /// only for the systems its description declares (`[achievements]`), and these are the ones
    /// played on the RG DS+ to the set's placard (docs/validation.md). The others are left out
    /// until they are: the memory and hashing are rcheevos' for every system, but a system no
    /// game was checked on isn't declared.
    pub fn achievements(self) -> bool {
        matches!(
            self,
            Self::Snes
                | Self::Nes
                | Self::MegaDrive
                | Self::GameGear
                | Self::Lynx
                | Self::PlayStation
                | Self::Psp
        )
    }
    /// The BIOS file it needs in `BIOS/`, if any.
    pub fn bios(self) -> Option<&'static str> {
        match self {
            Self::Lynx => Some("lynxboot.img"),
            Self::PcEngineCd => Some("syscard3.pce"),
            Self::DiskSystem => Some("disksys.rom"),
            _ => None,
        }
    }
    /// The BIOS files it can't start without, one of which must be in `BIOS/`: the Mega-CD's,
    /// one a region, as PicoDrive's libretro page names them (US, Europe, Japan).
    pub fn bios_one_of(self) -> &'static [&'static str] {
        match self {
            Self::MegaCd => &["bios_CD_U.bin", "bios_CD_E.bin", "bios_CD_J.bin"],
            _ => &[],
        }
    }
    pub fn takes(self, path: &Path) -> bool {
        if is_p8_png(path) {
            return self == Self::Pico8;
        }
        path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            // Discs aren't played from inside a zip; nor is an Arduboy `.hex`, which Ardens
            // knows by the name it is given (`.hex.zip` is no type of its).
            (e.eq_ignore_ascii_case("zip") && !self.discs() && self != Self::Arduboy)
                || (e.eq_ignore_ascii_case("7z") && self.sets())
                || self.extensions().iter().any(|x| e.eq_ignore_ascii_case(x))
        })
    }
    pub fn from_rom(path: &Path) -> Option<Self> {
        if let Some(system) = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|p| p.to_str())
            .and_then(Self::from_id)
        {
            return Some(system);
        }
        let inner = if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
        {
            Path::new(path.file_stem()?).to_owned()
        } else {
            path.to_owned()
        };
        if is_p8_png(&inner) {
            return Some(Self::Pico8);
        }
        let ext = inner.extension()?.to_str()?;
        Self::ALL
            .into_iter()
            .find(|s| s.extensions().iter().any(|e| ext.eq_ignore_ascii_case(e)))
    }
    pub fn from_core(path: &Path) -> Option<Self> {
        Self::of_core(path).first().copied()
    }
    /// The systems the core at `path` plays, by its file name; none for a core nibcase doesn't
    /// register.
    pub fn of_core(path: &Path) -> &'static [System] {
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            return &[];
        };
        CORES
            .iter()
            .find(|c| stem == format!("{}_libretro", c.name))
            .map_or(&[], |c| c.systems)
    }
}
/// Whether `path` is a PICO-8 cart saved as a picture, `<name>.p8.png`: the cartridge's label as
/// a PNG, with the game in the low bits of its pixels. Its extension alone says `png`, so both
/// are asked for; any case.
pub fn is_p8_png(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.len() > 7 && n.to_ascii_lowercase().ends_with(".p8.png"))
}

/// A game's name, as its saves folder, settings and DSlot know it: its file's without the
/// extension; without the game's own extension under a zip's (`Moon Bay.sfc.zip` is `Moon Bay`);
/// and without both of a PICO-8 picture cart's (`Moon Bay.p8.png` is `Moon Bay`, as
/// `Moon Bay.p8` is).
pub fn game_name(path: &Path) -> String {
    let mut name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let zipped = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if is_p8_png(path) {
        name.truncate(name.len() - ".p8".len());
    } else if zipped {
        if is_p8_png(Path::new(&name)) {
            name.truncate(name.len() - ".p8.png".len());
        } else if let Some((base, ext)) = name.rsplit_once('.') {
            if System::ALL
                .into_iter()
                .any(|s| s.extensions().iter().any(|e| ext.eq_ignore_ascii_case(e)))
            {
                name = base.to_owned();
            }
        }
    }
    name
}

/// Core option defaults a game's own bytes call for, as (key, value), below anything the player
/// set. A WonderSwan game says in its footer whether it is played holding the console upright:
/// bit 0 of the byte 4 from the end (WSdev wiki, "ROM header"). Upright games are shown upright,
/// filling more of the panel; the others across.
pub fn rom_defaults(system: System, rom: &[u8]) -> Vec<(&'static str, &'static str)> {
    match system {
        System::WonderSwan if rom.len() >= 16 => {
            let upright = rom[rom.len() - 4] & 1 != 0;
            vec![(
                "wswan_rotate_display",
                if upright { "portrait" } else { "landscape" },
            )]
        }
        _ => Vec::new(),
    }
}

/// The player starts NES with raw pixels, so integer scaling retains the cartridge's
/// raster and does not turn a 256-pixel frame into a 602-pixel composite-filter image.
/// The descriptor and in-game defaults must agree; users can still select the filter.
pub fn option_default<'a>(id: &str, option: &'a crate::OptionDef) -> &'a str {
    if id == "nibcase-nestopia"
        && option.key == "nestopia_blargg_ntsc_filter"
        && option.values.iter().any(|v| v.0 == "disabled")
    {
        "disabled"
    } else {
        &option.default
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_nes_default_keeps_declared_choices() {
        let mut option = crate::OptionDef {
            key: "nestopia_blargg_ntsc_filter".into(),
            label: "Filter".into(),
            info: String::new(),
            category: String::new(),
            values: vec![
                ("disabled".into(), "Disabled".into()),
                ("composite".into(), "Composite".into()),
            ],
            default: "composite".into(),
            visible: true,
        };
        assert_eq!(option_default("nibcase-nestopia", &option), "disabled");
        assert_eq!(option_default("nibcase-other", &option), "composite");
        option.values.remove(0);
        assert_eq!(option_default("nibcase-nestopia", &option), "composite");
    }
    #[test]
    fn new_cartridge_systems() {
        for (system, names) in [
            (
                System::MegaDrive,
                vec![
                    "Coast.MD",
                    "Coast.gen.zip",
                    "/Roms/MD/Coast.zip",
                    "Coast.smd",
                ],
            ),
            (
                System::GameGear,
                vec!["Coast.GG", "Coast.gg.zip", "/Roms/GG/Coast.zip"],
            ),
            (
                System::Lynx,
                vec!["Coast.LNX", "Coast.lnx.zip", "/Roms/LYNX/Coast.zip"],
            ),
            (
                System::GameAndWatch,
                vec!["Parachute.mgw", "Parachute.MGW", "/Roms/GW/Parachute.zip"],
            ),
            (
                System::MasterSystem,
                vec!["Coast.sms", "Coast.sms.zip", "/Roms/SMS/Coast.zip"],
            ),
            (
                System::PcEngine,
                vec!["Coast.pce", "Coast.PCE.zip", "/Roms/PCE/Coast.zip"],
            ),
            (
                System::PcEngineCd,
                vec!["Coast.cue", "Coast.chd", "/Roms/PCECD/Coast.chd"],
            ),
            (
                System::NeoGeoPocket,
                vec!["Coast.ngp", "Coast.ngc", "/Roms/NGP/Coast.zip"],
            ),
            (
                System::WonderSwan,
                vec!["Coast.ws", "Coast.wsc.zip", "/Roms/WS/Coast.zip"],
            ),
            (System::DiskSystem, vec!["Coast.fds", "/Roms/FDS/Coast.zip"]),
            (System::Sg1000, vec!["Coast.sg", "/Roms/SG1000/Coast.zip"]),
            (
                System::PlayStation,
                // .chd and .cue are PC Engine CD's too: the folder decides.
                vec![
                    "Coast.m3u",
                    "/Roms/PS/Coast.chd",
                    "Coast.pbp",
                    "/Roms/PS/Coast (Disc 1).cue",
                ],
            ),
        ] {
            assert_eq!(System::from_id(system.id()), Some(system));
            for name in names {
                assert_eq!(System::from_rom(Path::new(name)), Some(system));
            }
            let core = format!("{}_libretro.so", system.default_core());
            assert!(System::of_core(Path::new(&core)).contains(&system));
        }
    }
    #[test]
    fn wonderswan_games_say_which_way_up() {
        let mut rom = vec![0u8; 1024];
        assert_eq!(
            rom_defaults(System::WonderSwan, &rom),
            [("wswan_rotate_display", "landscape")]
        );
        rom[1020] = 0x05;
        assert_eq!(
            rom_defaults(System::WonderSwan, &rom),
            [("wswan_rotate_display", "portrait")]
        );
        assert!(rom_defaults(System::WonderSwan, &[1; 8]).is_empty());
        assert!(rom_defaults(System::Snes, &rom).is_empty());
    }
    #[test]
    fn one_core_plays_several_systems_and_bios_is_named() {
        let gearsystem = Path::new("/usr/lib/libretro/gearsystem_libretro.so");
        assert_eq!(System::from_core(gearsystem), Some(System::GameGear));
        assert_eq!(
            System::of_core(gearsystem),
            [System::GameGear, System::MasterSystem, System::Sg1000]
        );
        assert_eq!(System::DiskSystem.default_core(), "nestopia");
        assert_eq!(System::PcEngineCd.default_core(), "mednafen_pce_fast");
        assert_eq!(System::DiskSystem.bios(), Some("disksys.rom"));
        assert_eq!(System::PcEngineCd.bios(), Some("syscard3.pce"));
        assert_eq!(System::PcEngine.bios(), None);
        assert!(System::of_core(Path::new("other_libretro.so")).is_empty());
        assert!(!System::PcEngineCd.takes(Path::new("Coast.zip")));
        assert!(System::PcEngine.takes(Path::new("Coast.zip")));
    }
    /// The systems whose games were played on the DS+ to their set's placard; the rest wait
    /// for a game with a set (docs/retroachievements.md).
    #[test]
    fn achievements_only_where_a_game_was_checked() {
        let earning: Vec<&str> = System::ALL
            .into_iter()
            .filter(|s| s.achievements())
            .map(System::id)
            .collect();
        assert_eq!(earning, ["SFC", "FC", "MD", "GG", "LYNX", "PS", "PSP"]);
    }
    /// A PICO-8 cart is a `.p8`, or a picture named `.p8.png`: a `.png` alone is never a game.
    #[test]
    fn pico8_carts_and_their_names() {
        for name in [
            "Coast.p8",
            "Coast.P8",
            "Coast.p8.png",
            "Coast.P8.PNG",
            "Coast.p8.zip",
            "Coast.p8.png.zip",
            "/Roms/PICO8/Coast.p8.png",
            "/Roms/PICO8/Coast.zip",
        ] {
            assert_eq!(
                System::from_rom(Path::new(name)),
                Some(System::Pico8),
                "{name}"
            );
            assert!(System::Pico8.takes(Path::new(name)), "{name}");
            assert_eq!(game_name(Path::new(name)), "Coast", "{name}");
        }
        assert_eq!(System::from_id("PICO8"), Some(System::Pico8));
        // Sega's Pico keeps its folder, and a picture is no game anywhere.
        assert_eq!(System::from_id("PICO"), Some(System::Pico));
        assert_eq!(System::from_rom(Path::new("Coast.png")), None);
        assert_eq!(System::from_rom(Path::new(".p8.png")), None);
        for picture in ["Coast.png", "/Roms/PICO8/Imgs/Coast.png", ".p8.png"] {
            assert!(!System::Pico8.takes(Path::new(picture)), "{picture}");
        }
        assert!(!System::Nes.takes(Path::new("Coast.p8.png")));
        assert_eq!(game_name(Path::new("Coast.v2.p8.png")), "Coast.v2");
        assert_eq!(game_name(Path::new("Moon Bay.sfc.zip")), "Moon Bay");
        assert_eq!(game_name(Path::new("Moon Bay.zip")), "Moon Bay");
        assert_eq!(System::Pico8.default_core(), "fake08");
        assert_eq!(
            System::of_core(Path::new("fake08_libretro.so")),
            [System::Pico8]
        );
        assert!(!System::Pico8.achievements() && System::Pico8.bios().is_none());
    }
    /// TIC-80: `.tic` carts, zipped or not; the stick is the mouse of carts that use one.
    #[test]
    fn tic80_carts() {
        for name in [
            "Quest.tic",
            "Quest.TIC",
            "Quest.tic.zip",
            "/Roms/TIC80/Quest.tic",
        ] {
            assert_eq!(
                System::from_rom(Path::new(name)),
                Some(System::Tic80),
                "{name}"
            );
        }
        for name in ["Quest.p8", "Quest.png"] {
            assert_ne!(
                System::from_rom(Path::new(name)),
                Some(System::Tic80),
                "{name}"
            );
        }
        assert_eq!(System::from_id("TIC80"), Some(System::Tic80));
        assert_eq!(System::Tic80.default_core(), "tic80");
        assert_eq!(
            System::of_core(Path::new("tic80_libretro.so")),
            [System::Tic80]
        );
        assert!(!System::Tic80.achievements() && System::Tic80.bios().is_none());
        assert_eq!(
            handheld_default("tic80", "tic80_pointer_device"),
            Some("left_analog")
        );
    }
    /// WASM-4: `.wasm` carts, zipped or not; sound through the frames, the only way nibcase
    /// takes it.
    #[test]
    fn wasm4_carts() {
        for name in [
            "Antcopter.wasm",
            "Antcopter.WASM",
            "Antcopter.wasm.zip",
            "/Roms/WASM4/2048.wasm",
        ] {
            assert_eq!(
                System::from_rom(Path::new(name)),
                Some(System::Wasm4),
                "{name}"
            );
        }
        for name in ["Antcopter.tic", "Antcopter.wat"] {
            assert_ne!(
                System::from_rom(Path::new(name)),
                Some(System::Wasm4),
                "{name}"
            );
        }
        assert_eq!(System::from_id("WASM4"), Some(System::Wasm4));
        assert_eq!(System::Wasm4.default_core(), "wasm4");
        assert_eq!(
            System::of_core(Path::new("wasm4_libretro.so")),
            [System::Wasm4]
        );
        assert!(!System::Wasm4.achievements() && System::Wasm4.bios().is_none());
        assert_eq!(
            handheld_default("wasm4", "wasm4_audio_type"),
            Some("normal")
        );
        assert!(hidden_option("wasm4", "wasm4_audio_type"));
        assert!(!hidden_option("wasm4", "wasm4_touchscreen_hold_frames"));
    }
    /// The Arduboy: `.hex` programs and `.arduboy` packages; no zips (the core refuses them).
    #[test]
    fn arduboy_games() {
        for name in [
            "ArduChess.hex",
            "ArduChess.HEX",
            "Dazzle Dash.arduboy",
            "/Roms/ARDUBOY/ArduGolf.arduboy",
        ] {
            assert_eq!(
                System::from_rom(Path::new(name)),
                Some(System::Arduboy),
                "{name}"
            );
        }
        for name in ["ArduChess.bin", "ArduChess.elf"] {
            assert_ne!(
                System::from_rom(Path::new(name)),
                Some(System::Arduboy),
                "{name}"
            );
        }
        assert_eq!(System::from_id("ARDUBOY"), Some(System::Arduboy));
        assert_eq!(System::Arduboy.default_core(), "ardens");
        assert_eq!(
            System::of_core(Path::new("ardens_libretro.so")),
            [System::Arduboy]
        );
        assert!(!System::Arduboy.takes(Path::new("/Roms/ARDUBOY/ArduChess.zip")));
        assert!(!System::Arduboy.takes(Path::new("/Roms/ARDUBOY/ArduChess.hex.zip")));
        assert!(System::Arduboy.takes(Path::new("/Roms/ARDUBOY/ArduChess.hex")));
        assert!(!System::Arduboy.achievements() && System::Arduboy.bios().is_none());
    }
    #[test]
    fn a_cores_environment_is_added_to() {
        std::env::remove_var("MESA_EXTENSION_OVERRIDE");
        apply_core_env(Path::new("/usr/lib/libretro/snes9x_libretro.so"));
        assert!(std::env::var("MESA_EXTENSION_OVERRIDE").is_err());
        std::env::set_var("MESA_EXTENSION_OVERRIDE", "-GL_KHR_debug");
        apply_core_env(Path::new("/usr/lib/libretro/ppsspp_libretro.so"));
        assert_eq!(
            std::env::var("MESA_EXTENSION_OVERRIDE").unwrap(),
            "-GL_KHR_debug -GL_EXT_copy_image -GL_OES_copy_image"
        );
        std::env::remove_var("MESA_EXTENSION_OVERRIDE");
    }
    #[test]
    fn handheld_defaults_and_hidden_options() {
        assert_eq!(handheld_default("ppsspp", "ppsspp_backend"), Some("opengl"));
        assert_eq!(handheld_default("ppsspp", "ppsspp_frameskip"), None);
        assert_eq!(handheld_default("snes9x", "ppsspp_backend"), None);
        assert!(hidden_option("ppsspp", "ppsspp_change_mac_address07"));
        assert!(hidden_option("ppsspp", "ppsspp_cheats"));
        assert!(!hidden_option("ppsspp", "ppsspp_internal_resolution"));
        assert!(!hidden_option("snes9x", "ppsspp_cheats"));
    }
    #[test]
    fn inference_and_cartridge_scope() {
        for name in ["game.NES", "game.nes.zip", "game.UNIF", "/Roms/FC/game.zip"] {
            assert_eq!(System::from_rom(Path::new(name)), Some(System::Nes));
        }
        assert_eq!(
            System::from_rom(Path::new("game.smc.zip")),
            Some(System::Snes)
        );
        assert_eq!(
            System::from_core(Path::new("/usr/lib/libretro/nestopia_libretro.so")),
            Some(System::Nes)
        );
        assert!(!System::Nes.takes(Path::new("disk.fds")));
        // A UMD is the PSP's by its extension; a PSN download's EBOOT.PBP by its folder (DSlot
        // passes --system PSP for one in a folder of its own).
        assert_eq!(System::from_rom(Path::new("Game.iso")), Some(System::Psp));
        assert_eq!(System::from_rom(Path::new("Game.cso")), Some(System::Psp));
        assert_eq!(
            System::from_rom(Path::new("/Roms/PSP/Game.chd")),
            Some(System::Psp)
        );
        assert_eq!(System::Psp.default_core(), "ppsspp");
        assert!(System::Psp.discs() && !System::Psp.takes(Path::new("Game.zip")));
        assert!(!System::Nes.takes(Path::new("music.nsf")));
    }
    #[test]
    fn arcade_sets_by_their_folder() {
        for name in ["/Roms/ARCADE/mslug.zip", "/Roms/ARCADE/sf2.7z"] {
            assert_eq!(System::from_rom(Path::new(name)), Some(System::Arcade));
        }
        // Outside its folder a set says nothing of its board.
        assert_eq!(System::from_rom(Path::new("mslug.zip")), None);
        assert!(System::Arcade.takes(Path::new("sf2.7z")));
        assert!(!System::Nes.takes(Path::new("sf2.7z")));
        assert_eq!(System::Arcade.default_core(), "fbneo");
        assert_eq!(
            System::from_core(Path::new("/usr/lib/libretro/fbneo_libretro.so")),
            Some(System::Arcade)
        );
        assert!(System::Arcade.games_list().is_some() && System::Snes.games_list().is_none());
    }
    #[test]
    fn picodrive_plays_the_mega_drive_and_is_second_for_the_8_bit_systems() {
        let picodrive = Path::new("/usr/lib/libretro/picodrive_libretro.so");
        assert_eq!(System::from_core(picodrive), Some(System::MegaDrive));
        for system in [System::MegaCd, System::Sega32x, System::Pico] {
            assert_eq!(system.default_core(), "picodrive");
            assert!(System::of_core(picodrive).contains(&system));
        }
        // The Mega Drive's default; gearsystem stays the 8-bit systems'.
        assert_eq!(System::MegaDrive.default_core(), "picodrive");
        assert!(System::of_core(Path::new("blastem_libretro.so")).contains(&System::MegaDrive));
        for system in [System::MasterSystem, System::GameGear, System::Sg1000] {
            assert_eq!(system.default_core(), "gearsystem");
        }
        for (name, system) in [
            ("Coast.32x", System::Sega32x),
            ("/Roms/32X/Coast.zip", System::Sega32x),
            ("/Roms/SEGACD/Coast.chd", System::MegaCd),
            ("/Roms/SEGACD/Coast (Disc 1).cue", System::MegaCd),
            ("/Roms/PICO/Coast.md", System::Pico),
            // Outside its folder a Pico cart is a Mega Drive cart.
            ("Coast.md", System::MegaDrive),
        ] {
            assert_eq!(System::from_rom(Path::new(name)), Some(system), "{name}");
        }
        assert!(System::MegaCd.discs() && !System::MegaCd.takes(Path::new("Coast.zip")));
        assert!(System::Sega32x.takes(Path::new("Coast.zip")));
        assert_eq!(System::MegaCd.bios_one_of().len(), 3);
        assert!(System::MegaDrive.bios_one_of().is_empty());
    }
}
