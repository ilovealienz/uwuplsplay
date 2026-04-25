#![cfg_attr(windows, windows_subsystem = "windows")]

mod config;
mod ipc;
mod dialog;

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        dialog::info(
            "uwuplsplay",
            &format!(
                "uwuplsplay v{}\n\nDrop a .uwuplsplay file on this executable to open in mpv.\n\nRun with --config to configure settings.",
                VERSION
            ),
        );
        return;
    }

    match args[1].as_str() {
        "--version" | "-v" => {
            dialog::info("uwuplsplay", &format!("uwuplsplay v{}", VERSION));
            return;
        }
        "--config" => {
            config_screen();
            return;
        }
        "--install" => {
            #[cfg(not(windows))]
            linux_install();
            #[cfg(windows)]
            dialog::info("uwuplsplay", "Installation is handled manually on Windows.
See README for instructions.");
            return;
        }
        "--uninstall" => {
            #[cfg(not(windows))]
            linux_uninstall();
            #[cfg(windows)]
            dialog::info("uwuplsplay", "Uninstallation is handled manually on Windows.");
            return;
        }
        _ => {
            // First run — config file doesn't exist yet, run setup before playing
            if !config::config_dir().join("config.json").exists() {
                #[cfg(not(windows))]
                {
                    println!();
                    println!("  uwuplsplay — first run");
                    println!();
                    println!("  run 'uwuplsplay --install' to register .uwuplsplay file association");
                    println!("  run 'uwuplsplay --config' to configure settings");
                    println!();
                }
                config_screen();
            }
        }
    }

    let input = &args[1];
    let is_file = input.to_lowercase().ends_with(".uwuplsplay");

    let url = if is_file {
        // Retry reading — browser may trigger handler before file is fully written
        let mut content = String::new();
        let mut ok = false;
        for attempt in 0..5 {
            if attempt > 0 {
                thread::sleep(Duration::from_millis(200));
            }
            if let Ok(s) = fs::read_to_string(input) {
                let t = s.trim().to_string();
                if !t.is_empty() {
                    content = t;
                    ok = true;
                    break;
                }
            }
        }
        if !ok {
            dialog::error("uwuplsplay", "Could not read .uwuplsplay file.");
            return;
        }
        content
    } else {
        input.clone()
    };

    if !url.starts_with("http") {
        dialog::error("uwuplsplay", &format!("Not a valid URL:\n{}", url));
        return;
    }

    match play(&url) {
        Ok(()) => {
            if is_file && config::load().auto_delete {
                let _ = fs::remove_file(input);
            }
        }
        Err(e) => {
            dialog::error("uwuplsplay", &format!("Failed to play stream:\n{}", e));
        }
    }
}

#[cfg(not(windows))]
fn linux_install() {
    use std::fs;
    use std::io::{self, Write};
    use std::process::Command;

    let exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "uwuplsplay".to_string());

    println!();
    println!("  uwuplsplay — install");
    println!();
    println!("  this will:");
    println!("  1. create ~/.local/share/applications/uwuplsplay.desktop");
    println!("  2. register .uwuplsplay mime type");
    println!("  3. set uwuplsplay as the default handler");
    println!();
    println!("  using binary: {}", exe);
    println!();
    print!("  continue? [y/N]: ");
    io::stdout().flush().ok();

    let mut input = String::new();
    io::stdin().read_line(&mut input).ok();
    if input.trim().to_lowercase() != "y" {
        println!("  cancelled.");
        return;
    }

    // Create applications dir
    let apps_dir = dirs_home().join(".local/share/applications");
    fs::create_dir_all(&apps_dir).ok();

    // Write desktop file
    let desktop = format!(
        "[Desktop Entry]
Name=uwuplsplay
Exec={} %f
MimeType=application/x-uwuplsplay;
Type=Application
NoDisplay=true
",
        exe
    );
    let desktop_path = apps_dir.join("uwuplsplay.desktop");
    fs::write(&desktop_path, desktop).ok();
    println!("  ✓ created {:?}", desktop_path);

    // Create custom mime type definition so .uwuplsplay isn't treated as text/plain
    let mime_dir = dirs_home().join(".local/share/mime/packages");
    fs::create_dir_all(&mime_dir).ok();
    let mime_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-uwuplsplay">
    <comment>uwuplsplay stream link</comment>
    <glob pattern="*.uwuplsplay"/>
  </mime-type>
