use std::io::Write;

pub fn socket_path() -> &'static str {
    #[cfg(windows)]
    return r"\\.\pipe\stremio-cliuwu";
    #[cfg(not(windows))]
    return "/tmp/stremio-cliuwu.sock";
}

pub fn alive() -> bool {
    connect().is_some()
}

pub fn loadfile(url: &str) -> bool {
    let Some(mut conn) = connect() else {
        return false;
    };
    let msg = format!(
        "{{\"command\":[\"loadfile\",\"{}\",\"append-play\"],\"request_id\":1}}\n",
        url.replace('"', "\\\"")
    );
    // Fire and forget — don't hold the socket open waiting for response
    // as mpv handles one connection at a time
    conn.write_all(msg.as_bytes()).is_ok()
}

// ── Unix ──────────────────────────────────────────────────────────────────────

#[cfg(not(windows))]
fn connect() -> Option<std::os::unix::net::UnixStream> {
    use std::os::unix::net::UnixStream;
    use std::time::Duration;
    UnixStream::connect(socket_path())
        .ok()
        .and_then(|s| {
            s.set_read_timeout(Some(Duration::from_millis(1500))).ok()?;
            s.set_write_timeout(Some(Duration::from_millis(1500))).ok()?;
            Some(s)
        })
}

// ── Windows named pipe ────────────────────────────────────────────────────────
// https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-client
//
// - Share mode must be 0 for named pipes
// - On ERROR_PIPE_BUSY, call WaitNamedPipe then retry
// - On any other error, pipe doesn't exist

#[cfg(windows)]
fn connect() -> Option<WindowsPipe> {
    WindowsPipe::open(socket_path())
}

#[cfg(windows)]
pub struct WindowsPipe {
    handle: winapi::um::winnt::HANDLE,
}

#[cfg(windows)]
impl WindowsPipe {
    pub fn open(path: &str) -> Option<Self> {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use winapi::um::fileapi::{CreateFileW, OPEN_EXISTING};
        use winapi::um::handleapi::INVALID_HANDLE_VALUE;
        use winapi::um::winnt::{GENERIC_READ, GENERIC_WRITE};
        use winapi::um::namedpipeapi::WaitNamedPipeW;
        use winapi::shared::winerror::ERROR_PIPE_BUSY;
        use winapi::um::errhandlingapi::GetLastError;

        let wide: Vec<u16> = OsStr::new(path)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        loop {
            let handle = unsafe {
                CreateFileW(
                    wide.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    0,
                    std::ptr::null_mut(),
                    OPEN_EXISTING,
                    0,
                    std::ptr::null_mut(),
                )
            };

            if handle != INVALID_HANDLE_VALUE {
                return Some(WindowsPipe { handle });
            }

            let err = unsafe { GetLastError() };
            if err != ERROR_PIPE_BUSY {
                return None;
            }

            let ok = unsafe { WaitNamedPipeW(wide.as_ptr(), 2000) };
            if ok == 0 {
                return None;
            }
        }
    }
}

#[cfg(windows)]
impl Write for WindowsPipe {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        use winapi::um::fileapi::WriteFile;
        let mut written: u32 = 0;
        let ok = unsafe {
            WriteFile(
                self.handle,
                buf.as_ptr() as *const _,
                buf.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        if ok != 0 {
            Ok(written as usize)
        } else {
            Err(std::io::Error::last_os_error())
        }
    }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}

#[cfg(windows)]
impl Drop for WindowsPipe {
    fn drop(&mut self) {
        use winapi::um::handleapi::CloseHandle;
        unsafe { CloseHandle(self.handle); }
    }
}
