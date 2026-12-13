//! Verbinding met FM27. macOS: met de module die in FM meedraait (via een socket), en FM starten
//! met die module. Windows: de app leest fm.exe zelf, met dezelfde code (crate fm27-agent).

use anyhow::Result;
#[cfg(not(windows))]
use anyhow::bail;
#[cfg(target_os = "macos")]
use anyhow::{Context, anyhow};
use serde_json::{Value, json};
#[cfg(target_os = "macos")]
use std::io::{BufRead, BufReader, Write};
#[cfg(target_os = "macos")]
use std::os::unix::net::UnixStream;
#[cfg(target_os = "macos")]
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
#[cfg(target_os = "macos")]
use std::time::Duration;

/// Of live-functies (lezen en schrijven in FM) op dit platform beschikbaar zijn.
pub const LIVE_SUPPORTED: bool = cfg!(any(target_os = "macos", windows));

const STEAM_APP_ID: &str = "4530370";

#[cfg(target_os = "macos")]
fn socket_path() -> PathBuf {
    crate::data_dir().join("agent.sock")
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn request(_req: Value) -> Result<Value> {
    bail!("{}", crate::t!("Live-functies zijn niet beschikbaar op dit systeem.", "Live features are not available on this system.", "Os recursos ao vivo não estão disponíveis neste sistema."))
}

/// Voert één opdracht uit tegen fm.exe.
#[cfg(windows)]
pub fn request(req: Value) -> Result<Value> {
    fm27_agent::request(&req).map_err(|e| anyhow::anyhow!(e))
}

/// Of er iets is om mee te verbinden: de socket van de module (macOS) of een draaiende fm.exe.
pub fn module_ready() -> bool {
    #[cfg(target_os = "macos")]
    {
        // na het afsluiten van FM blijft het socketbestand achter: dan niet verbinden
        socket_path().exists() && fm_running()
    }
    #[cfg(windows)]
    {
        fm_running()
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        false
    }
}

/// Stuurt één opdracht naar de module en geeft `data` terug.
#[cfg(target_os = "macos")]
pub fn request(req: Value) -> Result<Value> {
    request_timeout(req, Duration::from_secs(120))
}

#[cfg(target_os = "macos")]
fn request_timeout(req: Value, timeout: Duration) -> Result<Value> {
    let mut s = UnixStream::connect(socket_path()).context(crate::t!(
        "module niet bereikbaar (draait FM27 met de module?)",
        "module not reachable (is FM27 running with the module?)", "módulo inacessível (o FM27 está rodando com o módulo?)"
    ))?;
    s.set_read_timeout(Some(timeout))?;
    s.set_write_timeout(Some(timeout))?;
    writeln!(s, "{req}")?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line)?;
    let v: Value = serde_json::from_str(&line).context("module reply")?;
    if v.get("ok").and_then(|x| x.as_bool()) == Some(true) {
        Ok(v.get("data").cloned().unwrap_or(Value::Null))
    } else {
        bail!("{}", v.get("error").and_then(|e| e.as_str()).unwrap_or("?"))
    }
}

#[allow(dead_code)]
pub fn ping() -> bool {
    request(json!({"cmd": "ping"})).is_ok()
}

#[cfg(not(windows))]
fn pgrep(name: &str) -> bool {
    Command::new("pgrep").args(["-x", name]).stdout(Stdio::null()).status().map(|s| s.success()).unwrap_or(false)
}

pub fn fm_running() -> bool {
    #[cfg(windows)]
    {
        use std::{sync::Mutex, time::{Duration, Instant}};
        static RUNNING: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
        let mut cache = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((at, running)) = *cache {
            if at.elapsed() < Duration::from_secs(2) {
                return running;
            }
        }
        let running = fm27_agent::fm_pid().is_some();
        *cache = Some((Instant::now(), running));
        running
    }
    #[cfg(not(windows))]
    {
        pgrep("Football Manager 27")
    }
}

#[cfg(target_os = "macos")]
fn fm_executable() -> Option<PathBuf> {
    let home = std::env::var("HOME").ok()?;
    let p = PathBuf::from(home)
        .join("Library/Application Support/Steam/steamapps/common/Football Manager 27/fm.app/Contents/MacOS/Football Manager 27");
    if p.exists() {
        return Some(p);
    }
    let out = Command::new("mdfind").arg("kMDItemCFBundleIdentifier == 'com.SportsInteractive.FootballManager27'").output().ok()?;
    let app = String::from_utf8_lossy(&out.stdout).lines().next()?.to_string();
    let p = PathBuf::from(app).join("Contents/MacOS/Football Manager 27");
    p.exists().then_some(p)
}

