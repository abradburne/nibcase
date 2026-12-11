//! A small dual-screen libretro player. See docs/provenance.md for the API sources.
mod achievements;
mod audio;
mod connections;
mod input;
mod keypad;
mod layout;
mod menu;
mod saves;
mod screens;
mod settings;
mod unit;

use achievements::Session;
use input::Action;
use menu::Command;
use nibcase_libretro::{systems::System, Config, Core};
use nibkit::input::Button;
use settings::Preferences;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

const USAGE: &str =
    "nibcase [--core FILE.so] [--system SFC|FC|MD|GG|LYNX] [--saves DIR] [--bios DIR]
        [--option key=value]... [--fresh] [ROM]

Without a ROM, choose a game from either card. Menu saves and quits; Back pauses.
Menu+R saves a state, Menu+L loads it, Menu+Select holds fast-forward.
Diagnostics: --headless --frames N | --screenshot FILE.png [--pause] [--frames N]";
#[derive(Default)]
struct Args {
    core: PathBuf,
    system: String,
    saves: Option<PathBuf>,
    bios: Option<PathBuf>,
    options: BTreeMap<String, String>,
    rom: Option<PathBuf>,
    fresh: bool,
    headless: bool,
    frames: Option<u64>,
    shot: Option<PathBuf>,
    pause: bool,
    /// With --pause, the menu page to open (0 Play .. 5 Connections), for screenshots.
    page: usize,
    /// With --pause and --screenshot: how long the menu is open before the shot, for a page
    /// that fills in as it reads (Connections reads the radios every 2 s).
    shot_delay: Duration,
}
impl Args {
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Option<Self>, String> {
        let mut result = Self {
            system: String::new(),
            ..Self::default()
        };
        let mut args = args.into_iter();
        let mut positional = false;
        while let Some(arg) = args.next() {
            if positional {
                if result.rom.replace(arg.into()).is_some() {
                    return Err("only one ROM may be opened".into());
                }
                continue;
            }
            let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
            match arg.as_str() {
                "--" => positional = true,
                "-h" | "--help" => {
                    println!("{USAGE}");
                    return Ok(None);
                }
                "--core" => result.core = value()?.into(),
                "--system" => result.system = value()?,
                "--saves" => result.saves = Some(value()?.into()),
                "--bios" => result.bios = Some(value()?.into()),
                "--option" => {
                    let pair = value()?;
                    let (k, v) = pair.split_once('=').ok_or("--option needs key=value")?;
                    if k.is_empty() || v.is_empty() {
                        return Err("--option needs a nonempty key and value".into());
                    }
                    result.options.insert(k.into(), v.into());
                }
                "--fresh" | "--no-resume" => result.fresh = true,
                "--headless" => result.headless = true,
                "--pause" => result.pause = true,
                "--shot-delay" => {
                    let s: f64 = value()?.parse().map_err(|_| "--shot-delay needs seconds")?;
                    result.shot_delay = Duration::from_secs_f64(s.clamp(0.0, 30.0));
                }
                "--page" => {
                    result.page = value()?.parse().map_err(|_| "--page needs a number")?;
                }
                "--frames" => {
                    let n = value()?
                        .parse::<u64>()
                        .map_err(|_| "--frames needs a positive integer")?;
                    if n == 0 {
                        return Err("--frames must be positive".into());
                    }
                    result.frames = Some(n);
                }
                "--screenshot" => result.shot = Some(value()?.into()),
                _ if arg.starts_with('-') => return Err(format!("unknown option {arg}")),
                _ => {
                    if result.rom.replace(arg.into()).is_some() {
                        return Err("only one ROM may be opened".into());
                    }
                }
            }
        }
        let system = if result.system.is_empty() {
            result
                .rom
                .as_deref()
                .and_then(System::from_rom)
                .or_else(|| System::from_core(&result.core))
                .unwrap_or(System::Snes)
        } else {
            System::from_id(&result.system)
                .ok_or_else(|| format!("unknown system {}", result.system))?
        };
        result.system = system.id().into();
        if result.headless && (result.shot.is_some() || result.pause) {
            return Err("screenshots and menus require video".into());
        }
        if result.core.as_os_str().is_empty() {
            result.core = Some(PathBuf::from(format!(
                "/usr/lib/libretro/{}_libretro.so",
                system.default_core()
            )))
            .filter(|p| p.is_file())
            .ok_or_else(|| {
                format!(
                    "no {} core installed; install nibcase-{} or pass --core FILE.so",
                    system.label(),
                    system.default_core()
                )
            })?;
        }
        Ok(Some(result))
    }
}
fn main() {
    let code = match run() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("nibcase: {e}");
            1
        }
    };
    // Everything is saved, flushed and unloaded by now. Leave without running C++'s static
    // destructors: PPSSPP keeps a std::thread among them that may still be joinable (Burnout
    // Dominator's), and destroying it aborts the process, which DSlot reports as a crash.
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    // SAFETY: _exit ends the process at once; nothing of this program is left to run.
    unsafe { libc::_exit(code) }
}
fn run() -> Result<(), String> {
    let Some(mut args) = Args::parse(std::env::args().skip(1))? else {
        return Ok(());
    };
    // The core's environment (systems::CORE_ENV) before SDL makes the first GL context.
    nibcase_libretro::systems::apply_core_env(&args.core);
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGINT] {
        signal_hook::flag::register(signal, stop.clone()).map_err(|e| e.to_string())?;
    }
    let mut screens = if args.headless {
        None
    } else {
        Some(screens::Screens::open()?)
    };
    if args.rom.is_none() {
        if let Some(s) = &mut screens {
            args.rom = pick(s, &stop, System::from_id(&args.system).unwrap())?;
        } else {
            return Err("headless mode needs a ROM".into());
        }
    }
    let Some(rom) = args.rom.as_ref() else {
        return Ok(());
    };
    let name = settings::stem(rom);
    let root = args
        .saves
        .clone()
        .unwrap_or_else(|| default_saves(rom, &args.system, &name));
    // A core that reads files of its own package from the system folder (PPSSPP) gets a
    // folder of nibcase's for it; one that reads its BIOS from a folder of its own under the
    // system folder and writes there too (NeoCD) a folder of nibcase's with links to the
    // player's files; the others the BIOS folder on the cards.
    let own_folder = System::from_id(&args.system).and_then(|s| Some((s, s.bios_folder()?)));
    let bios = match (args.bios.as_deref(), core_files(&args.system), own_folder) {
        (explicit, _, Some((system, folder))) => bios_folder(
            explicit,
            &nibkit::paths::rom_roots(),
            system,
            folder,
            &nibkit::paths::AppDirs::new("nibcase")
                .data
                .join(&args.system),
        )?,
        (None, Some(files), _) => files.link(
    // A core that writes beside the BIOS it reads (Flycast) gets a folder of nibcase's too,
    // with the player's BIOS linked in: the cards' BIOS/ is never written to.
    let bios_folder = System::from_id(&args.system).and_then(System::bios_folder);
    let bios = match (args.bios.as_deref(), core_files(&args.system), bios_folder) {
        (None, Some(files), _) => files.link(
            &nibkit::paths::AppDirs::new("nibcase")
                .data
                .join(&args.system),
        )?,
        (None, None, Some(folder)) => link_player_bios(
            &card_bios(&nibkit::paths::rom_roots()),
            folder,
            System::from_id(&args.system).map_or(&[][..], System::optional_bios),
            &nibkit::paths::AppDirs::new("nibcase")
                .data
                .join(&args.system),
        )?,
        _ => bios_dir(
            args.bios.as_deref(),
            &nibkit::paths::rom_roots(),
            &args.system,
            &nibkit::paths::AppDirs::new("nibcase").data.join("bios"),
        )?,
    };
    // A system that can't start without its BIOS (the Mega-CD's, one a region) says which to
    // add, rather than leave the core to fail at load.
    if let Some(system) = System::from_id(&args.system) {
        let needed = system.bios_one_of();
        // (One in a folder of its own was looked for there: `bios_folder`.)
        if system.bios_folder().is_none()
            && !needed.is_empty()
            && !needed.iter().any(|f| bios.join(f).is_file())
        {
            return Err(format!(
                "no {} BIOS in {}: add the one for the disc's region ({})",
                system.label(),
                bios.display(),
                needed.join(", ")
            ));
        }
    }
    // A core that can't start without a BIOS another core of the system plays without
    // (YabaSanshiro, the Saturn's) says so too, and which core does.
    if let Some(needed) = bios_for_core(&args.core, &args.system, &bios) {
        return Err(needed);
    }
    let mut prefs = Preferences::new(&args.core, &args.system, &name, args.options.clone());
    let mut core = Core::open(Config {
        core: args.core.clone(),
        system_dir: bios.clone(),
        save_dir: root.clone(),
        options: args.options.clone(),
    })?;
    // What the game says about itself, before the core loads it: cores read some options only
    // at load (a WonderSwan game's orientation).
    if let Some(system) = System::from_id(&args.system).filter(|s| s.has_rom_defaults()) {
        let rom_bytes = nibcase_libretro::peek(rom, system.extensions()).unwrap_or_default();
        prefs.rom_defaults = nibcase_libretro::systems::rom_defaults(system, &rom_bytes)
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
    }
    prefs.apply(&mut core, true)?;
    // A GPU core's context in the top screen's renderer's share group: its frames are copied
    // on the GPU into the screen's texture (not with SDL's dummy driver, which has no GL).
    if let Some(s) = screens.as_mut().filter(|s| s.gpu()) {
        s.top_gl_current()?;
        nibcase_libretro::share_with_current_context(true);
    }
    core.load_game(rom)?;
    prefs.apply(&mut core, false)?;
    plug_pad(&mut core, &prefs);
    eprintln!(
        "nibcase: {} {} · {:.5} Hz · {:.1} Hz audio",
        core.info().name,
        core.info().version,
        core.av().timing.fps,
        core.av().timing.sample_rate
    );
    let mut saves = saves::Saves::new(root, name.clone(), core.game_hash());
    saves.restore_battery(&mut core)?;
    // A PlayStation game without the console's BIOS runs on the core's own (HLE): most do; some
    // won't, and the player should know why and what to add.
    if let Some(system) = System::from_id(&args.system) {
        let optional = system.optional_bios();
        // Where the core looks, and where the player puts the file.
        let (at, said) = match bios_folder {
            Some(folder) if args.bios.is_none() => (bios.join(folder), "BIOS/ on a card".into()),
            Some(folder) => (bios.join(folder), bios.join(folder).display().to_string()),
            None => (bios.clone(), bios.display().to_string()),
        };
        if !optional.is_empty() && !optional.iter().any(|f| at.join(f).is_file()) {
            saves.notices.push(format!(
                "No {} BIOS in {said}: playing with the core's own. Add {} for the best results",
                system.label(),
                optional[0]
            ));
        }
    }
    saves.settle_resume(&core.info().name.clone())?;
    for notice in &saves.notices {
        eprintln!("nibcase: {notice}");
    }
    // RetroAchievements, when DSlot passed a sign-in (achievements.rs). Declared after the core,
    // so it goes first: it reads the core's memory in place.
    let mut cheevos = System::from_id(&args.system)
        .and_then(|system| achievements::start(&core, &args.core, system, rom, debug("cheevos")));
    if let Some(c) = &mut cheevos {
        c.check_options(&core);
    }
    let resume = !args.fresh && prefs.enabled("resume") && saves.path(0).exists();
    // A core that boots its game on a thread of its own (PPSSPP) has no states yet: the resume
    // waits for them, after each frame.
    if resume && !core.has_states() {
        saves.wait_to_resume();
    } else if resume {
        match saves.load(&mut core, 0) {
            Ok(progress) => {
                if let Some(c) = &mut cheevos {
                    c.jumped(progress.as_deref());
                }
            }
            Err(e) => eprintln!("nibcase: resume skipped: {e}"),
        }
    }
    // Always finish through this path: a rendering/audio error must still preserve battery RAM.
    let result = if let Some(s) = screens.as_mut() {
        player(
            s,
            &mut core,
            &mut prefs,
            &mut saves,
            &mut cheevos,
            &args,
            &stop,
        )
    } else {
        headless(
            &mut core,
            &mut saves,
            &mut cheevos,
            args.frames.unwrap_or(120),
            &stop,
        )
    };
    // Said now: tearing a core down can fail too (PPSSPP while still loading a game).
    if let Err(e) = &result {
        eprintln!("nibcase: {e}");
    }
    let save_resume = core.has_states() && !saves.resume_waiting();
    // Show immediate feedback on the top screen while battery RAM and the resume state flush to
    // the card (skipped during automated --frames / --screenshot runs).
    if args.frames.is_none() && args.shot.is_none() {
        if let Some(s) = screens.as_mut() {
            core.refresh_frame();
            let view = (
                core.av().geometry.aspect_ratio,
                prefs.text("scale") == "fit",
                prefs.text("aspect") == "tv",
            );
            if let Err(e) = s.saving(&prefs.name, core.frame(), view, save_resume) {
                eprintln!("nibcase: saving overlay: {e}");
            }
        }
    }
    let ram = saves.battery(&mut core, true);
    // Not over a resume state still waiting to be loaded: the game would lose its place.
    let state = if !save_resume {
        Ok(())
    } else {
        let progress = cheevos.as_mut().and_then(Session::progress);
        saves.save(&mut core, 0, progress).map(|_| ())
    };
    let flush = saves.flush();
    for error in [&ram, &state, &flush]
        .into_iter()
        .filter_map(|r| r.as_ref().err())
    {
        eprintln!("nibcase: saving: {error}");
    }
    result.and(ram).and(state).and(flush)
}
/// Over the last two seconds' frames: the core's time a frame (running it, RetroAchievements, the
/// sound), its mean and worst; drawing; presenting, apart (with vsync it waits for the panels'
/// refresh, so a quick frame's wait is long, not its work); and the whole frame.
#[derive(Default)]
struct FrameTiming {
    frames: u32,
    core: Duration,
    worst: Duration,
    whole: Duration,
    /// Drawing both panels; presenting them (waiting for their refresh, mostly); and the main
    /// thread's CPU time over the two.
    draw: Duration,
    present: Duration,
    draw_cpu: Duration,
    /// Frames whose core time was over a refresh (16.7 ms).
    over: u32,
}
/// Frames a line of the log covers: two seconds.
const TIMING_FRAMES: u32 = 120;
impl FrameTiming {
    fn frame(
        &mut self,
        core: Duration,
        draw: Duration,
        draw_cpu: Duration,
        present: Duration,
        whole: Duration,
    ) {
        self.frames += 1;
        self.present += present;
        self.draw += draw;
        self.draw_cpu += draw_cpu;
        self.core += core;
        self.worst = self.worst.max(core);
        self.whole += whole;
        self.over += u32::from(core > Duration::from_micros(16_700));
        if self.frames == TIMING_FRAMES {
            let ms = |d: Duration| d.as_secs_f64() * 1000.0;
            let n = f64::from(TIMING_FRAMES);
            eprintln!(
                "nibcase: frames: the core {:.2} ms on average, {:.2} at worst, {} of {} over 16.7; drawing {:.2}, presenting {:.2} (the CPU's {:.2} of the two); the whole frame {:.2}",
                ms(self.core) / n,
                ms(self.worst),
                self.over,
                TIMING_FRAMES,
                ms(self.draw) / n,
                ms(self.present) / n,
                ms(self.draw_cpu) / n,
                ms(self.whole) / n
            );
            *self = FrameTiming::default();
        }
    }
}
/// The calling thread's CPU time so far.
fn thread_cpu() -> Duration {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: a valid clock id and a timespec to write into.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

/// Ask Linux's schedutil governor for a minimum CPU utilisation floor (`0..=1024`) on the calling
/// thread while it runs, so GPU-bound / multi-threaded frames (PPSSPP) don't drop to low clocks
/// while still idling between frames. Pass `0` when paused or leaving play.
#[cfg(target_os = "linux")]
fn set_uclamp_min(min: u32) {
    #[repr(C)]
    struct SchedAttr {
        size: u32,
        sched_policy: u32,
        sched_flags: u64,
        sched_nice: i32,
        sched_priority: u32,
        sched_runtime: u64,
        sched_deadline: u64,
        sched_period: u64,
        sched_util_min: u32,
        sched_util_max: u32,
    }
    const SCHED_FLAG_KEEP_POLICY: u64 = 0x08;
    const SCHED_FLAG_KEEP_PARAMS: u64 = 0x10;
    const SCHED_FLAG_UTIL_CLAMP_MIN: u64 = 0x20;
    let mut attr = SchedAttr {
        size: std::mem::size_of::<SchedAttr>() as u32,
        sched_policy: 0,
        sched_flags: SCHED_FLAG_KEEP_POLICY | SCHED_FLAG_KEEP_PARAMS | SCHED_FLAG_UTIL_CLAMP_MIN,
        sched_nice: 0,
        sched_priority: 0,
        sched_runtime: 0,
        sched_deadline: 0,
        sched_period: 0,
        sched_util_min: min.min(1024),
        sched_util_max: 0,
    };
    // SAFETY: valid Linux sched_setattr(0, &attr, 0) for the calling thread.
    unsafe {
        libc::syscall(libc::SYS_sched_setattr, 0i32, &mut attr, 0u32);
    }
}

#[cfg(not(target_os = "linux"))]
fn set_uclamp_min(_min: u32) {}

struct UclampReset;
impl Drop for UclampReset {
    fn drop(&mut self) {
        set_uclamp_min(0);
    }
}
/// Whether `NIBCASE_DEBUG` (words separated by commas) has `word`: `cheevos` logs every
/// request to RetroAchievements, rcheevos' own messages and how it maps the console's memory.
fn debug(word: &str) -> bool {
    std::env::var("NIBCASE_DEBUG").is_ok_and(|d| d.split(',').any(|w| w == word))
}
/// Files of a core's own package it reads from `<system>/<folder>/` (PPSSPP its menu's fonts and
/// the PSP's own fonts from `PPSSPP/`), installed in `from`.
struct CoreFiles {
    folder: &'static str,
    from: PathBuf,
}
/// The core files a system's core reads, if any. `NIBCASE_PPSSPP_ASSETS` names another folder
/// of PPSSPP's (a build's, for tests).
fn core_files(system: &str) -> Option<CoreFiles> {
    (system == "PSP").then(|| CoreFiles {
        folder: "PPSSPP",
        from: std::env::var_os("NIBCASE_PPSSPP_ASSETS")
            .map(PathBuf::from)
            .unwrap_or_else(|| "/usr/share/libretro/ppsspp/PPSSPP".into()),
    })
}
impl CoreFiles {
    /// `system`, made, with `<folder>/` in it holding a link to each of the package's files
    /// (made again where the package's moved or a link is missing): the system folder for the
    /// core, where it may add files of its own beside them.
    fn link(&self, system: &Path) -> Result<PathBuf, String> {
        let dir = system.join(self.folder);
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let entries = std::fs::read_dir(&self.from).map_err(|e| {
            format!(
                "the core's files aren't installed in {}: {e}",
                self.from.display()
            )
        })?;
        for entry in entries.flatten() {
            let (target, link) = (entry.path(), dir.join(entry.file_name()));
            match std::fs::read_link(&link) {
                Ok(at) if at == target => continue,
                // A file or folder the core made there: its own, left alone.
                Err(_) if link.symlink_metadata().is_ok() => continue,
                Ok(_) => {
                    let _ = std::fs::remove_file(&link);
                }
                Err(_) => {}
            }
            std::os::unix::fs::symlink(&target, &link)
                .map_err(|e| format!("{}: {e}", link.display()))?;
        }
        Ok(system.to_owned())
    }
}
/// The system folder for a core that looks for its BIOS in a folder of its own under it
/// (`System::bios_folder`: NeoCD reads every `.rom`, `.bin` and `.zip` in `neocd/`, whatever
/// its name, and keeps its memory card there): `links`, a folder of nibcase's, with
/// `<folder>/` in it holding a link to each of the player's files. Theirs are whatever is in
/// `BIOS/<folder>/` on a card (libretro's layout), or else the files in `BIOS/` itself with the
/// names `System::bios_one_of` lists; the first card (or `explicit` alone) that has any. The
/// player's folder is never written to: what the core makes lands beside the links. Without a
/// BIOS the system doesn't start, and says where to put one.
fn bios_folder(
    explicit: Option<&Path>,
    roots: &[PathBuf],
    system: System,
    folder: &str,
    links: &Path,
) -> Result<PathBuf, String> {
    let candidates: Vec<PathBuf> = match explicit {
        // Whole paths: a link is read from where it lies, not from where nibcase was started.
        Some(dir) => vec![std::path::absolute(dir).unwrap_or_else(|_| dir.to_owned())],
        None => roots
            .iter()
            .filter_map(|p| p.parent())
            .map(|p| p.join("BIOS"))
            .collect(),
    };
    let entries = |dir: &Path| -> Vec<std::fs::DirEntry> {
        std::fs::read_dir(dir)
            .map(|d| d.flatten().collect())
            .unwrap_or_default()
    };
    // macOS's `._` files are not BIOSes; nor is the memory card a core kept there before.
    let ours = |e: &std::fs::DirEntry| -> bool {
        let name = e.file_name().to_string_lossy().to_lowercase();
        let kind = [".rom", ".bin", ".zip"].iter().any(|x| name.ends_with(x));
        let whole = e.metadata().is_ok_and(|m| m.is_dir() || m.len() > 0);
        !name.starts_with("._") && whole && (kind || e.path().is_dir())
    };
    let found = candidates.iter().find_map(|dir| {
        let inside: Vec<PathBuf> = entries(&dir.join(folder))
            .iter()
            .filter(|e| ours(e))
            .map(std::fs::DirEntry::path)
            .collect();
        if !inside.is_empty() {
            return Some(inside);
        }
        let loose: Vec<PathBuf> = entries(dir)
            .iter()
            .filter(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                ours(e)
                    && e.path().is_file()
                    && system
                        .bios_one_of()
                        .iter()
                        .any(|f| f.eq_ignore_ascii_case(&name))
            })
            .map(std::fs::DirEntry::path)
            .collect();
        (!loose.is_empty()).then_some(loose)
    });
    let Some(found) = found else {
        let at = candidates
            .first()
            .map_or_else(|| PathBuf::from("BIOS"), |d| d.join(folder));
        return Err(format!(
            "no {} BIOS in {}: add your console's ({})",
            system.label(),
            at.display(),
            system.bios_one_of().join(", ")
        ));
    };
    let dir = links.join(folder);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // Links left from another time (a card taken out, a file renamed) go; files the core made
    // there (its memory card) stay.
    for entry in entries(&dir) {
        if std::fs::read_link(entry.path()).is_ok_and(|at| !found.contains(&at)) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    for target in &found {
        let Some(name) = target.file_name() else {
            continue;
        };
        let link = dir.join(name);
        if link.symlink_metadata().is_ok() {
            continue;
        }
        std::os::unix::fs::symlink(target, &link)
            .map_err(|e| format!("{}: {e}", link.display()))?;
    }
    Ok(links.to_owned())
}
/// Each card's `BIOS/`, the first card's first.
fn card_bios(roots: &[PathBuf]) -> Vec<PathBuf> {
    roots
        .iter()
        .filter_map(|p| p.parent())
        .map(|p| p.join("BIOS"))
        .collect()
}
/// `system`, made, with `<folder>/` in it holding a link to each of `files` the player has: in
/// a card's `BIOS/<folder>/` (as the core's own documentation lays it out) or its `BIOS/`. The
/// system folder for a core that keeps files of its own beside the BIOS it reads (Flycast's
/// `dc/dc_nvmem.bin`): those stay here, and the player's folder is only read. A link to a file
/// that has gone or moved is taken away; a file put there by hand is left alone.
fn link_player_bios(
    cards: &[PathBuf],
    folder: &str,
    files: &[&str],
    system: &Path,
) -> Result<PathBuf, String> {
    let dir = system.join(folder);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for file in files {
        let found = cards
            .iter()
            .flat_map(|card| [card.join(folder).join(file), card.join(file)])
            .find(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() > 0))
            // Named another way (`DC_BOOT.BIN`), as the BIOS search takes them.
            .or_else(|| {
                cards
                    .iter()
                    .flat_map(|card| [card.join(folder), card.clone()])
                    .find_map(|d| renamed_bios(&d, &[file]).map(|(_, p)| p))
            });
        let link = dir.join(file);
        match (std::fs::read_link(&link), &found) {
            (Ok(at), Some(target)) if at == *target => continue,
            (Ok(_), _) => {
                let _ = std::fs::remove_file(&link);
            }
            // A file of the player's own there, or nothing.
            (Err(_), _) if link.symlink_metadata().is_ok() => continue,
            (Err(_), _) => {}
        }
        if let Some(target) = found {
            std::os::unix::fs::symlink(&target, &link)
                .map_err(|e| format!("{}: {e}", link.display()))?;
        }
    }
    Ok(system.to_owned())
}
/// What to say when the core at `core` can't start a game of `system` without one of the
/// system's BIOS files and none is in `bios` (`systems::core_needs_bios`); `None` when it can.
fn bios_for_core(core: &Path, system: &str, bios: &Path) -> Option<String> {
    let system = System::from_id(system)?;
    let stem = core.file_stem()?.to_str()?;
    let name = stem.strip_suffix("_libretro").unwrap_or(stem);
    let files = system.optional_bios();
    if !nibcase_libretro::systems::core_needs_bios(name, system)
        || files.iter().any(|f| bios.join(f).is_file())
    {
        return None;
    }
    let others: Vec<&str> = nibcase_libretro::systems::CORES
        .iter()
        .filter(|c| c.systems.contains(&system) && c.name != name)
        .filter(|c| !nibcase_libretro::systems::core_needs_bios(c.name, system))
        .map(|c| c.name)
        .collect();
    Some(format!(
        "no {} BIOS in {}: {name} needs one ({}){}",
        system.label(),
        bios.display(),
        files.join(", "),
        if others.is_empty() {
            String::new()
        } else {
            format!("; {} plays without", others.join(", "))
        }
    ))
}

/// BIOS files may live on either card. An explicit directory always wins. A system that needs
/// one (`System::bios`: Lynx, PC Engine CD, Disk System) uses the card that has it, and doesn't
/// start without it. One that needs several (`System::bios_with`: the Intellivision's two) uses
/// the card that has them all, and names the ones missing.
/// A BIOS in `dir` named another way than the core looks for it: case, `-`, `_` and spaces
/// aside (`SCPH-5501.BIN` for `scph5501.bin`). macOS's `._` files beside it are not BIOSes.
fn renamed_bios<'a>(dir: &Path, wanted: &[&'a str]) -> Option<(&'a str, PathBuf)> {
    let plain = |s: &str| -> String {
        s.chars()
            .filter(|c| !matches!(c, '-' | '_' | ' '))
            .flat_map(char::to_lowercase)
            .collect()
    };
    let entries: Vec<_> = std::fs::read_dir(dir).ok()?.flatten().collect();
    wanted.iter().find_map(|want| {
        entries.iter().find_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            (!name.starts_with("._") && plain(&name) == plain(want)).then(|| (*want, e.path()))
        })
    })
}