</mime-info>"#;
    let mime_path = mime_dir.join("uwuplsplay.xml");
    fs::write(&mime_path, mime_xml).ok();
    println!("  ✓ created mime type definition");

    // Update mime database
    Command::new("update-mime-database")
        .arg(dirs_home().join(".local/share/mime").to_str().unwrap_or(""))
        .status()
        .ok();
    println!("  ✓ updated mime database");

    // Register default handler
    Command::new("xdg-mime")
        .args(["default", "uwuplsplay.desktop", "application/x-uwuplsplay"])
        .status()
        .ok();
    println!("  ✓ registered mime type");

    // Update desktop database
    Command::new("update-desktop-database")
        .arg(apps_dir.to_str().unwrap_or(""))
        .status()
        .ok();
    println!("  ✓ updated desktop database");

    println!();
    println!("  done! .uwuplsplay files will now open with uwuplsplay.");
    println!();
}

#[cfg(not(windows))]
fn dirs_home() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".to_string()))
}

#[cfg(not(windows))]
fn linux_uninstall() {
    use std::fs;
    use std::io::{self, Write};
    use std::process::Command;

    println!();
    println!("  uwuplsplay — uninstall");
    println!();
    println!("  this will:");
    println!("  1. remove ~/.local/share/applications/uwuplsplay.desktop");
    println!("  2. remove .uwuplsplay mime type association");
    println!("  3. remove config from ~/.config/uwuplsplay/");
    println!();
    print!("  continue? [y/N]: ");
    io::stdout().flush().ok();

    let mut input = String::new();
    io::stdin().read_line(&mut input).ok();
    if input.trim().to_lowercase() != "y" {
        println!("  cancelled.");
        return;
    }

    // Remove mime type definition
    let mime_path = dirs_home().join(".local/share/mime/packages/uwuplsplay.xml");
    if mime_path.exists() {
        fs::remove_file(&mime_path).ok();
        println!("  ✓ removed mime type definition");
        Command::new("update-mime-database")
            .arg(dirs_home().join(".local/share/mime").to_str().unwrap_or(""))
            .status()
            .ok();
    }

    // Remove desktop file
    let desktop_path = dirs_home().join(".local/share/applications/uwuplsplay.desktop");
    if desktop_path.exists() {
        fs::remove_file(&desktop_path).ok();
        println!("  ✓ removed {:?}", desktop_path);
    } else {
        println!("  – desktop file not found, skipping");
    }

    // Remove mime association from mimeapps.list
    let mimeapps = dirs_home().join(".config/mimeapps.list");
    if mimeapps.exists() {
        if let Ok(content) = fs::read_to_string(&mimeapps) {
            let filtered: String = content
                .lines()
                .filter(|l| !l.contains("uwuplsplay") && !l.contains("x-uwuplsplay"))
                .map(|l| format!("{}
", l))
                .collect();
            fs::write(&mimeapps, filtered).ok();
            println!("  ✓ removed mime association from mimeapps.list");
        }
    }

    // Update desktop database
    let apps_dir = dirs_home().join(".local/share/applications");
    Command::new("update-desktop-database")
        .arg(apps_dir.to_str().unwrap_or(""))
        .status()
        .ok();
    println!("  ✓ updated desktop database");

    // Remove config directory
    let cfg_dir = config::config_dir();
    if cfg_dir.exists() {
        fs::remove_dir_all(&cfg_dir).ok();
        println!("  ✓ removed config {:?}", cfg_dir);
    } else {
        println!("  – config directory not found, skipping");
    }

    println!();
    println!("  done! uwuplsplay has been uninstalled.");
    println!("  the binary itself was not removed — delete it manually if needed.");
    println!();
}

fn config_screen() {
    use std::io::{self, BufRead, Write};

    let mut cfg = config::load();
    // On Windows we're a GUI app with no console — always use dialogs
    let has_tty = cfg!(not(windows)) && std::env::var("TERM").is_ok();

    if has_tty {
        // Terminal config screen
        loop {
            let mpv_str = if cfg.mpv_path.is_empty() { "auto-detect".to_string() } else { cfg.mpv_path.clone() };
            let auto_str = if cfg.auto_delete { "yes" } else { "no" };

            println!();
            println!("  uwuplsplay config");
            println!();
            println!("  [1]  mpv path        {}", mpv_str);
            println!("  [2]  auto-delete     {}", auto_str);
            println!();
            println!("  [0]  save and exit");
            println!();
            print!("  > ");
            io::stdout().flush().ok();

            let mut line = String::new();
            io::stdin().lock().read_line(&mut line).ok();

            match line.trim() {
                "1" => {
                    print!("  path (empty to keep current): ");
                    io::stdout().flush().ok();
                    let mut p = String::new();
                    io::stdin().lock().read_line(&mut p).ok();
                    let p = p.trim().to_string();
                    if !p.is_empty() {
                        cfg.mpv_path = p;
                        config::save(&cfg);
                        println!("  saved.");
                    }
                }
                "2" => {
                    cfg.auto_delete = !cfg.auto_delete;
                    config::save(&cfg);
                    println!("  auto-delete: {}", if cfg.auto_delete { "yes" } else { "no" });
                }
                _ => break,
            }
        }
        println!("  done.");
    } else {
        // No terminal — use dialogs (Windows or launched from file manager)
        let mpv_str = if cfg.mpv_path.is_empty() { "auto-detect".to_string() } else { cfg.mpv_path.clone() };
        dialog::info(
            "uwuplsplay — config (1/2)",
            &format!("mpv path

Current: {}

Click OK to choose mpv, or Cancel to keep current.", mpv_str),
        );
        if let Some(p) = dialog::ask_mpv_path() {
            cfg.mpv_path = p;
            config::save(&cfg);
        }

        let auto_str = if cfg.auto_delete { "YES (on)" } else { "NO (off)" };
        if let Some(yes) = dialog::ask_yes_no(
            "uwuplsplay — config (2/2)",
            &format!("Auto-delete .uwuplsplay files after playing?

Current: {}

Yes = enable   No = disable", auto_str),
        ) {
            cfg.auto_delete = yes;
            config::save(&cfg);
        }

        dialog::info("uwuplsplay", "Settings saved.");
    }
}

fn play(url: &str) -> Result<(), String> {
    if ipc::alive() {
        if ipc::loadfile(url) {
            return Ok(());
        }
    }
    let cfg = config::load();
    let mpv = get_mpv_path(&cfg)?;
    launch_mpv(&mpv, url)
}

fn get_mpv_path(cfg: &config::Config) -> Result<String, String> {
    if !cfg.mpv_path.is_empty() && Path::new(&cfg.mpv_path).exists() {
        return Ok(cfg.mpv_path.clone());
    }
    if let Some(p) = detect_mpv() {
        let mut c = cfg.clone();
        c.mpv_path = p.clone();
        config::save(&c);
        return Ok(p);
    }
    dialog::info("uwuplsplay — setup", "mpv not found. Please locate mpv on your system.");
    match dialog::ask_mpv_path() {
        Some(p) => {
            let mut c = cfg.clone();
            c.mpv_path = p.clone();
            config::save(&c);
            Ok(p)
        }
        None => Err("mpv not configured".to_string()),
    }
}

fn detect_mpv() -> Option<String> {
    let name = if cfg!(windows) { "mpv.exe" } else { "mpv" };
    if let Ok(p) = which(name) {
        return Some(p);
    }
    #[cfg(windows)]
    {
        for c in &[
            r"C:\Program Files\mpv\mpv.exe",
            r"C:\Program Files (x86)\mpv\mpv.exe",
        ] {
            if Path::new(c).exists() {
                return Some(c.to_string());
            }
        }
        if let Ok(appdata) = env::var("APPDATA") {
            let p = format!(r"{}\mpv\mpv.exe", appdata);
            if Path::new(&p).exists() {
                return Some(p);
            }
        }
    }
    #[cfg(not(windows))]
    {
        for c in &["/usr/bin/mpv", "/usr/local/bin/mpv", "/snap/bin/mpv"] {
            if Path::new(c).exists() {
                return Some(c.to_string());
            }
        }
    }
    None
}

fn which(name: &str) -> Result<String, ()> {
    let cmd = if cfg!(windows) { "where" } else { "which" };
    let out = Command::new(cmd).arg(name).output().map_err(|_| ())?;
    if out.status.success() {
        let s = String::from_utf8_lossy(&out.stdout);
        let p = s.lines().next().unwrap_or("").trim().to_string();
        if !p.is_empty() {
            return Ok(p);
        }
    }
    Err(())
}

fn launch_mpv(mpv_path: &str, url: &str) -> Result<(), String> {
    #[cfg(not(windows))]
    let _ = fs::remove_file(ipc::socket_path());

    let mut cmd = Command::new(mpv_path);
    cmd.args([
        url,
        "--idle=yes",
        "--force-window=yes",
        "--really-quiet",
        &format!("--input-ipc-server={}", ipc::socket_path()),
    ]);

    // On Windows, detach mpv from our process so it keeps running after we exit
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x00000008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }

    cmd.spawn()
        .map_err(|e| format!("failed to launch mpv: {}", e))?;

    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if ipc::alive() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err("mpv started but socket never appeared".to_string())
}