/// De module: naast het programma (in de .app) of in target/release (ontwikkeling).
#[cfg(target_os = "macos")]
fn agent_source() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for c in [
        dir.join("libfm27_agent.dylib"),
        dir.join("../Resources/libfm27_agent.dylib"),
        dir.join("../release/libfm27_agent.dylib"),
    ] {
        if c.exists() {
            return Some(c);
        }
    }
    None
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn start_fm() -> Result<String> {
    bail!("{}", crate::t!("Live-functies zijn niet beschikbaar op dit systeem.", "Live features are not available on this system.", "Os recursos ao vivo não estão disponíveis neste sistema."))
}

/// Windows: FM27 gewoon via Steam starten; de app leest het proces van buitenaf.
#[cfg(windows)]
pub fn start_fm() -> Result<String> {
    use std::os::windows::process::CommandExt;
    if fm_running() {
        return Ok(crate::t!("FM27 draait al. Laad je save; de app verbindt vanzelf.", "FM27 is already running. Load your save; the app connects automatically.", "O FM27 já está aberto. Carregue seu save; o app conecta sozinho.").into());
    }
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    Command::new("cmd")
        .args(["/C", "start", "", &format!("steam://rungameid/{STEAM_APP_ID}")])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(crate::t!(
        "FM27 wordt gestart via Steam. Laad je save; de app verbindt vanzelf.",
        "FM27 is starting through Steam. Load your save; the app connects automatically.", "O FM27 está iniciando pela Steam. Carregue seu save; o app conecta sozinho."
    )
    .into())
}

/// Start de lokaal geïnstalleerde pc-editie via het startmenu-item van het pakket.
/// De pakketfamilie is stabiel tussen updates. Het pad en de app-id hoeven dat niet te zijn.
#[cfg(windows)]
pub fn start_game_pass() -> Result<String> {
    use windows::Management::Deployment::PackageManager;
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
    use windows::core::HSTRING;
    if fm_running() {
        return Ok(crate::t!("FM27 draait al. Laad je save.", "FM27 is already running. Load your save.", "O FM27 já está aberto. Carregue o save.").into());
    }
    const FAMILY: &str = "SportsInteractive.FootballManager27_5w3tn6tb6stnm";
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let launch = || -> windows::core::Result<bool> {
        let packages = PackageManager::new()?.FindPackagesByUserSecurityIdPackageFamilyName(
            &HSTRING::new(), &HSTRING::from(FAMILY),
        )?;
        for package in packages {
            let entries = package.GetAppListEntriesAsync()?.join()?;
            if entries.Size()? == 1 {
                return entries.GetAt(0)?.LaunchAsync()?.join();
            }
        }
        Ok(false)
    };
    let result = launch();
    unsafe { RoUninitialize() };
    if result.unwrap_or(false) {
        Ok(crate::t!("Game Pass gestart. Laad je save.", "Game Pass launched. Load your save.", "Game Pass iniciado. Carregue o save.").into())
    } else {
        anyhow::bail!("{}", crate::t!(
            "Start de geïnstalleerde pc-versie van FM27 in de Xbox-app en laad je save. Cloud Gaming wordt niet ondersteund.",
            "Start the installed PC edition of FM27 in the Xbox app and load a save. Cloud Gaming is unsupported.", "Abra o FM27 instalado no PC pelo app Xbox e carregue o save. Jogos na nuvem não são compatíveis."))
    }
}