/// A BIOS folder of nibcase's for renamed BIOS files: links to everything in the card's
/// `from`, and each `want` linked to its `found`. The player's files are never renamed.
fn link_bios(from: &Path, dir: &Path, renamed: &[(&str, PathBuf)]) -> Result<PathBuf, String> {
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let link = |target: &Path, name: &std::ffi::OsStr| {
        std::os::unix::fs::symlink(target, dir.join(name))
            .map_err(|e| format!("{}: {e}", dir.join(name).display()))
    };
    for entry in std::fs::read_dir(from)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        if !renamed
            .iter()
            .any(|(want, _)| entry.file_name() == std::ffi::OsStr::new(want))
        {
            link(&entry.path(), &entry.file_name())?;
        }
    }
    for (want, found) in renamed {
        link(found, std::ffi::OsStr::new(want))?;
    }
    Ok(dir.to_owned())
}

fn bios_dir(
    explicit: Option<&Path>,
    roots: &[PathBuf],
    system: &str,
    links: &Path,
) -> Result<PathBuf, String> {
    let candidates: Vec<_> = roots
        .iter()
        .filter_map(|p| p.parent())
        .map(|p| p.join("BIOS"))
        .collect();
    let needed = System::from_id(system).and_then(System::bios);
    // The Lynx's boot ROM is exactly 512 bytes; the others only need to be there.
    let usable = |dir: &Path, file: &str| {
        std::fs::metadata(dir.join(file))
            .is_ok_and(|m| m.is_file() && m.len() > 0 && (file != "lynxboot.img" || m.len() == 512))
    };
    let with = System::from_id(system).map_or(&[][..], System::bios_with);
    let optional = System::from_id(system).map_or(&[][..], System::optional_bios);
    let wanted: Vec<&str> = needed.into_iter().chain(optional.iter().copied()).collect();
    let bios = explicit
        .map(Path::to_owned)
        // Several needed, some named another way (`EXEC.BIN`, `GROM.BIN`): the card that has
        // them all, each offered under the name the core looks for.
        .or_else(|| {
            let all: Vec<&str> = needed.into_iter().chain(with.iter().copied()).collect();
            candidates
                .iter()
                .filter(|_| !with.is_empty())
                .find_map(|dir| {
                    let mut renamed = Vec::new();
                    for file in all.iter().filter(|f| !usable(dir, f)) {
                        let (want, found) = renamed_bios(dir, &[file])?;
                        usable(dir, &found.file_name()?.to_string_lossy()).then_some(())?;
                        renamed.push((want, found));
                    }
                    (!renamed.is_empty())
                        .then(|| link_bios(dir, &links.join(system), &renamed).ok())
                        .flatten()
                })
        })
        .or_else(|| {
            let file = needed?;
            candidates
                .iter()
                .find(|p| usable(p, file) && with.iter().all(|f| usable(p, f)))
                .cloned()
        })
        // Not all of them on one card: the card that has the first, to name the rest there.
        .or_else(|| {
            let file = needed.filter(|_| !with.is_empty())?;
            candidates.iter().find(|p| usable(p, file)).cloned()
        })
        // A BIOS the system plays better with: the card that has one.
        .or_else(|| {
            candidates
                .iter()
                .find(|p| optional.iter().any(|f| usable(p, f)))
                .cloned()
        })
        // One named another way (`SCPH-5501.BIN`): the core gets it under the name it looks for.
        .or_else(|| {
            candidates.iter().find_map(|dir| {
                let (want, found) = renamed_bios(dir, &wanted)?;
                let path = found.clone();
                usable(dir, &found.file_name()?.to_string_lossy())
                    .then(|| link_bios(dir, &links.join(system), &[(want, path)]).ok())
                    .flatten()
            })
        })
        .or_else(|| candidates.first().cloned())
        .unwrap_or_else(|| nibkit::paths::AppDirs::new("nibcase").data.join("bios"));
    if let Some(file) = needed {
        let missing: Vec<&str> = std::iter::once(file)
            .chain(with.iter().copied())
            .filter(|f| !usable(&bios, f))
            .collect();
        if !missing.is_empty() {
            let label = System::from_id(system).map_or(system.to_owned(), |s| s.label().into());
            return Err(format!(
                "{label} needs {} in {} (or use --bios DIR)",
                missing.join(" and "),
                bios.display()
            ));
        }
    }
    Ok(bios)
}

