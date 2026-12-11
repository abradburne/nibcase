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
    /// Nintendo's Virtual Boy: `.vb` or `.vboy` carts. Its folder is `VB`. Two red-on-black
    /// screens, one an eye: the core's left eye is shown, flat. Its pad has two D-pads: the
    /// second is the DS+'s stick (`layout::STICKS` in the player).
    VirtualBoy,
    /// Nintendo's Pokémon Mini: `.min` carts. Its folder is `POKE`. The BIOS is the player's
    /// own and optional (`bios.min`; the core has a free replacement).
    PokemonMini,
    /// Watara's Supervision: `.sv` carts, and `.bin` in its folder, `SUPERVISION` (a bare `.bin`
    /// is a Mega Drive cart).
    Supervision,
    /// Atari 2600 (VCS): `.a26` carts, or `.bin` in its folder, `A2600`. No BIOS.
    Atari2600,
    /// Atari 7800 ProSystem: `.a78` carts (with their header), or `.bin` in its folder, `A7800`.
    /// The BIOS is the player's own and not needed (the core starts a cart without it).
    Atari7800,
    /// Coleco's ColecoVision: carts as `.col`, `.rom` or `.bin` (the last two known by their
    /// folder, `COLECO`). The player's `colecovision.rom` in `BIOS/`.
    ColecoVision,
    /// Mattel's Intellivision: carts as `.int`, `.bin` or `.rom` (the last two known by their
    /// folder, `INTV`). The player's `exec.bin` and `grom.bin` in `BIOS/`, both
    /// ([`System::bios_with`]).
    Intellivision,
    /// GCE's Vectrex: carts as `.vec`, `.gam` or `.bin` (the last known by its folder,
    /// `VECTREX`). No BIOS file: the core has the system ROM in it.
    Vectrex,
    /// NEC's PC Engine SuperGrafx: HuCards as `.sgx`, or `.pce` in its folder, `SGFX`. No BIOS.
    SuperGrafx,
    /// NEC's PC-FX: discs as `.chd`, `.cue` with its tracks, or an `.m3u` listing a game's
    /// discs. Its folder is `PCFX`. The player's `pcfx.rom` in `BIOS/`.
    PcFx,
    /// SNK's Neo Geo CD: discs as `.chd` or `.cue` with its tracks. Its folder is `NEOCD`. The
    /// BIOS is the player's own, of any of the three models, in `BIOS/neocd/`
    /// ([`System::bios_folder`]).
    NeoGeoCd,
    /// Sega's Dreamcast: discs as `.chd`, `.gdi` or `.cue` with their tracks, `.cdi`, or an
    /// `.m3u` listing a game's discs. Its folder is `DREAMCAST`. The BIOS is the player's own and
    /// optional (the core has its own, HLE). The core draws with the GPU (OpenGL ES 3).
    Dreamcast,
    /// Sega Saturn: discs as `.chd`, `.cue` with its tracks, or an `.m3u` listing a game's discs.
    /// Its folder is `SATURN`. The BIOS is the player's own: optional for Yabause, which has an
    /// emulated one, and needed by YabaSanshiro ([`System::optional_bios`], [`core_needs_bios`]).
    Saturn,
    /// Nintendo 64: carts as `.z64` (the console's byte order), `.n64` or `.v64` (two copiers'
    /// orders; the core tells them apart by the first four bytes). No BIOS. The core draws with
    /// the GPU (OpenGL ES 3).
    N64,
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
    CoreSpec {
        name: "mednafen_vb",
        systems: &[System::VirtualBoy],
    },
    CoreSpec {
        name: "pokemini",
        systems: &[System::PokemonMini],
    },
    CoreSpec {
        name: "potator",
        systems: &[System::Supervision],
    },
    CoreSpec {
        name: "stella",
        systems: &[System::Atari2600],
    },
    CoreSpec {
        name: "prosystem",
        systems: &[System::Atari7800],
    },
    CoreSpec {
        name: "gearcoleco",
        systems: &[System::ColecoVision],
    },
    CoreSpec {
        name: "freeintv",
        systems: &[System::Intellivision],
    },
    CoreSpec {
        name: "vecx",
        systems: &[System::Vectrex],
    },
    // The SuperGrafx alone: it plays ordinary PC Engine games too, but wasn't measured against
    // mednafen_pce_fast on the RG DS+, so it isn't the PC Engine's second choice.
    CoreSpec {
        name: "mednafen_supergrafx",
        systems: &[System::SuperGrafx],
    },
    CoreSpec {
        name: "mednafen_pcfx",
        systems: &[System::PcFx],
    },
    CoreSpec {
        name: "neocd",
        systems: &[System::NeoGeoCd],
    },
    CoreSpec {
        name: "flycast",
        systems: &[System::Dreamcast],
    },
    // The Saturn's candidates (docs/validation.md, "Saturn"): neither is measured on the RG DS+
    // yet, so the order is only which was looked at first. Yabause draws in software and needs
    // no BIOS; YabaSanshiro draws with the GPU (OpenGL ES 3) and has an SH-2 recompiler.
    CoreSpec {
        name: "yabause",
        systems: &[System::Saturn],
    },
    CoreSpec {
        name: "yabasanshiro",
        systems: &[System::Saturn],
    },
    CoreSpec {
        name: "mupen64plus_next",
        systems: &[System::N64],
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
    (
        "pokemini",
        // The core draws its 96 x 64 LCD enlarged itself, with the gaps between the LCD's dots
        // (its LCD Filter, Dot Matrix): at its own 4x, 384 x 256, the panel takes it twice
        // (768 x 512); at 5x, 480 x 320, twice is 960 x 640, ten panel pixels an LCD dot, the
        // most that fits. Not yet measured on the device (docs/validation.md).
        &[("pokemini_video_scale", "5x")],
    ),
    (
        "vecx",
        &[
            // The Vectrex's upright 33:41 screen at the panel's 768 rows: the vectors are
            // drawn at the size they are shown, one to one (the core's 824x1024 would be
            // scaled down). Not yet measured on the device (docs/validation.md).
            ("vecx_res_hw", "618x768"),
            // Software rendering, the player's choice or the core's when it gets no GPU
            // context: 660x820, just over the panel's rows, rather than 330x410 doubled.
            ("vecx_res_multi", "2"),
        ],
    ),
    (
        "neocd",
        // The core says its picture's shape is its pixels' (1:1 PAR) unless told otherwise, so
        // nibcase's Aspect would have nothing to choose between: with this the Console TV
        // shape is the 4:3 of the television, as the arcade Neo Geo's monitor. (The core's
        // loading speed-up, Skip CD Loading, is on as it comes; its CD Speed Hack, which
        // changes what the 68000 runs, stays off until it is measured on the device.)
        &[("neocd_aspect_ratio", "4:3 DAR")],
    ),
    (
        "flycast",
        // The memory card in the pad's first slot is the game's own, in its saves folder, as
        // every system's saves are. The core's default is one card for every game, kept in
        // its system folder.
        &[("reicast_per_content_vmus", "VMU A1")],
    ),
    (
        "mupen64plus_next",
        // Each of the N64 pad's buttons on a RetroPad button of its own, named (C-Up, C-Down,
        // C-Left, C-Right), which the N64 table in the player's layout.rs then places. The
        // core's own choice puts the C buttons on the right stick, which the DS+ doesn't have
        // (or on the face buttons while R2 is held). Not a speed setting: nothing here was
        // measured on the device.
        &[
            ("mupen64plus-alt-map", "True"),
            // The core's OpenGL ES builds default to blending without the shader, which draws
            // flat-filled triangles black. The shader's costs nothing measurable on the device
            // (docs/validation.md).
            ("mupen64plus-EnableLegacyBlending", "False"),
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
/// only) and its cheats (RetroAchievements refuses a game played with them). Beetle VB's VR
/// (video views nibcase doesn't offer the core) and its right analog stick as the second D-pad
/// (the DS+ has one stick, which nibcase makes that D-pad itself). PokeMini's controller rumble
/// level (nibcase doesn't offer a core libretro's rumble interface).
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
    ("mednafen_vb", &["vb_vr", "vb_right_analog_to_digital"]),
    ("pokemini", &["pokemini_rumble_lv"]),
    // Gearcoleco's ADAM computer (no ADAM tapes or disks are registered, and there is no
    // keyboard) and its spinners (read from a mouse nibcase doesn't have).
    ("gearcoleco", &["gearcoleco_adam_*", "gearcoleco_spinner*"]),
    // FreeIntv's keypad drawn beside the game and pressed with a pointer: it would be on the
    // top panel, which isn't the touch one, and halve the game's size.
    ("freeintv", &["freeintv_multiscreen_overlay"]),
    // Flycast's settings for Per-Pixel alpha sorting (which needs OpenGL ES 3.2; the RG DS+ has
    // 3.1, and the core takes the choice itself away), for the arcade boards it also plays (not
    // registered here), for light guns (one standard pad is plugged) and for the second to fourth
    // pads and their memory cards (there is one pad).
    (
        "flycast",
        &[
            "reicast_oit_abuffer_size",
            "reicast_oit_layers",
            "reicast_allow_service_buttons",
            "reicast_force_freeplay",
            "reicast_coin_limit",
            "reicast_network_output",
            "reicast_screen_rotation",
            "reicast_lightgun*",
            "reicast_show_lightgun_settings",
            "reicast_device_port2*",
            "reicast_device_port3*",
            "reicast_device_port4*",
            "reicast_vmu2*",
            "reicast_vmu3*",
            "reicast_vmu4*",
        ],
    ),
    (
        // Mupen64Plus-Next: the paks of pads two to four, which nibcase doesn't have (one
        // player), and its Threaded Renderer, which draws from a thread of the core's own:
        // nibcase's context is current on the thread that calls the core only, and the core
        // crashed with it on (docs/validation.md).
        "mupen64plus_next",
        &[
            "mupen64plus-pak2",
            "mupen64plus-pak3",
            "mupen64plus-pak4",
            "mupen64plus-ThreadedRenderer",
        ],
    ),
    // WASM-4's Audio type, whose other choice (libretro's audio callback) is silence here.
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
    pub const ALL: [Self; 37] = [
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
        Self::VirtualBoy,
        Self::PokemonMini,
        Self::Supervision,
        Self::Atari2600,
        Self::Atari7800,
        Self::ColecoVision,
        Self::Intellivision,
        Self::Vectrex,
        Self::SuperGrafx,
        Self::PcFx,
        Self::NeoGeoCd,
        Self::Dreamcast,
        Self::Saturn,
        Self::N64,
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
            Self::VirtualBoy => "VB",
            Self::PokemonMini => "POKE",
            Self::Supervision => "SUPERVISION",
            Self::Atari2600 => "A2600",
            Self::Atari7800 => "A7800",
            Self::ColecoVision => "COLECO",
            Self::Intellivision => "INTV",
            Self::Vectrex => "VECTREX",
            Self::SuperGrafx => "SGFX",
            Self::PcFx => "PCFX",
            Self::NeoGeoCd => "NEOCD",
            Self::Dreamcast => "DREAMCAST",
            Self::Saturn => "SATURN",
            Self::N64 => "N64",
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
            Self::VirtualBoy => "Virtual Boy",
            Self::PokemonMini => "Pokémon Mini",
            Self::Supervision => "Supervision",
            Self::Atari2600 => "Atari 2600",
            Self::Atari7800 => "Atari 7800",
            Self::ColecoVision => "ColecoVision",
            Self::Intellivision => "Intellivision",
            Self::Vectrex => "Vectrex",
            Self::SuperGrafx => "SuperGrafx",
            Self::PcFx => "PC-FX",
            Self::NeoGeoCd => "Neo Geo CD",
            Self::Dreamcast => "Dreamcast",
            Self::Saturn => "Saturn",
            Self::N64 => "Nintendo 64",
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
            Self::VirtualBoy => &["vb", "vboy"],
            Self::PokemonMini => &["min"],
            // A .bin is a Mega Drive cart elsewhere: its folder decides.
            Self::Supervision => &["sv", "bin"],
            // .bin is the Mega Drive's outside these folders: the folder decides.
            Self::Atari2600 => &["a26", "bin"],
            Self::Atari7800 => &["a78", "bin"],
            // .bin is the Mega Drive's outside these three folders, .rom the ColecoVision's.
            Self::ColecoVision => &["col", "rom", "bin"],
            Self::Intellivision => &["int", "bin", "rom"],
            Self::Vectrex => &["vec", "gam", "bin"],
            // A SuperGrafx HuCard is often dumped as .pce, the PC Engine's: its folder decides.
            Self::SuperGrafx => &["sgx", "pce"],
            // .chd and .cue are the other disc systems' too: the folder decides.
            Self::PcFx => &["m3u", "chd", "cue"],
            Self::NeoGeoCd => &["chd", "cue"],
            // A .gdi lists a GD-ROM's tracks as a .cue lists a CD's; a .cdi is a whole CD.
            Self::Dreamcast => &["m3u", "chd", "gdi", "cue", "cdi"],
            // .chd and .cue are the other disc systems' too: the folder decides.
            Self::Saturn => &["m3u", "chd", "cue"],
            Self::N64 => &["z64", "n64", "v64"],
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
    /// in `BIOS/`: the PlayStation's, as libretro's PCSX ReARMed page lists them, and the
    /// Pokémon Mini's, as its PokeMini page does.
    pub fn optional_bios(self) -> &'static [&'static str] {
        match self {
            Self::PlayStation => &[
                "scph5501.bin",
                "scph1001.bin",
                "scph7001.bin",
                "scph101.bin",
                "PSXONPSP660.bin",
            ],
            Self::PokemonMini => &["bios.min"],
            // As libretro's Flycast page names it; in `BIOS/dc/` or `BIOS/`
            // ([`System::bios_folder`]).
            Self::Dreamcast => &["dc_boot.bin"],
            // The Saturn's, as the Yabause and YabaSanshiro cores look for them, in this order
            // (libretro's pages name the first; the other two are Beetle Saturn's names for the
            // Japanese and the US / European BIOS).
            Self::Saturn => &["saturn_bios.bin", "sega_101.bin", "mpr-17933.bin"],
            _ => &[],
        }
    }
    /// The folder in the system folder where its core looks for its BIOS and keeps files of
    /// its own: Flycast's `dc/`, where it writes the console's flash memory as the games left
    /// it (`dc_nvmem.bin`) beside the `dc_boot.bin` it reads. The player's `BIOS/` is never
    /// written to, so such a system gets a system folder of nibcase's, with the player's BIOS
    /// linked into this folder of it.
    /// Also the folder under the system folder its core looks for its BIOS in, where it isn't the
    /// system folder itself: NeoCD reads every `.rom`, `.bin` and `.zip` in `neocd/`, knows a
    /// BIOS by its contents whatever its name, and keeps its memory card there too.
    pub fn bios_folder(self) -> Option<&'static str> {
        match self {
            Self::Dreamcast => Some("dc"),
            Self::NeoGeoCd => Some("neocd"),
            _ => None,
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
    /// How many ports its core must be told about before it wires the first pad, where it
    /// waits to be: the Dreamcast's four (Flycast plugs the first pad's memory card, where
    /// games save, and its rumble pack only then). One pad, in the first; the others empty.
    pub fn ports_to_name(self) -> Option<u32> {
        match self {
            Self::Dreamcast => Some(4),
            _ => None,
        }
    }
    /// Whether its games are discs (never zipped, often several files).
    pub fn discs(self) -> bool {
        matches!(
            self,
            Self::PcEngineCd
                | Self::PlayStation
                | Self::Psp
                | Self::MegaCd
                | Self::PcFx
                | Self::NeoGeoCd
                | Self::Dreamcast
                | Self::Saturn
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
            Self::ColecoVision => Some("colecovision.rom"),
            // The Executive ROM; its Graphics ROM is needed too ([`System::bios_with`]).
            Self::Intellivision => Some("exec.bin"),
            Self::PcFx => Some("pcfx.rom"),
            _ => None,
        }
    }
    /// The BIOS files it needs in `BIOS/` beside [`System::bios`]'s, every one of them, in the
    /// same folder: the Intellivision's Graphics ROM beside its Executive ROM (FreeIntv's
    /// names).
    pub fn bios_with(self) -> &'static [&'static str] {
        match self {
            Self::Intellivision => &["grom.bin"],
            _ => &[],
        }
    }
    /// The BIOS files it can't start without, one of which must be in `BIOS/`: the Mega-CD's,
    /// one a region, as PicoDrive's libretro page names them (US, Europe, Japan); the Neo Geo
    /// CD's, one a model (CDZ, front loader, top loader, then the names MAME gives the same
    /// three), as NeoCD's README names them, in `BIOS/neocd/` ([`System::bios_folder`]). The
    /// Universe BIOS isn't listed: RetroAchievements refuses a game played with it.
    pub fn bios_one_of(self) -> &'static [&'static str] {
        match self {
            Self::MegaCd => &["bios_CD_U.bin", "bios_CD_E.bin", "bios_CD_J.bin"],
            Self::NeoGeoCd => &[
                "neocd_z.rom",
                "neocd_f.rom",
                "neocd_t.rom",
                "neocd_sz.rom",
                "neocd_sf.rom",
                "neocd_st.rom",
                "neocd.bin",
                "front-sp1.bin",
                "top-sp1.bin",
            ],
            _ => &[],
        }
    }
    pub fn takes(self, path: &Path) -> bool {
        if is_p8_png(path) {
            return self == Self::Pico8;
        }
        path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            // Discs aren't played from inside a zip. Nor are Atari 2600 carts: Stella knows a
            // cart by its file name's ending, and refuses one handed over under the zip's.
            // Nor is an Arduboy `.hex`, which Ardens knows by the name it is given.
            (e.eq_ignore_ascii_case("zip")
                && !self.discs()
                && !matches!(self, Self::Atari2600 | Self::Arduboy))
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
/// Whether `core` can't start a game of `system` without one of the system's
/// [`System::optional_bios`], though another core can. YabaSanshiro refuses a Saturn game
/// without a BIOS file (its emulated BIOS is behind an option, and wants the file there even
/// so); Yabause plays on its own.
pub fn core_needs_bios(core: &str, system: System) -> bool {
    system == System::Saturn && core == "yabasanshiro"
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

/// The console's buttons and switches as the Play page lists them, for a system whose console
/// has switches a pad doesn't spell out: the Atari 2600's (Stella's places for them, with Color
/// and Black/White moved to X and Y by the player's `layout.rs`) and the 7800's (ProSystem's).
pub fn controls(system: System) -> &'static [(&'static str, &'static str)] {
    match system {
        System::Atari2600 => &[
            ("B", "Fire"),
            ("Select / Start", "Game Select / Game Reset"),
            ("L / L2", "Left difficulty A / B"),
            ("R / R2", "Right difficulty A / B"),
            ("X / Y", "TV type: Color / Black & white"),
        ],
        System::Atari7800 => &[
            ("B / A", "Left button / Right button"),
            ("Start / Select", "Pause / Select"),
            ("X", "Reset"),
            ("L / R", "Left / Right difficulty"),
        ],
        _ => &[],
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
    fn colecovision_intellivision_and_vectrex() {
        for (system, core, names) in [
            (
                System::ColecoVision,
                "gearcoleco",
                vec![
                    "Coast.col",
                    "Coast.COL.zip",
                    "/Roms/COLECO/Coast.rom",
                    "/Roms/COLECO/Coast.bin",
                    "/Roms/COLECO/Coast.zip",
                    // Outside the three folders a .rom is taken for a ColecoVision cart.
                    "Coast.rom",
                ],
            ),
            (
                System::Intellivision,
                "freeintv",
                vec![
                    "Coast.int",
                    "/Roms/INTV/Coast.bin",
                    "/Roms/INTV/Coast.rom",
                    "/Roms/INTV/Coast.zip",
                ],
            ),
            (
                System::Vectrex,
                "vecx",
                vec![
                    "Coast.vec",
                    "Coast.gam",
                    "/Roms/VECTREX/Coast.bin",
                    "/Roms/VECTREX/Coast.zip",
                ],
            ),
        ] {
            assert_eq!(System::from_id(system.id()), Some(system));
            for name in names {
                assert_eq!(System::from_rom(Path::new(name)), Some(system), "{name}");
            }
            assert_eq!(system.default_core(), core);
            let library = format!("/usr/lib/libretro/{core}_libretro.so");
            assert_eq!(System::of_core(Path::new(&library)), [system]);
            assert!(!system.discs() && system.takes(Path::new("Coast.zip")));
        }
        // A .bin outside those folders stays the Mega Drive's.
        assert_eq!(
            System::from_rom(Path::new("Coast.bin")),
            Some(System::MegaDrive)
        );
        // The ColecoVision needs one BIOS file, the Intellivision two, the Vectrex none.
        assert_eq!(System::ColecoVision.bios(), Some("colecovision.rom"));
        assert!(System::ColecoVision.bios_with().is_empty());
        assert_eq!(System::Intellivision.bios(), Some("exec.bin"));
        assert_eq!(System::Intellivision.bios_with(), ["grom.bin"]);
        assert_eq!(System::Vectrex.bios(), None);
        assert!(System::Lynx.bios_with().is_empty());
        // The Vectrex's picture at the panel's rows; options that can't work are hidden.
        assert_eq!(handheld_default("vecx", "vecx_res_hw"), Some("618x768"));
        assert_eq!(handheld_default("vecx", "vecx_use_hw"), None);
        assert!(hidden_option("gearcoleco", "gearcoleco_adam_disk_drive"));
        assert!(hidden_option("gearcoleco", "gearcoleco_spinners"));
        assert!(!hidden_option("gearcoleco", "gearcoleco_overscan"));
        assert!(hidden_option("freeintv", "freeintv_multiscreen_overlay"));
        assert!(!hidden_option("freeintv", "default_p1_controller"));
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
        assert!(hidden_option("flycast", "reicast_vmu3_screen_display"));
        assert!(hidden_option("flycast", "reicast_lightgun1_crosshair"));
        assert!(!hidden_option("flycast", "reicast_vmu1_screen_display"));
        assert!(!hidden_option("flycast", "reicast_vmu_sound"));
        assert!(!hidden_option("flycast", "reicast_alpha_sorting"));
        assert_eq!(
            handheld_default("mupen64plus_next", "mupen64plus-alt-map"),
            Some("True")
        );
        assert!(hidden_option("mupen64plus_next", "mupen64plus-pak3"));
        assert!(hidden_option(
            "mupen64plus_next",
            "mupen64plus-ThreadedRenderer"
        ));
        assert!(!hidden_option("mupen64plus_next", "mupen64plus-pak1"));
    }
    #[test]
    fn nintendo_64_carts_in_three_byte_orders() {
        for name in [
            "Coast.z64",
            "Coast.N64",
            "Coast.v64",
            "Coast.z64.zip",
            "/Roms/N64/Coast.zip",
        ] {
            assert_eq!(
                System::from_rom(Path::new(name)),
                Some(System::N64),
                "{name}"
            );
        }
        assert_eq!(System::from_id("N64"), Some(System::N64));
        assert_eq!(System::N64.default_core(), "mupen64plus_next");
        assert_eq!(
            System::from_core(Path::new("/usr/lib/libretro/mupen64plus_next_libretro.so")),
            Some(System::N64)
        );
        assert!(System::N64.takes(Path::new("Coast.zip")) && !System::N64.discs());
        assert_eq!(System::N64.bios(), None);
        // Not declared until a game is played to its set's placard on the device.
        assert!(!System::N64.achievements());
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
    fn virtual_boy_pokemon_mini_and_supervision() {
        for (system, core, names) in [
            (
                System::VirtualBoy,
                "mednafen_vb",
                vec![
                    "Coast.vb",
                    "Coast.VBOY",
                    "Coast.vb.zip",
                    "/Roms/VB/Coast.zip",
                ],
            ),
            (
                System::PokemonMini,
                "pokemini",
                vec!["Coast.min", "Coast.min.zip", "/Roms/POKE/Coast.zip"],
            ),
            (
                System::Supervision,
                "potator",
                vec![
                    "Coast.sv",
                    "Coast.sv.zip",
                    "/Roms/SUPERVISION/Coast.bin",
                    "/Roms/SUPERVISION/Coast.zip",
                ],
            ),
        ] {
            assert_eq!(System::from_id(system.id()), Some(system));
            for name in names {
                assert_eq!(System::from_rom(Path::new(name)), Some(system), "{name}");
                assert!(system.takes(Path::new(name)), "{name}");
            }
            assert_eq!(system.default_core(), core);
            let library = format!("/usr/lib/libretro/{core}_libretro.so");
            assert_eq!(System::from_core(Path::new(&library)), Some(system));
            assert!(!system.discs() && system.bios().is_none());
            // Declared once a game was played to its set's placard (docs/retroachievements.md).
            assert!(!system.achievements());
        }
        // Outside its folder a .bin stays a Mega Drive cart.
        assert_eq!(
            System::from_rom(Path::new("Coast.bin")),
            Some(System::MegaDrive)
        );
        // The Pokémon Mini's BIOS is the player's choice: the core has a free one.
        assert_eq!(System::PokemonMini.optional_bios(), ["bios.min"]);
        assert!(System::VirtualBoy.optional_bios().is_empty());
        // Ten panel pixels an LCD dot; options nibcase can't serve aren't shown.
        assert_eq!(
            handheld_default("pokemini", "pokemini_video_scale"),
            Some("5x")
        );
        assert_eq!(handheld_default("pokemini", "pokemini_lcdfilter"), None);
        assert!(hidden_option("mednafen_vb", "vb_vr"));
        assert!(hidden_option("mednafen_vb", "vb_right_analog_to_digital"));
        assert!(!hidden_option("mednafen_vb", "vb_3dmode"));
        assert!(!hidden_option("mednafen_vb", "vb_color_mode"));
        assert!(hidden_option("pokemini", "pokemini_rumble_lv"));
        assert!(!hidden_option("pokemini", "pokemini_screen_shake_lv"));
        assert!(!hidden_option("potator", "potator_palette"));
    }
    #[test]
    fn dreamcast_discs_and_the_folder_its_bios_is_in() {
        // .gdi and .cdi are the Dreamcast's alone; .chd, .cue and .m3u by its folder.
        for name in [
            "Coast.gdi",
            "Coast.CDI",
            "/Roms/DREAMCAST/Coast.chd",
            "/Roms/DREAMCAST/Coast.cue",
            "/Roms/DREAMCAST/Coast.m3u",
        ] {
            assert_eq!(
                System::from_rom(Path::new(name)),
                Some(System::Dreamcast),
                "{name}"
            );
        }
        assert_eq!(System::from_id("DREAMCAST"), Some(System::Dreamcast));
        assert_eq!(System::Dreamcast.default_core(), "flycast");
        assert_eq!(
            System::from_core(Path::new("/usr/lib/libretro/flycast_libretro.so")),
            Some(System::Dreamcast)
        );
        assert!(System::Dreamcast.discs() && !System::Dreamcast.takes(Path::new("Coast.zip")));
        // The BIOS is optional, and looked for in the core's own folder of the system folder.
        assert_eq!(System::Dreamcast.bios(), None);
        assert_eq!(System::Dreamcast.optional_bios(), ["dc_boot.bin"]);
        assert_eq!(System::Dreamcast.bios_folder(), Some("dc"));
        assert_eq!(System::PlayStation.bios_folder(), None);
        assert_eq!(System::Dreamcast.ports_to_name(), Some(4));
        assert_eq!(System::PlayStation.ports_to_name(), None);
        // A game's first memory card is its own.
        assert_eq!(
            handheld_default("flycast", "reicast_per_content_vmus"),
            Some("VMU A1")
        );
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
    /// The Saturn: discs known by their folder, two cores, a BIOS only YabaSanshiro needs.
    #[test]
    fn saturn_discs_by_their_folder_and_its_cores() {
        assert_eq!(System::from_id("SATURN"), Some(System::Saturn));
        for name in [
            "/Roms/SATURN/Coast.chd",
            "/Roms/SATURN/Coast (Disc 1).cue",
            "/Roms/SATURN/Coast.m3u",
        ] {
            assert_eq!(System::from_rom(Path::new(name)), Some(System::Saturn));
        }
        // Outside its folder a .chd or .cue is an older disc system's.
        assert_ne!(
            System::from_rom(Path::new("Coast.chd")),
            Some(System::Saturn)
        );
        assert!(System::Saturn.discs() && !System::Saturn.takes(Path::new("Coast.zip")));
        assert!(!System::Saturn.takes(Path::new("Coast.iso")));
        for core in ["yabause", "yabasanshiro"] {
            let path = format!("/usr/lib/libretro/{core}_libretro.so");
            assert_eq!(System::from_core(Path::new(&path)), Some(System::Saturn));
        }
        // Not measured on the device yet: the first listed plays by default.
        assert_eq!(System::Saturn.default_core(), "yabause");
        assert_eq!(priority("yabause"), priority("yabasanshiro"));
        assert_eq!(System::Saturn.bios(), None);
        assert!(System::Saturn.bios_one_of().is_empty());
        assert_eq!(System::Saturn.optional_bios()[0], "saturn_bios.bin");
        assert!(core_needs_bios("yabasanshiro", System::Saturn));
        assert!(!core_needs_bios("yabause", System::Saturn));
        assert!(!core_needs_bios("yabasanshiro", System::PlayStation));
        assert!(!System::Saturn.achievements());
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
    #[test]
    fn atari_2600_and_7800() {
        for (name, system) in [
            ("Coast.a26", System::Atari2600),
            ("/Roms/A2600/Coast.bin", System::Atari2600),
            ("Coast.a78", System::Atari7800),
            ("/Roms/A7800/Coast.bin", System::Atari7800),
            ("/Roms/A7800/Coast.zip", System::Atari7800),
            // Outside their folders a .bin is a Mega Drive cart.
            ("Coast.bin", System::MegaDrive),
        ] {
            assert_eq!(System::from_rom(Path::new(name)), Some(system), "{name}");
        }
        assert_eq!(System::Atari2600.default_core(), "stella");
        assert_eq!(System::Atari7800.default_core(), "prosystem");
        assert_eq!(
            System::from_core(Path::new("/usr/lib/libretro/stella_libretro.so")),
            Some(System::Atari2600)
        );
        assert_eq!(
            System::of_core(Path::new("prosystem_libretro.so")),
            [System::Atari7800]
        );
        // No BIOS is asked for: the 7800's is the player's to add, and the core plays without.
        for system in [System::Atari2600, System::Atari7800] {
            assert_eq!(system.bios(), None);
            assert!(system.optional_bios().is_empty() && !system.discs());
            assert!(!controls(system).is_empty());
        }
        // Stella refuses a zipped cart (it goes by the file's name); ProSystem plays one.
        assert!(!System::Atari2600.takes(Path::new("/Roms/A2600/Coast.zip")));
        assert!(System::Atari2600.takes(Path::new("/Roms/A2600/Coast.BIN")));
        assert!(System::Atari7800.takes(Path::new("/Roms/A7800/Coast.zip")));
        assert!(controls(System::Snes).is_empty());
    }
    #[test]
    fn supergrafx_pc_fx_and_neo_geo_cd() {
        for (system, core) in [
            (System::SuperGrafx, "mednafen_supergrafx"),
            (System::PcFx, "mednafen_pcfx"),
            (System::NeoGeoCd, "neocd"),
        ] {
            assert_eq!(System::from_id(system.id()), Some(system));
            assert_eq!(system.default_core(), core);
            let library = format!("/usr/lib/libretro/{core}_libretro.so");
            assert_eq!(System::of_core(Path::new(&library)), [system]);
            assert!(!system.achievements());
        }
        for (name, system) in [
            ("Coast.sgx", System::SuperGrafx),
            ("Coast.sgx.zip", System::SuperGrafx),
            ("/Roms/SGFX/Coast.pce", System::SuperGrafx),
            ("/Roms/SGFX/Coast.zip", System::SuperGrafx),
            ("/Roms/PCFX/Coast.chd", System::PcFx),
            ("/Roms/PCFX/Coast.cue", System::PcFx),
            ("/Roms/PCFX/Coast.m3u", System::PcFx),
            ("/Roms/NEOCD/Coast.chd", System::NeoGeoCd),
            ("/Roms/NEOCD/Coast.cue", System::NeoGeoCd),
            // Outside their folders these are what they were before.
            ("Coast.pce", System::PcEngine),
            ("Coast.cue", System::PcEngineCd),
            ("Coast.chd", System::PcEngineCd),
            ("Coast.m3u", System::PlayStation),
        ] {
            assert_eq!(System::from_rom(Path::new(name)), Some(system), "{name}");
        }
        // The PC Engine's own core stays its only one.
        assert_eq!(System::PcEngine.default_core(), "mednafen_pce_fast");
        assert!(System::SuperGrafx.takes(Path::new("Coast.zip")) && !System::SuperGrafx.discs());
        for system in [System::PcFx, System::NeoGeoCd] {
            assert!(system.discs() && !system.takes(Path::new("Coast.zip")));
        }
        assert!(!System::NeoGeoCd.takes(Path::new("Coast.m3u")));
        assert_eq!(System::PcFx.bios(), Some("pcfx.rom"));
        assert_eq!(System::NeoGeoCd.bios(), None);
        assert_eq!(System::NeoGeoCd.bios_folder(), Some("neocd"));
        assert!(System::NeoGeoCd.bios_one_of().contains(&"neocd_z.rom"));
        assert!(!System::NeoGeoCd
            .bios_one_of()
            .iter()
            .any(|f| f.starts_with("uni-bios")));
        assert_eq!(System::MegaCd.bios_folder(), None);
        assert_eq!(
            handheld_default("neocd", "neocd_aspect_ratio"),
            Some("4:3 DAR")
        );
        assert_eq!(handheld_default("neocd", "neocd_cdspeedhack"), None);
        assert_eq!(handheld_default("neocd", "neocd_loadskip"), None);
    }
}