/// Start FM27 met de module. FM mag nog niet draaien; Steam moet open en ingelogd zijn.
#[cfg(target_os = "macos")]
pub fn start_fm() -> Result<String> {
    if fm_running() {
        bail!("{}", crate::t!("FM27 draait al. Sla je spel op, sluit FM27 en probeer opnieuw.", "FM27 is already running. Save your game, quit FM27 and try again.", "O FM27 já está aberto. Salve o jogo, feche o FM27 e tente de novo."));
    }
    let exe = fm_executable().ok_or_else(|| anyhow!("Football Manager 27 not found"))?;
    let src = agent_source().ok_or_else(|| anyhow!("libfm27_agent.dylib not found next to the app"))?;
    std::fs::create_dir_all(crate::data_dir())?;
    // Laad de ondertekende module direct uit de bundel. Nooit een mogelijk nog geladen
    // bibliotheek overschrijven bij twee snelle startpogingen.
    let src = src.canonicalize().context("FM27 module")?;
    let _ = std::fs::remove_file(socket_path());

    if !pgrep("steam_osx") {
        if !Command::new("open").args(["-g", "-a", "Steam"]).status()?.success() {
            bail!("{}", crate::t!("Open Steam en log in.", "Open Steam and sign in.", "Abra a Steam e entre na conta."));
        }
        for _ in 0..90 {
            if pgrep("steam_osx") {
                break;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        std::thread::sleep(Duration::from_secs(8)); // inloggen
    }
    if !pgrep("steam_osx") || fm_running() {
        bail!("{}", crate::t!("Controleer of Steam draait en FM27 afgesloten is.", "Check that Steam is running and FM27 is closed.", "Confira se a Steam está aberta e o FM27 está fechado."));
    }
    let mut log = std::fs::File::create(crate::data_dir().join("launch.log"))?;
    writeln!(log, "FM27 Trainer {} · {} · starting FM via Steam", env!("CARGO_PKG_VERSION"), std::env::consts::ARCH)?;
    let mut child = Command::new(&exe)
        .env("DYLD_INSERT_LIBRARIES", &src)
        .env("SteamAppId", STEAM_APP_ID)
        .env("SteamGameId", STEAM_APP_ID)
        .current_dir(exe.parent().unwrap_or(&exe))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log.try_clone()?)
        .process_group(0)
        .spawn()
        .context("start FM27")?;
    // Een geslaagde spawn zegt niets over dyld of Steam. Wacht tot de module luistert.
    let mut ready = false;
    for _ in 0..120 {
        if let Some(status) = child.try_wait()? {
            let _ = writeln!(log, "FM exited before module handshake: {status}");
            bail!("{}", crate::t!(
                format!("FM27 stopte tijdens het starten ({status}). Controleer Steam en open launch.log via Instellingen → Open app-map."),
                format!("FM27 exited during launch ({status}). Check Steam and open launch.log in Settings → Open app folder.")
            ));
        }
        if socket_path().exists()
            && let Ok(reply) = request_timeout(json!({"cmd":"hello"}), Duration::from_millis(500))
            && reply["version"] == env!("CARGO_PKG_VERSION") && reply["pid"] == child.id()
        {
            ready = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let _ = writeln!(log, "Module handshake: {}", if ready { "ok" } else { "timeout" });
    std::thread::spawn(move || {
        if let Ok(status) = child.wait() { let _ = writeln!(log, "FM exited: {status}"); }
    });
    if !ready {
        bail!("{}", crate::t!("FM27 draait, maar de module reageert niet. Zie launch.log in de app-map.", "FM27 is running but the module did not respond. See launch.log in the app folder.", "O FM27 está aberto, mas o módulo não respondeu. Veja launch.log na pasta do app."));
    }
    Ok(crate::t!(
        "FM27 wordt gestart met de module. Laad je save; de app verbindt vanzelf.",
        "FM27 is starting with the module. Load your save; the app connects automatically.", "O FM27 está iniciando com o módulo. Carregue seu save; o app conecta sozinho."
    )
    .into())
}

/// Kopie van de nieuwste save(s) naar ~/Documents/FM27 Trainer/backups.
pub fn backup_saves() -> Result<PathBuf> {
    let games = crate::fm_user_dir().join("games");
    let mut saves: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(&games)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("fm")))
        .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
        .collect();
    if saves.is_empty() {
        anyhow::bail!("{} {}", crate::t!("Geen lokale saves gevonden in", "No local saves found in", "Nenhum save local em"), games.display());
    }
    saves.sort_by(|a, b| b.0.cmp(&a.0));
    let dir = crate::export::output_dir().join("backups").join(chrono::Local::now().format("%Y-%m-%d %H.%M.%S%.3f").to_string());
    std::fs::create_dir_all(&dir)?;
    for (_, p) in saves.iter().take(2) {
        std::fs::copy(p, dir.join(p.file_name().unwrap_or_default()))?;
    }
    Ok(dir)
}