/// For a game of several discs: the one in the drive, and each disc's name (the core's, else
/// "Disc n").
fn discs(core: &mut Core) -> Option<(u32, Vec<String>)> {
    let (at, count) = core.discs()?;
    let names = (0..count)
        .map(|i| {
            core.disc_label(i)
                .unwrap_or_else(|| format!("Disc {}", i + 1))
        })
        .collect();
    Some((at, names))
}
/// The PlayStation pad the player chose, among those the core offers: a DualShock, or the
/// digital pad (the core's first). A Dreamcast's one pad, with every port named
/// (`System::ports_to_name`).
fn plug_pad(core: &mut Core, prefs: &Preferences) {
    if let Some(ports) = System::from_id(&prefs.system).and_then(System::ports_to_name) {
        core.plug_one_pad(ports);
    }
    if prefs.system != "PS" {
        return;
    }
    let want = prefs.text("pad");
    let pick = core
        .controllers()
        .iter()
        .find(|(name, _)| (want == "dualshock") == name.to_lowercase().contains("dualshock"))
        .or_else(|| core.controllers().first())
        .map(|&(_, id)| id);
    if let Some(id) = pick {
        if let Err(e) = core.set_controller(id) {
            eprintln!("nibcase: controller: {e}");
        }
    }
}
fn default_saves(rom: &Path, system: &str, name: &str) -> PathBuf {
    let base = nibkit::paths::rom_roots()
        .into_iter()
        .find(|p| rom.starts_with(p))
        .and_then(|p| p.parent().map(|p| p.join("Saves")))
        .unwrap_or_else(nibkit::paths::saves_root);
    base.join(system).join(name)
}
fn headless(
    core: &mut Core,
    saves: &mut saves::Saves,
    cheevos: &mut Option<Session>,
    frames: u64,
    stop: &AtomicBool,
) -> Result<(), String> {
    let began = Instant::now();
    let mut ran = 0;
    for i in 0..frames {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        core.run(0, [0; 2], false, 50)?;
        if let Some(c) = cheevos {
            c.frame(core);
            c.show();
        }
        if saves.pending() {
            saves.restore_pending(core)?;
        }
        if let Some(progress) = saves.try_resume(core) {
            if let Some(c) = cheevos.as_mut() {
                c.jumped(progress.as_deref());
            }
        }
        ran += 1;
        if i % 60 == 0 {
            saves.battery(core, false)?;
        }
    }
    saves.play_seconds += (ran as f64 / core.av().timing.fps) as u64;
    eprintln!(
        "nibcase: {ran} headless frames in {:.3}s; {}x{}",
        began.elapsed().as_secs_f64(),
        core.frame().width,
        core.frame().height
    );
    Ok(())
}
fn pick(
    s: &mut screens::Screens,
    stop: &AtomicBool,
    system: System,
) -> Result<Option<PathBuf>, String> {
    let mut games = Vec::new();
    for root in nibkit::paths::rom_roots() {
        if let Ok(entries) = std::fs::read_dir(root.join(system.id())) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() && system.takes(&p) {
                    games.push(p);
                }
            }
        }
    }
    games.sort_by_key(|p| settings::stem(p).to_ascii_lowercase());
    let rows = if games.is_empty() {
        vec![nibkit::menu::Row::heading(format!(
            "Put cartridge ROMs or .zip games in Roms/{}",
            system.id()
        ))]
    } else {
        games
            .iter()
            .map(|p| nibkit::menu::Row::new(settings::stem(p), nibkit::menu::Value::None))
            .collect()
    };
    let mut model = nibkit::menu::Menu {
        title: format!("Choose a {} game", system.label()),
        rows,
        hint: "A  play   ·   B  quit".into(),
        ..Default::default()
    };
    let controllers = s.sdl.game_controller()?;
    for mapping in nibkit::input::CONTROLLER_MAPPINGS {
        let _ = controllers.add_mapping(mapping);
    }
    let _pads: Vec<_> = (0..controllers.num_joysticks()?)
        .filter_map(|i| controllers.open(i).ok())
        .collect();
    let mut pump = s.sdl.event_pump()?;
    let mut input = input::Input::default();
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        s.picker(&model, &menu::status())?;
        let event = pump.wait_event_timeout(100);
        for event in event.into_iter().chain(pump.poll_iter()) {
            let effect = match input.event(event) {
                Some(Action::Quit) | Some(Action::Press(Button::Menu | Button::Back)) => {
                    return Ok(None)
                }
                Some(Action::Press(key)) => input::menu(key).and_then(|key| model.key(key)),
                Some(Action::Touch {
                    window,
                    x,
                    y,
                    normalized,
                }) => s
                    .touch(window, x, y, normalized)
                    .and_then(|(x, y)| model.touch(x, y)),
                _ => None,
            };
            match effect {
                Some(nibkit::menu::Effect::Back) => return Ok(None),
                Some(nibkit::menu::Effect::Choose(index)) => return Ok(games.get(index).cloned()),
                _ => {}
            }
        }
    }
}
fn command(
    command: Command,
    core: &mut Core,
    saves: &mut saves::Saves,
    cheevos: &mut Option<Session>,
    menu: &mut menu::Menu,
    paused: &mut bool,
    fast: &mut bool,
) -> Result<bool, String> {
    match command {
        Command::None => {}
        Command::Resume => {
            menu.settled();
            *paused = false;
        }
        Command::Quit => return Ok(true),
        Command::Reset => {
            core.reset();
            if let Some(c) = cheevos {
                c.reset();
            }
            *paused = false;
        }
        Command::Fast => {
            *fast = !*fast;
            *paused = false;
        }
        Command::Disc(n) => {
            core.insert_disc(n)?;
            menu.discs = discs(core);
            menu.notice = format!("Disc {} is in the drive", n + 1);
        }
        Command::Save(slot) => {
            if !core.has_states() {
                return Err("This core does not support persistent states".into());
            }
            let progress = cheevos.as_mut().and_then(Session::progress);
            let state = saves.save(core, slot, progress)?;
            menu.states[slot] = Some(state);
            menu.notice = format!("Saved slot {slot}");
        }
        Command::Load(slot) => {
            if !core.has_states() {
                return Err("This core does not support persistent states".into());
            }
            let progress = saves.load(core, slot)?;
            if let Some(c) = cheevos {
                c.jumped(progress.as_deref());
            }
            menu.notice = format!("Loaded slot {slot}");
            *paused = false;
        }
    }
    Ok(false)
}
fn player(
    s: &mut screens::Screens,
    core: &mut Core,
    prefs: &mut Preferences,
    saves: &mut saves::Saves,
    cheevos: &mut Option<Session>,
    args: &Args,
    stop: &AtomicBool,
) -> Result<(), String> {
    let controllers = s.sdl.game_controller()?;
    for mapping in nibkit::input::CONTROLLER_MAPPINGS {
        let _ = controllers.add_mapping(mapping);
    }
    let mut pads: Vec<_> = (0..controllers.num_joysticks()?)
        .filter_map(|i| controllers.open(i).ok())
        .collect();
    let audio_system = s.sdl.audio()?;
    let queue = audio_system.open_queue::<f32, _>(
        None,
        &sdl2::audio::AudioSpecDesired {
            freq: Some(48000),
            channels: Some(2),
            samples: Some(512),
        },
    )?;
    if queue.spec().freq != 48000 || queue.spec().channels != 2 {
        return Err("audio output must support 48 kHz stereo".into());
    }
    let mut resampler = audio::Resampler::new(core.av().timing.sample_rate);
    let mut pump = s.sdl.event_pump()?;
    let mut input = input::Input::default();
    let mut model = menu::Menu::new(saves);
    if let Some(notice) = saves.notices.first() {
        model.notice = notice.clone();
    }
    let mut paused = args.pause;
    model.page = args.page;
    let mut fast = false;
    let mut repeat =
        nibkit::input::Repeat::new(Duration::from_millis(340), Duration::from_millis(85));
    let mut brightness = nibkit::backlight::watch();
    let mut volume = nibkit::device::watch_volume();
    let mut next = Instant::now();
    let mut last = next;
    let mut ram_at = next;
    let mut elapsed = Duration::ZERO;
    let mut frames = 0u64;
    let mut mode = None;
    let mut running_audio = false;
    let mut audio_target = 1024.0f64;
    // Produce a real preview before opening a diagnostic pause menu.
    if paused {
        core.run(0, [0; 2], false, 50)?;
        saves.restore_pending(core)?;
    }
    let mut dirty = true;
    let mut was_paused = paused;
    let mut menu_at = Instant::now();
    let opened = Instant::now();
    // Game & Watch: the unit's photograph scaled smoothly, cut at its hinge or with touch buttons
    // under it (unit.rs); the core's Select / Start hand followed through every press.
    let watch = prefs.system == "GW";
    // Photographs (Game & Watch), PlayStation's changing resolutions and the Vectrex's lines
    // are scaled smoothly.
    s.smooth = watch || matches!(prefs.system.as_str(), "PS" | "VECTREX");
    // Photographs (Game & Watch) and PlayStation's changing resolutions are scaled smoothly;
    // the PC-FX's change too.
    s.smooth = watch || matches!(prefs.system.as_str(), "PS" | "PCFX");
    // Photographs (Game & Watch) and PlayStation's changing resolutions are scaled smoothly;
    // the Saturn's too.
    s.smooth = watch || prefs.system == "PS" || prefs.system == "SATURN";
    let mut keys = unit::Keys::new(&prefs.name);
    let mut card: Option<Vec<bool>> = None;
    // A controller with a keypad (the ColecoVision's): touch keys on the bottom panel while it
    // is on in play (keypad.rs), each tap held for a few frames. What is drawn there now.
    let keypad = keypad::pad(&prefs.system);
    let mut taps = keypad::Taps::default();
    let mut keypad_shown: Option<Option<usize>> = None;
    // Screen only: the Selects to the core's Zoom when it is zoomed (pressed again to unzoom).
    let mut zoomed: Option<u32> = None;
    // Screen only, brighter: the frame's copy with its LCDs brightened, and each LCD's gain,
    // measured once for a frame of that size.
    let mut bright = nibcase_libretro::Frame::default();
    let mut gains: Option<((u32, u32), Vec<f32>)> = None;
    // A GPU core's frames stay on the GPU and are drawn from there (not with SDL's dummy
    // driver, which has no GL); read back only for pictures of them.
    // With NIBCASE_DEBUG=frames: what each frame's work costs, logged every 600 frames.
    let mut timing = debug("frames").then(FrameTiming::default);
    let mut woke = Instant::now();
    let mut gpu = core.hardware_rendered() && s.gpu();
    let mut gpu_failures = 0u32;
    let _uclamp_reset = UclampReset;
    core.set_direct(gpu);
    let mut pad = prefs.text("pad");
    // The DS+'s buttons laid out as the system's own pad (layout.rs), from the names the core
    // gives its buttons; made again whenever it gives others (a pad plugged in, a game loaded).
    let mut buttons = layout::Layout::core(&[]);
    let mut described: Option<Vec<(u32, String)>> = None;
    let unit_name = prefs.name.clone();
    let fold = |frame: &nibcase_libretro::Frame| {
        watch
            .then(|| unit::fold(&unit_name, (frame.width, frame.height)))
            .flatten()
    };
    loop {
        if stop.load(Ordering::Relaxed) || core.wants_shutdown() {
            break;
        }
        let now = Instant::now();
        let delta = now.saturating_duration_since(last);
        last = now;
        if !paused && delta < Duration::from_secs(1) {
            elapsed += delta;
            if elapsed >= Duration::from_secs(1) {
                saves.play_seconds += elapsed.as_secs();
                elapsed -= Duration::from_secs(elapsed.as_secs());
            }
        }
        let mut events = Vec::new();
        if paused {
            if let Some(e) = pump.wait_event_timeout(25) {
                events.push(e);
            }
        }
        events.extend(pump.poll_iter());
        for event in events {
            if let sdl2::event::Event::ControllerDeviceAdded { which, .. } = event {
                if let Ok(p) = controllers.open(which) {
                    pads.push(p);
                }
            }
            if let sdl2::event::Event::ControllerDeviceRemoved { which, .. } = event {
                pads.retain(|p| p.instance_id() != which);
                input.clear();
            }
            let Some(action) = input.event(event) else {
                continue;
            };
            let mut cmd = Command::None;
            match action {
                Action::Quit => return Ok(()),
                Action::Press(Button::Menu) => {
                    input.guide = true;
                    input.chord = false;
                }
                Action::Release(Button::Menu) => {
                    input.guide = false;
                    input.fast = false;
                    if !input.chord {
                        return Ok(());
                    }
                }
                Action::Press(key) if input.guide => {
                    input.chord = true;
                    cmd = match key {
                        Button::R => Command::Save(model.last_slot),
                        Button::L => Command::Load(model.last_slot),
                        Button::Select => {
                            input.fast = true;
                            Command::None
                        }
                        _ => Command::None,
                    };
                }
                Action::Release(Button::Select) => {
                    input.fast = false;
                }
                Action::Press(Button::Back) => {
                    paused = !paused;
                    input.clear();
                    repeat.stop();
                    model.settled();
                }
                Action::Press(key) if paused => {
                    if let Some(key) = input::menu(key) {
                        if matches!(
                            key,
                            nibkit::menu::Key::Up
                                | nibkit::menu::Key::Down
                                | nibkit::menu::Key::Left
                                | nibkit::menu::Key::Right
                        ) {
                            repeat.press(key, now);
                        }
                        match model.key(key, prefs, core) {
                            Ok(c) => cmd = c,
                            Err(e) => model.notice = e,
                        }
                    }
                }
                Action::Release(key) => {
                    if let Some(key) = input::menu(key) {
                        repeat.release(key);
                    }
                    model.settled();
                }
                Action::Touch {
                    window,
                    x,
                    y,
                    normalized,
                } => {
                    if let Some((x, y)) = s.touch(window, x, y, normalized) {
                        let key = (watch && !paused && fold(core.frame()).is_none())
                            .then(|| unit::hit(keys.ordered(), x, y))
                            .flatten();
                        let digit = (keypad.is_some() && !paused && prefs.text("bottom") == "on")
                            .then(|| keypad::hit(x, y))
                            .flatten();
                        if paused {
                            match model.touch(x, y, prefs, core) {
                                Ok(c) => cmd = c,
                                Err(e) => model.notice = e,
                            }
                        } else if let Some(key) = key {
                            keys.tap(key);
                        } else if let Some(digit) = digit {
                            taps.tap(digit);
                        } else {
                            paused = true;
                            input.clear();
                        }
                    }
                }
                _ => {}
            }
            match cmd {
                // Where the hand was in the state isn't known; a restarted unit has it away.
                Command::Load(_) => {
                    keys.forget();
                    taps.clear();
                }
                Command::Reset => {
                    taps.clear();
                    keys = unit::Keys::new(&prefs.name);
                    zoomed = None;
                }
                _ => {}
            }
            if matches!(cmd, Command::Load(_) | Command::Reset) {
                queue.pause();
                queue.clear();
                resampler.clear();
                running_audio = false;
                audio_target = 1024.0;
                next = Instant::now();
            }
            match command(
                cmd,
                core,
                saves,
                cheevos,
                &mut model,
                &mut paused,
                &mut fast,
            ) {
                Ok(true) => return Ok(()),
                Err(e) => {
                    paused = true;
                    model.notice = e;
                }
                _ => {}
            }
            dirty = true;
        }
        if paused {
            if let Some(key) = repeat.due(now) {
                let cmd = model.key(key, prefs, core).unwrap_or_else(|e| {
                    model.notice = e;
                    Command::None
                });
                if command(
                    cmd,
                    core,
                    saves,
                    cheevos,
                    &mut model,
                    &mut paused,
                    &mut fast,
                )? {
                    return Ok(());
                }
                dirty = true;
            }
        }
        let av = core.av();
        let smooth = prefs.text("timing") == "smooth" && (av.timing.fps / 59.94 - 1.0).abs() < 0.02;
        let rate = if smooth { 59.94 } else { av.timing.fps };
        let factor = if fast || input.fast { 2 } else { 1 };
        let new_mode = (paused, factor, smooth, av.timing.sample_rate.to_bits());
        if mode != Some(new_mode) {
            queue.pause();
            queue.clear();
            running_audio = false;
            audio_target = 1024.0;
            resampler = audio::Resampler::new(av.timing.sample_rate * f64::from(factor));
            s.set_sync(smooth || paused);
            // Keep the CPU cluster clocked up during active GPU-core play (schedutil otherwise
            // drops clocks when load splits across threads), and release it when paused.
            set_uclamp_min(if !paused && gpu { 768 } else { 0 });
            // A Game & Watch unit uses the bottom panel in play: its body, or touch buttons.
            s.bottom_power(!paused && !watch && prefs.text("bottom") == "off");
            input.clear();
            repeat.stop();
            next = Instant::now();
            mode = Some(new_mode);
            dirty = true;
        }
        // The Connections page lives while the menu is open (its worker talks to iwd and BlueZ).
        model.keep_connections(paused);
        // Play resumes from the menu, where the core's options are changed: rcheevos' rules
        // for them are checked again.
        if was_paused && !paused {
            if let Some(c) = cheevos.as_mut() {
                c.check_options(core);
            }
        }
        was_paused = paused;
        if paused {
            if let Some(c) = cheevos.as_mut() {
                c.idle(core);
                c.show();
            }
            if brightness.as_mut().is_some_and(|w| w.changed())
                || volume.as_mut().is_some_and(|w| w.changed())
                || menu_at.elapsed() > Duration::from_secs(1)
            {
                dirty = true;
            }
            if dirty {
                // The pad, plugged again when the player changes it in the menu.
                let wanted = prefs.text("pad");
                if wanted != pad {
                    plug_pad(core, prefs);
                    pad = wanted;
                }
                model.discs = discs(core);
                model.rebuild(prefs, core, fast);
                let shoot = args.shot.is_some() && opened.elapsed() >= args.shot_delay;
                if let (Some(path), true) = (&args.shot, shoot) {
                    s.capture_next(path.clone());
                }
                core.refresh_frame();
                let view = (
                    core.av().geometry.aspect_ratio,
                    prefs.text("scale") == "fit",
                    prefs.text("aspect") == "tv",
                );
                s.pause(&model, &menu::status(), core.frame(), view, &prefs.name)?;
                menu_at = Instant::now();
                dirty = false;
                if shoot {
                    return Ok(());
                }
            }
            continue;
        }
        if delta > Duration::from_millis(250) {
            queue.clear();
            resampler.clear();
            next = Instant::now();
        }
        let occupancy = (queue.size() / 8 * 100 / 4096).min(100);
        if described.as_deref() != Some(core.input_descriptors()) {
            let now = core.input_descriptors().to_vec();
            buttons = layout::Layout::new(&prefs.system, &now);
            eprintln!("nibcase: buttons: {}", buttons.said);
            described = Some(now);
        }
        let running = Instant::now();
        let mut samples = Vec::new();
        for _ in 0..factor {
            let stick = prefs.enabled("stick");
            let pad = input.buttons(stick);
            let pad = if watch {
                pad
            } else if stick || input.guide {
                buttons.apply(pad)
            } else {
                // The stick as the console's second D-pad, where it has one (a Virtual Boy's).
                buttons.apply(pad) | buttons.stick(input.analog)
            };
            // A keypad's held key on top, and the stick kept from a core that reads keys
            // from it.
            let (pad, stick) = match keypad {
                Some(k) => taps.frame(k, pad, input.analog),
                None => (pad, input.analog),
            };
            samples.extend(core.run(
                if watch { keys.frame(pad) } else { pad },
                stick,
                factor > 1,
                occupancy,
            )?);
            // Every frame the core ran, fast-forward's too, so a condition that holds for one
            // is seen.
            if let Some(c) = cheevos.as_mut() {
                c.frame(core);
            }
            frames += 1;
            if saves.pending() {
                saves.restore_pending(core)?;
            }
            if let Some(progress) = saves.try_resume(core) {
                if let Some(c) = cheevos.as_mut() {
                    c.jumped(progress.as_deref());
                }
            }
        }
        let queued = f64::from(queue.size() / 8);
        // Size the target audio cushion to the core's actual batch size: 1024 frames (~21 ms) for
        // 60 Hz cores, growing up to 3072 frames (~64 ms) when frameskip emits multi-frame bursts.
        let batch_out = (samples.len() / 2) as f64 * (48000.0 / av.timing.sample_rate.max(1.0));
        let want_target = if batch_out > 1000.0 {
            (batch_out * 1.6).clamp(1024.0, 3072.0)
        } else {
            1024.0
        };
        if want_target > audio_target {
            audio_target = want_target;
        } else {
            audio_target = (audio_target - 8.0).max(want_target);
        }
        if queued > (audio_target * 4.0).max(8192.0) {
            queue.clear();
        }
        let step = audio::step(
            av.timing.sample_rate * f64::from(factor),
            av.timing.fps,
            rate,
            queued,
            audio_target,
        );
        queue.queue_audio(resampler.process(&samples, step))?;
        if !running_audio && f64::from(queue.size() / 8) >= audio_target {
            queue.resume();
            running_audio = true;
        }
        let done = args.frames.is_some_and(|limit| frames >= limit)
            || (args.shot.is_some() && frames >= args.frames.unwrap_or(120));
        if done {
            if let Some(path) = &args.shot {
                s.capture_next(path.clone());
            }
        }
        if let Some(c) = cheevos.as_mut() {
            c.show();
            s.overlays(&mut c.toasts, &mut c.indicators, Instant::now())?;
        }
        let screen_only = watch && prefs.text("show") == "screen";
        if watch && keys.idle() {
            // Zoom or unzoom when the setting and the core disagree: the frame is the whole
            // unit's while it isn't zoomed, so its size finds the unit in the table.
            let f = core.frame();
            match (screen_only, zoomed) {
                (true, None) => {
                    if let Some(k) = unit::zoom(&prefs.name, (f.width, f.height)) {
                        keys.zoom(k);
                        zoomed = Some(k);
                    }
                }
                (false, Some(k)) => {
                    keys.zoom(k);
                    zoomed = None;
                }
                _ => {}
            }
        }
        let ran = running.elapsed();
        let drawing = Instant::now();
        let drawing_cpu = thread_cpu();
        s.take_presenting();
        // A GPU core's frame drawn from the GPU where it can be; otherwise (and for every
        // software core) the frame, read back.
        let mut drawn = false;
        if gpu {
            match (core.hw_frame(), core.hw_shared()) {
                (None, _) => {}
                (Some(size), Some(frame)) => {
                    match s.play_hw(
                        &frame,
                        size,
                        av.geometry.aspect_ratio,
                        prefs.text("scale") == "fit",
                        prefs.text("aspect") == "tv",
                    ) {
                        Ok(()) => {
                            drawn = true;
                            gpu_failures = 0;
                        }
                        // One frame that couldn't be copied is shown read back; frames go on
                        // being read back only after several in a row.
                        Err(e) => {
                            gpu_failures += 1;
                            if gpu_failures >= 10 {
                                eprintln!(
                                    "nibcase: drawing from the GPU: {e}, {gpu_failures} times; reading frames back"
                                );
                                gpu = false;
                            } else {
                                eprintln!("nibcase: drawing from the GPU: {e}");
                                core.refresh_frame();
                            }
                        }
                    }
                }
                (Some(_), None) => {
                    eprintln!(
                        "nibcase: the core's context doesn't share the screen's; reading frames back"
                    );
                    gpu = false;
                }
            }
            if !gpu {
                core.set_direct(false);
            }
        }
        if !drawn {
            let mut frame = core.frame();
            let two = screen_only
                .then(|| unit::screens(&prefs.name, (frame.width, frame.height)))
                .flatten();
            // The LCDs to brighten: the two cut out, or the whole frame once the core has zoomed
            // (its frame then no longer has the whole unit's size).
            let size = (frame.width, frame.height);
            let lcds: Vec<unit::Rect> = match two {
                Some((a, b)) => vec![a.src, b.src],
                None if zoomed.is_some() && unit::zoom(&prefs.name, size).is_none() => {
                    vec![(0, 0, frame.width, frame.height)]
                }
                None => Vec::new(),
            };
            if screen_only && prefs.text("lcd") == "bright" && !lcds.is_empty() && frame.width > 0 {
                if gains.as_ref().is_none_or(|(at, _)| *at != size) {
                    let g = lcds
                        .iter()
                        .map(|r| unit::lcd_gain(&frame.rgba, frame.width, *r))
                        .collect();
                    gains = Some((size, g));
                }
                bright.width = frame.width;
                bright.height = frame.height;
                bright.rgba.clear();
                bright.rgba.extend_from_slice(&frame.rgba);
                for (r, g) in lcds.iter().zip(&gains.as_ref().unwrap().1) {
                    unit::brighten(&mut bright.rgba, bright.width, *r, *g);
                }
                frame = &bright;
            }
            if let Some((top, bottom)) = two {
                s.play_split(frame, top, bottom)?;
            } else if let Some(f) = fold(frame) {
                let (lid, body) = unit::split(frame.width, frame.height, f);
                s.play_split(frame, lid, body)?;
            } else {
                if watch {
                    // Redrawn only when a button's state changes.
                    let ready = unit::buttons(keys.ordered())
                        .iter()
                        .map(|(k, _, _)| keys.ready(*k))
                        .collect();
                    if card.as_ref() != Some(&ready) {
                        s.set_card(Some(&unit::card(&prefs.name, &keys)))?;
                        card = Some(ready);
                    }
                }
                // The keypad, redrawn when the key held changes; gone with the bottom panel.
                match keypad.filter(|_| prefs.text("bottom") == "on") {
                    Some(k) if keypad_shown != Some(taps.held()) => {
                        s.set_card(Some(&keypad::card(k, &prefs.name, taps.held())))?;
                        keypad_shown = Some(taps.held());
                    }
                    None if keypad_shown.take().is_some() => s.set_card(None)?,
                    _ => {}
                }
                s.play(
                    frame,
                    av.geometry.aspect_ratio,
                    prefs.text("scale") == "fit",
                    prefs.text("aspect") == "tv",
                )?;
            }
        }
        let presented = s.take_presenting();
        let drew = drawing.elapsed().saturating_sub(presented);
        let drew_cpu = thread_cpu().saturating_sub(drawing_cpu);
        for message in core.messages() {
            eprintln!("nibcase: {message}");
        }
        if ram_at.elapsed() >= Duration::from_secs(1) {
            if let Err(e) = saves.battery(core, false) {
                paused = true;
                model.notice = e;
            }
            ram_at = Instant::now();
        }
        if done {
            break;
        }
        let period = Duration::from_secs_f64(1.0 / rate);
        next += period;
        let after = Instant::now();
        if let Some(t) = timing.as_mut() {
            t.frame(ran, drew, drew_cpu, presented, after - woke);
        }
        if next > after {
            std::thread::sleep(next - after);
        } else if after.duration_since(next) > period * 2 {
            next = after;
        }
        woke = Instant::now();
    }
    model.settled();
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    /// One libretro core may be open in a process: tests that open one take this first.
    pub static CORE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[test]
    fn lynx_bios_on_either_card_and_explicit_override() {
        let temp = std::env::temp_dir().join(format!("nibcase-bios-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        let roots = [temp.join("one/Roms"), temp.join("two/Roms")];
        let links = temp.join("links");
        let second = temp.join("two/BIOS");
        std::fs::create_dir_all(&second).unwrap();
        assert!(bios_dir(None, &roots, "LYNX", &links).is_err());
        let first = temp.join("one/BIOS");
        std::fs::create_dir_all(&first).unwrap();
        std::fs::write(first.join("lynxboot.img"), b"short").unwrap();
        std::fs::write(second.join("lynxboot.img"), [0; 512]).unwrap();
        assert_eq!(bios_dir(None, &roots, "LYNX", &links).unwrap(), second);
        assert!(bios_dir(Some(&temp.join("missing")), &roots, "LYNX", &links).is_err());
        assert_eq!(
            bios_dir(None, &roots, "GG", &links).unwrap(),
            temp.join("one/BIOS")
        );
        // The Disk System's BIOS, on the first card only.
        assert!(bios_dir(None, &roots, "FDS", &links)
            .unwrap_err()
            .contains("disksys.rom"));
        std::fs::write(temp.join("one/BIOS/disksys.rom"), [1; 8192]).unwrap();
        assert_eq!(
            bios_dir(None, &roots, "FDS", &links).unwrap(),
            temp.join("one/BIOS")
        );
        // A PlayStation BIOS is optional: the card that has one, else the first.
        assert_eq!(
            bios_dir(None, &roots, "PS", &links).unwrap(),
            temp.join("one/BIOS")
        );
        std::fs::write(second.join("scph5501.bin"), [1; 16]).unwrap();
        assert_eq!(bios_dir(None, &roots, "PS", &links).unwrap(), second);
        // A BIOS named another way is offered under the core's name, through links of nibcase's;
        // the player's file keeps its name, and macOS's `._` copy beside it is passed over.
        std::fs::remove_file(second.join("scph5501.bin")).unwrap();
        std::fs::write(first.join("._SCPH-5501.BIN"), [0; 4096]).unwrap();
        std::fs::write(first.join("SCPH-5501.BIN"), [2; 16]).unwrap();
        let dir = bios_dir(None, &roots, "PS", &links).unwrap();
        assert_eq!(dir, links.join("PS"));
        assert_eq!(std::fs::read(dir.join("scph5501.bin")).unwrap(), [2; 16]);
        assert_eq!(std::fs::read(dir.join("disksys.rom")).unwrap(), [1; 8192]);
        assert!(first.join("SCPH-5501.BIN").is_file() && !first.join("scph5501.bin").exists());
        std::fs::remove_dir_all(temp).unwrap();
    }

    /// The Intellivision needs both its ROMs, on one card: the missing ones are named, and the
    /// card that has both is the one used. The ColecoVision needs its one.
    #[test]
    fn a_system_that_needs_two_bios_files_names_the_missing_ones() {
        let temp = std::env::temp_dir().join(format!("nibcase-bios2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        let roots = [temp.join("one/Roms"), temp.join("two/Roms")];
        let links = temp.join("links");
        let (first, second) = (temp.join("one/BIOS"), temp.join("two/BIOS"));
        std::fs::create_dir_all(&first).unwrap();
        std::fs::create_dir_all(&second).unwrap();
        let error = bios_dir(None, &roots, "INTV", &links).unwrap_err();
        assert!(
            error.starts_with("Intellivision needs exec.bin and grom.bin in "),
            "{error}"
        );
        // Placeholders, as the other BIOS tests use: only that each is there is checked.
        std::fs::write(first.join("exec.bin"), [1; 8192]).unwrap();
        let error = bios_dir(None, &roots, "INTV", &links).unwrap_err();
        assert!(
            error.starts_with("Intellivision needs grom.bin in ")
                && error.contains(first.to_str().unwrap()),
            "{error}"
        );
        std::fs::write(second.join("grom.bin"), [1; 2048]).unwrap();
        assert!(bios_dir(None, &roots, "INTV", &links).is_err());
        std::fs::write(second.join("exec.bin"), [1; 8192]).unwrap();
        assert_eq!(bios_dir(None, &roots, "INTV", &links).unwrap(), second);
        assert!(bios_dir(Some(&first), &roots, "INTV", &links)
            .unwrap_err()
            .contains("needs grom.bin in"));
        let error = bios_dir(None, &roots, "COLECO", &links).unwrap_err();
        assert!(
            error.starts_with("ColecoVision needs colecovision.rom in "),
            "{error}"
        );
        std::fs::write(second.join("colecovision.rom"), [1; 8192]).unwrap();
        assert_eq!(bios_dir(None, &roots, "COLECO", &links).unwrap(), second);
        // Both named another way, or one of them: offered under the core's names through
        // nibcase's links, the player's files left as they are.
        for (exec, grom) in [("EXEC.BIN", "GROM.BIN"), ("exec.bin", "Grom.bin")] {
            let third = temp.join("three/BIOS");
            let _ = std::fs::remove_dir_all(&third);
            std::fs::create_dir_all(&third).unwrap();
            std::fs::write(third.join(exec), [1; 8192]).unwrap();
            std::fs::write(third.join(grom), [1; 2048]).unwrap();
            // A file system that ignores case finds them as they are.
            if third.join("grom.bin").exists() {
                continue;
            }
            let found = bios_dir(None, &[temp.join("three/Roms")], "INTV", &links).unwrap();
            assert_eq!(found, links.join("INTV"));
            assert_eq!(std::fs::read(found.join("exec.bin")).unwrap().len(), 8192);
            assert_eq!(std::fs::read(found.join("grom.bin")).unwrap().len(), 2048);
            assert!(third.join(exec).is_file() && third.join(grom).is_file());
        }
        // The Vectrex needs none.
        assert_eq!(bios_dir(None, &roots, "VECTREX", &links).unwrap(), first);
        std::fs::remove_dir_all(temp).unwrap();
    }

    /// NeoCD looks in `<system>/neocd/` and writes there: it gets a folder of nibcase's with
    /// links to the player's files, from `BIOS/neocd/` or by name from `BIOS/`, on either card.
    #[test]
    fn a_bios_in_a_folder_of_its_own_is_linked() {
        let temp = std::env::temp_dir().join(format!("nibcase-neocd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        let roots = [temp.join("one/Roms"), temp.join("two/Roms")];
        let links = temp.join("data/NEOCD");
        let find = |explicit: Option<&Path>| {
            bios_folder(explicit, &roots, System::NeoGeoCd, "neocd", &links)
        };
        std::fs::create_dir_all(temp.join("one/BIOS/neocd")).unwrap();
        std::fs::create_dir_all(temp.join("two/BIOS")).unwrap();
        // None anywhere: the message names the folder and the files.
        let error = find(None).unwrap_err();
        assert!(
            error.contains("Neo Geo CD") && error.contains("neocd_z.rom"),
            "{error}"
        );
        assert!(error.contains(&temp.join("one/BIOS/neocd").display().to_string()));
        // Not a BIOS: an empty file, a macOS shadow, another system's file loose in BIOS/.
        std::fs::write(temp.join("one/BIOS/neocd/empty.rom"), b"").unwrap();
        std::fs::write(temp.join("one/BIOS/neocd/._neocd_z.rom"), b"x").unwrap();
        std::fs::write(temp.join("two/BIOS/syscard3.pce"), b"x").unwrap();
        assert!(find(None).is_err());
        // By its name in the second card's BIOS/ itself, any case.
        std::fs::write(temp.join("two/BIOS/NEOCD_Z.ROM"), b"placeholder").unwrap();
        assert_eq!(find(None).unwrap(), links);
        assert_eq!(
            std::fs::read_link(links.join("neocd/NEOCD_Z.ROM")).unwrap(),
            temp.join("two/BIOS/NEOCD_Z.ROM")
        );
        assert!(!links.join("neocd/syscard3.pce").exists());
        // What the core writes there is kept, and is not on the card.
        std::fs::write(links.join("neocd/neocd.srm"), b"card").unwrap();
        // Under any name in the first card's BIOS/neocd/: that card's, the old link gone.
        std::fs::write(temp.join("one/BIOS/neocd/my cdz.bin"), b"placeholder").unwrap();
        assert_eq!(find(None).unwrap(), links);
        assert!(links.join("neocd/NEOCD_Z.ROM").symlink_metadata().is_err());
        assert_eq!(
            std::fs::read_link(links.join("neocd/my cdz.bin")).unwrap(),
            temp.join("one/BIOS/neocd/my cdz.bin")
        );
        assert_eq!(
            std::fs::read(links.join("neocd/neocd.srm")).unwrap(),
            b"card"
        );
        assert!(!temp.join("one/BIOS/neocd/neocd.srm").exists());
        // --bios DIR alone is looked in.
        assert!(find(Some(&temp.join("missing"))).is_err());
        assert_eq!(find(Some(&temp.join("two/BIOS"))).unwrap(), links);
        assert!(links.join("neocd/NEOCD_Z.ROM").exists());
        assert!(links.join("neocd/my cdz.bin").symlink_metadata().is_err());
        std::fs::remove_dir_all(temp).unwrap();
    }
    /// PPSSPP's files are linked into a system folder of nibcase's; a file the core made there is
    /// kept, a link to where the package no longer is is made again.
    #[test]
    fn a_cores_own_files_are_linked_into_its_system_folder() {
        let temp = std::env::temp_dir().join(format!("nibcase-assets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        let package = temp.join("package");
        std::fs::create_dir_all(package.join("flash0")).unwrap();
        std::fs::write(package.join("ppge_atlas.zim"), b"atlas").unwrap();
        let files = CoreFiles {
            folder: "PPSSPP",
            from: package.clone(),
        };
        let system = files.link(&temp.join("data/PSP")).unwrap();
        assert_eq!(system, temp.join("data/PSP"));
        let dir = system.join("PPSSPP");
        assert_eq!(std::fs::read(dir.join("ppge_atlas.zim")).unwrap(), b"atlas");
        assert!(dir.join("flash0").is_dir());
        std::fs::write(dir.join("made.ini"), b"core's").unwrap();
        std::fs::remove_file(dir.join("flash0")).unwrap();
        std::os::unix::fs::symlink(temp.join("old"), dir.join("flash0")).unwrap();
        files.link(&system).unwrap();
        assert!(dir.join("flash0").is_dir() && dir.join("made.ini").is_file());
        assert!(CoreFiles {
            folder: "PPSSPP",
            from: temp.join("missing"),
        }
        .link(&system)
        .unwrap_err()
        .contains("aren't installed"));
        assert!(core_files("PSP").is_some() && core_files("PS").is_none());
        // The Dreamcast's core writes beside its BIOS: the player's is linked into a folder of
        // nibcase's, from BIOS/dc/ or BIOS/ on either card, and never written beside.
        let cards = [temp.join("card1/BIOS"), temp.join("card2/BIOS")];
        let system = temp.join("data/DC");
        let link = system.join("dc/dc_boot.bin");
        assert_eq!(
            link_player_bios(&cards, "dc", &["dc_boot.bin"], &system).unwrap(),
            system
        );
        assert!(system.join("dc").is_dir() && link.symlink_metadata().is_err());
        std::fs::create_dir_all(&cards[1]).unwrap();
        std::fs::write(cards[1].join("dc_boot.bin"), b"flat").unwrap();
        link_player_bios(&cards, "dc", &["dc_boot.bin"], &system).unwrap();
        assert_eq!(std::fs::read(&link).unwrap(), b"flat");
        // The first card's, in the core's own layout, comes first.
        std::fs::create_dir_all(cards[0].join("dc")).unwrap();
        std::fs::write(cards[0].join("dc/dc_boot.bin"), b"foldered").unwrap();
        std::fs::write(system.join("dc/dc_nvmem.bin"), b"the core's").unwrap();
        link_player_bios(&cards, "dc", &["dc_boot.bin"], &system).unwrap();
        assert_eq!(std::fs::read(&link).unwrap(), b"foldered");
        assert_eq!(
            std::fs::read_link(&link).unwrap(),
            cards[0].join("dc/dc_boot.bin")
        );
        // Gone from the cards: the link goes; the core's own file stays, and nothing was made
        // on the cards.
        std::fs::remove_file(cards[0].join("dc/dc_boot.bin")).unwrap();
        std::fs::remove_file(cards[1].join("dc_boot.bin")).unwrap();
        link_player_bios(&cards, "dc", &["dc_boot.bin"], &system).unwrap();
        assert!(link.symlink_metadata().is_err());
        assert_eq!(
            std::fs::read(system.join("dc/dc_nvmem.bin")).unwrap(),
            b"the core's"
        );
        assert_eq!(std::fs::read_dir(&cards[0]).unwrap().count(), 1);
        assert_eq!(std::fs::read_dir(&cards[1]).unwrap().count(), 0);
        // A file put there by hand is left alone.
        std::fs::write(&link, b"by hand").unwrap();
        std::fs::write(cards[1].join("dc_boot.bin"), b"flat").unwrap();
        link_player_bios(&cards, "dc", &["dc_boot.bin"], &system).unwrap();
        assert_eq!(std::fs::read(&link).unwrap(), b"by hand");
        // One named another way is linked under the name the core looks for.
        std::fs::remove_file(&link).unwrap();
        std::fs::remove_file(cards[1].join("dc_boot.bin")).unwrap();
        std::fs::write(cards[1].join("DC_BOOT.BIN"), b"shouted").unwrap();
        link_player_bios(&cards, "dc", &["dc_boot.bin"], &system).unwrap();
        assert_eq!(
            std::fs::read_link(&link).unwrap(),
            cards[1].join("DC_BOOT.BIN")
        );
        assert!(core_files("SATURN").is_none());
        std::fs::remove_dir_all(temp).unwrap();
    }

    /// YabaSanshiro needs a Saturn BIOS file and says so, naming the core that doesn't; Yabause
    /// starts without.
    #[test]
    fn a_core_that_needs_the_bios_another_plays_without() {
        let temp = std::env::temp_dir().join(format!("nibcase-saturn-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        std::fs::create_dir_all(&temp).unwrap();
        let sanshiro = Path::new("/usr/lib/libretro/yabasanshiro_libretro.so");
        let yabause = Path::new("/usr/lib/libretro/yabause_libretro.so");
        let said = bios_for_core(sanshiro, "SATURN", &temp).unwrap();
        assert!(said.contains("yabasanshiro needs one"), "{said}");
        assert!(said.contains("saturn_bios.bin, sega_101.bin, mpr-17933.bin"));
        assert!(said.ends_with("; yabause plays without"), "{said}");
        assert!(bios_for_core(yabause, "SATURN", &temp).is_none());
        assert!(bios_for_core(sanshiro, "PS", &temp).is_none());
        std::fs::write(temp.join("sega_101.bin"), [1; 16]).unwrap();
        assert!(bios_for_core(sanshiro, "SATURN", &temp).is_none());
        std::fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn cli_validation() {
        let parse = |v: &[&str]| Args::parse(v.iter().map(|v| v.to_string()));
        assert!(parse(&["--core", "test.so", "--frames", "0"]).is_err());
        assert!(parse(&["--core", "test.so", "--system", "../SFC"]).is_err());
        assert!(parse(&["--core", "test.so", "--option", "bad"]).is_err());
        let nes = parse(&["--core", "test.so", "Game.nes.zip"])
            .unwrap()
            .unwrap();
        assert_eq!(nes.system, "FC");
        let nes = parse(&["--core", "test.so", "--system", "FC"])
            .unwrap()
            .unwrap();
        assert_eq!(nes.system, "FC");
        let a = parse(&["--core", "test.so", "--option", "a=b", "--", "-game.sfc"])
            .unwrap()
            .unwrap();
        assert_eq!(a.options["a"], "b");
        assert_eq!(a.rom.unwrap(), Path::new("-game.sfc"));
    }
}
