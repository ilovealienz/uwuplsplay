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
                "uwuplsplay v{}\n\nDrop a .uwuplsplay file on this executable, or open a uwupls: link, to play it in mpv.\n\nRun with --config to configure settings.",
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
        "--install" | "--uninstall" => {
            dialog::info(
                "uwuplsplay",
                "Installation is handled by install.sh (Linux) or install.bat (Windows), included alongside the binary in the release download. Run that script to install or uninstall the .uwuplsplay and uwupls: handlers.",
            );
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
                    println!("  run install.sh (from the release download) to register the .uwuplsplay and uwupls: handlers");
                    println!("  run 'uwuplsplay --config' to configure settings");
                    println!();
                }
                config_screen();
            }
        }
    }

    let raw = &args[1];

    // Some file managers invoke %u handlers with a file:// URI even for local
    // files, so normalize that down to a plain path before checking extensions.
    let normalized = if raw.to_lowercase().starts_with("file://") {
        percent_decode(&raw[7..])
    } else {
        raw.clone()
    };

    let is_file = normalized.to_lowercase().ends_with(".uwuplsplay");

    let url = if is_file {
        // Retry reading — browser may trigger handler before file is fully written
        let mut content = String::new();
        let mut ok = false;
        for attempt in 0..5 {
            if attempt > 0 {
                thread::sleep(Duration::from_millis(200));
            }
            if let Ok(s) = fs::read_to_string(&normalized) {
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
    } else if raw.to_lowercase().starts_with("uwupls:") {
        // uwupls:https://example.com/stream.m3u8
        // (some browsers add a `//` after the scheme, e.g. uwupls://https%3A%2F%2F...)
        let rest = &raw[7..];
        let rest = rest.strip_prefix("//").unwrap_or(rest);
        percent_decode(rest)
    } else {
        normalized.clone()
    };

    if !url.starts_with("http") {
        dialog::error("uwuplsplay", &format!("Not a valid URL:\n{}", url));
        return;
    }

    match play(&url) {
        Ok(()) => {
            if is_file && config::load().auto_delete {
                let _ = fs::remove_file(&normalized);
            }
        }
        Err(e) => {
            dialog::error("uwuplsplay", &format!("Failed to play stream:\n{}", e));
        }
    }
}

/// Decode percent-encoded sequences (e.g. from a uwupls: URI passed by a browser).
/// Falls back to the original string if the decoded bytes aren't valid UTF-8.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push(h * 16 + l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_percent_encoded_url() {
        let encoded = "https%3A%2F%2Fexample.com%2Fstream.m3u8%3Ftoken%3Dabc%26x%3D1";
        let decoded = percent_decode(encoded);
        assert_eq!(decoded, "https://example.com/stream.m3u8?token=abc&x=1");
    }

    #[test]
    fn passes_through_plain_url() {
        let plain = "https://example.com/stream.m3u8";
        assert_eq!(percent_decode(plain), plain);
    }

    #[test]
    fn handles_trailing_percent_gracefully() {
        assert_eq!(percent_decode("foo%"), "foo%");
        assert_eq!(percent_decode("foo%4"), "foo%4");
        assert_eq!(percent_decode("foo%zz"), "foo%zz");
    }
}
