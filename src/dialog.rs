pub fn info(title: &str, msg: &str) {
    #[cfg(windows)]
    win_msgbox(title, msg, 0x40);
    #[cfg(not(windows))]
    eprintln!("[{}] {}", title, msg);
}

pub fn error(title: &str, msg: &str) {
    #[cfg(windows)]
    win_msgbox(title, msg, 0x10);
    #[cfg(not(windows))]
    eprintln!("[{}] error: {}", title, msg);
}

/// Returns Some(true) for Yes, Some(false) for No, None for Cancel
pub fn ask_yes_no(title: &str, msg: &str) -> Option<bool> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use winapi::um::winuser::MessageBoxW;
        let t: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
        let m: Vec<u16> = OsStr::new(msg).encode_wide().chain(Some(0)).collect();
        let ret = unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                m.as_ptr(),
                t.as_ptr(),
                0x00000003 | 0x00000020, // MB_YESNOCANCEL | MB_ICONQUESTION
            )
        };
        match ret {
            6 => Some(true),  // Yes
            7 => Some(false), // No
            _ => None,        // Cancel
        }
    }
    #[cfg(not(windows))]
    {
        use std::io::{self, BufRead, Write};
        println!("{}: {}", title, msg);
        print!("y/n: ");
        io::stdout().flush().ok();
        let line = io::stdin().lock().lines().next()?.ok()?;
        match line.trim().to_lowercase().as_str() {
            "y" | "yes" => Some(true),
            "n" | "no"  => Some(false),
            _ => None,
        }
    }
}

pub fn ask_mpv_path() -> Option<String> {
    #[cfg(windows)]
    return win_file_picker();

    #[cfg(not(windows))]
    {
        use std::io::{self, BufRead, Write};
        print!("enter path to mpv binary: ");
        io::stdout().flush().ok();
        let stdin = io::stdin();
        let line = stdin.lock().lines().next()?.ok()?;
        let p = line.trim().to_string();
        if p.is_empty() { None } else { Some(p) }
    }
}

// ── Windows ───────────────────────────────────────────────────────────────────

#[cfg(windows)]
fn win_msgbox(title: &str, msg: &str, flags: u32) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use winapi::um::winuser::MessageBoxW;
    let t: Vec<u16> = OsStr::new(title).encode_wide().chain(Some(0)).collect();
    let m: Vec<u16> = OsStr::new(msg).encode_wide().chain(Some(0)).collect();
    unsafe { MessageBoxW(std::ptr::null_mut(), m.as_ptr(), t.as_ptr(), flags); }
}

#[cfg(windows)]
fn win_file_picker() -> Option<String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use winapi::um::commdlg::{GetOpenFileNameW, OPENFILENAMEW};
    use winapi::shared::minwindef::MAX_PATH;

    let filter_str = "mpv.exe\0mpv.exe\0All Files\0*.*\0\0";
    let filter_w: Vec<u16> = OsStr::new(filter_str).encode_wide().collect();
    let title_w: Vec<u16> = OsStr::new("Locate mpv\0").encode_wide().collect();
    let mut buf = vec![0u16; MAX_PATH];

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.lpstrFilter = filter_w.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrTitle = title_w.as_ptr();
    ofn.Flags = 0x00000800 | 0x00001000;

    let ret = unsafe { GetOpenFileNameW(&mut ofn) };
    if ret == 0 { return None; }

    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}
