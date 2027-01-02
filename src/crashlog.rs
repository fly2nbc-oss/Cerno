//! What is left behind when Cerno ends badly, in the data folder:
//!
//! - `crash.log`: every panic, with thread, place and version, and on Windows every crash in
//!   native code (a graphics driver, ONNX Runtime, GStreamer) with its exception code and the
//!   DLL it happened in; on Linux the fatal signal. Release builds have no console, so without
//!   it the message of a crash is lost.
//! - `cerno.log`: the log of this run (`cerno.previous.log` the one before – after a crash the
//!   one that matters). Windows' release build has no standard error: it is pointed at the file,
//!   so the standard library's own last words (a stack overflow) land there too.
//! - `sessions/<pid>.run`: held locked while Cerno runs and deleted at a clean exit. One that
//!   can be locked at the next start belonged to a run that ended badly; what it noted (the
//!   aesthetics models on the graphics card, the last panic) is `last_run`.
//!
//! Only messages are written – no photo names beyond what a message itself carries; the log
//! names the folders and photos opened. Nothing leaves the computer.

use std::fs::{self, File, OpenOptions};
use std::io::{Read as _, Write as _};
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// A longer log starts over: only the latest panics matter.
const MAX_BYTES: u64 = 50 * 1024;
/// One run's log stops growing here (a run over 100 000 photos logs a few MB).
const LOG_MAX_BYTES: u64 = 20 << 20;
/// What a run notes in its session file.
const NOTE_GPU: &str = "gpu";
const NOTE_PANIC: &str = "panic ";
const NOTE_FATAL: &str = "fatal ";

/// How the run before this one ended badly – the session file it left.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LastRun {
    /// The aesthetics models ran on the graphics card.
    pub gpu: bool,
    /// The last panic or native crash it noted, one line.
    pub crash: Option<String>,
}

static LAST_RUN: OnceLock<LastRun> = OnceLock::new();
/// This run's session file, locked while it lives.
static SESSION: Mutex<Option<(File, PathBuf)>> = Mutex::new(None);
static GPU_NOTED: AtomicBool = AtomicBool::new(false);

/// A run before this one that ended without its clean exit, if any (`None` in tests and in
/// the helper processes).
pub fn last_run() -> Option<&'static LastRun> {
    LAST_RUN.get()
}

/// Logging, the panic hook and – for Cerno itself, not its helpers (`--frames`) – the log file,
/// the native crash handler and the session file. First in `main`, after GStreamer's
/// environment.
pub fn install(helper: bool) {
    let dir = crate::paths::data_dir().ok();
    let mut logger =
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"));
    logger.format_timestamp_millis();
    if let (Some(dir), false) = (&dir, helper)
        && let Some(file) = open_log(dir)
    {
        let echo = !native::stderr_to(&file);
        logger.target(env_logger::Target::Pipe(Box::new(LogFile {
            file,
            left: LOG_MAX_BYTES,
            echo,
        })));
    }
    logger.init();
    let Some(dir) = dir else {
        return;
    };
    let path = dir.join("crash.log");
    if !helper {
        native::install(&path);
        match start_session(&dir.join("sessions")) {
            Ok(Some(last)) => {
                log::warn!("the last run ended badly: {last:?}");
                let _ = LAST_RUN.set(last);
            }
            Ok(None) => {}
            Err(err) => log::warn!("session file: {err}"),
        }
    }
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let entry = entry(info);
        let _ = append(&path, &entry);
        note(&format!("{NOTE_PANIC}{}", entry.trim_end()));
        default(info);
    }));
}

/// The run ends as it should: its session file goes. Last in `on_exit`.
pub fn clean_exit() {
    let session = crate::sync::lock(&SESSION).take();
    if let Some((file, path)) = session {
        native::session_closed();
        drop(file);
        let _ = fs::remove_file(path);
    }
}

/// The aesthetics models run on the graphics card from now on: a crash in this run names it.
#[cfg_attr(not(any(windows, feature = "webgpu")), allow(dead_code))]
pub fn note_gpu() {
    if !GPU_NOTED.swap(true, Ordering::Relaxed) {
        note(NOTE_GPU);
    }
}

/// The aesthetics models ran on the graphics card in this run.
pub fn gpu_noted() -> bool {
    GPU_NOTED.load(Ordering::Relaxed)
}

/// One line into this run's session file. Never waits: a panic while the file is being
/// written (it can't be, but) notes nothing rather than hanging.
fn note(line: &str) {
    if let Ok(mut session) = SESSION.try_lock()
        && let Some((file, _)) = session.as_mut()
    {
        let _ = writeln!(file, "{}", line.replace(['\n', '\r'], " "));
    }
}

/// Reads and removes the session files of runs that ended badly, then starts this run's.
fn start_session(dir: &Path) -> std::io::Result<Option<LastRun>> {
    fs::create_dir_all(dir)?;
    let mut last: Option<LastRun> = None;
    for entry in fs::read_dir(dir)?.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "run") {
            continue;
        }
        let Ok(mut file) = OpenOptions::new().read(true).write(true).open(&path) else {
            continue;
        };
        // Still locked: another Cerno runs.
        if file.try_lock().is_err() {
            continue;
        }
        let mut text = String::new();
        let _ = file.read_to_string(&mut text);
        drop(file);
        let _ = fs::remove_file(&path);
        let run = parse(&text);
        let known = last.get_or_insert_with(LastRun::default);
        known.gpu |= run.gpu;
        if run.crash.is_some() {
            known.crash = run.crash;
        }
    }
    let path = dir.join(format!("{}.run", std::process::id()));
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&path)?;
    file.try_lock().map_err(std::io::Error::other)?;
    native::session_file(&file);
    *crate::sync::lock(&SESSION) = Some((file, path));
    Ok(last)
}

/// What a session file says: whether the models ran on the card, the last crash.
fn parse(text: &str) -> LastRun {
    let mut run = LastRun::default();
    for line in text.lines() {
        if line == NOTE_GPU {
            run.gpu = true;
        } else if let Some(crash) = line
            .strip_prefix(NOTE_PANIC)
            .or_else(|| line.strip_prefix(NOTE_FATAL))
        {
            // Without the time and version the line starts with (`line`, `crash_prefix`).
            let message = crash.splitn(3, "  ").nth(2).unwrap_or(crash);
            run.crash = Some(message.to_owned());
        }
    }
    run
}

/// This run's log: the last one becomes `cerno.previous.log` (kept as it is while another
/// Cerno still writes it – Windows refuses to rename it then).
fn open_log(dir: &Path) -> Option<File> {
    fs::create_dir_all(dir).ok()?;
    let path = dir.join("cerno.log");
    let _ = fs::rename(&path, dir.join("cerno.previous.log"));
    OpenOptions::new().create(true).append(true).open(path).ok()
}

/// The log file, and standard error too where there is one.
struct LogFile {
    file: File,
    left: u64,
    echo: bool,
}

impl std::io::Write for LogFile {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.echo {
            let _ = std::io::stderr().write_all(buf);
        }
        if self.left > 0 {
            self.left = self.left.saturating_sub(buf.len() as u64);
            self.file.write_all(buf)?;
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()
    }
}

fn entry(info: &PanicHookInfo) -> String {
    let thread = std::thread::current();
    let place = info
        .location()
        .map(|l| format!("{}:{}", l.file(), l.line()))
        .unwrap_or_default();
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    line(
        seconds,
        thread.name().unwrap_or("unnamed"),
        &place,
        info.payload_as_str().unwrap_or("(no message)"),
    )
}

fn line(unix_seconds: u64, thread: &str, place: &str, message: &str) -> String {
    format!(
        "{} UTC  Cerno {}  thread '{thread}' panicked at {place}: {message}\n",
        utc(unix_seconds),
        env!("CARGO_PKG_VERSION"),
    )
}

fn append(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let full = fs::metadata(path).is_ok_and(|m| m.len() > MAX_BYTES);
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(!full)
        .truncate(full)
        .open(path)?;
    file.write_all(text.as_bytes())
}

/// `YYYY-MM-DD HH:MM:SS` for seconds since 1970 (UTC).
fn utc(unix_seconds: u64) -> String {
    let (year, month, day, hour, minute, second) = civil(unix_seconds);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

/// Year, month, day, hour, minute, second (UTC) for seconds since 1970 – without allocating,
/// for the crash handlers too (days to date after Howard Hinnant).
fn civil(unix_seconds: u64) -> (i64, u64, u64, u64, u64, u64) {
    let days = i64::try_from(unix_seconds / 86_400).unwrap_or(0);
    let rest = unix_seconds % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (
        year,
        u64::try_from(month).unwrap_or(1),
        u64::try_from(day).unwrap_or(1),
        rest / 3600,
        rest % 3600 / 60,
        rest % 60,
    )
}

/// A line in a fixed buffer: the crash handlers must not allocate (the heap may be what broke).
struct Line {
    bytes: [u8; 512],
    len: usize,
}

impl Line {
    fn new() -> Self {
        Self {
            bytes: [0; 512],
            len: 0,
        }
    }

    fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

impl std::fmt::Write for Line {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        // Cut short rather than fail; the last byte is kept for the newline.
        let kept = usize::from(s != "\n");
        let room = self.bytes.len().saturating_sub(self.len + kept);
        let take = s.len().min(room);
        self.bytes[self.len..self.len + take].copy_from_slice(&s.as_bytes()[..take]);
        self.len += take;
        Ok(())
    }
}

/// The start of a crash handler's line: time and version.
fn crash_prefix(line: &mut Line, unix_seconds: u64) {
    use std::fmt::Write as _;
    let (year, month, day, hour, minute, second) = civil(unix_seconds);
    let _ = write!(
        line,
        "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC  Cerno {}  ",
        env!("CARGO_PKG_VERSION")
    );
}

/// Crashes outside Rust's panics: Windows' unhandled exceptions.
#[cfg(windows)]
mod native {
    use std::fmt::Write as _;
    use std::fs::{File, OpenOptions};
    use std::io::Write as _;
    use std::mem::ManuallyDrop;
    use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, IntoRawHandle as _};
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

    use windows::Win32::Foundation::{HANDLE, HMODULE};
    use windows::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE, SetStdHandle};
    use windows::Win32::System::Diagnostics::Debug::{
        EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS, SetUnhandledExceptionFilter,
    };
    use windows::Win32::System::LibraryLoader::{
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
        GetModuleFileNameW, GetModuleHandleExW,
    };
    use windows::core::PCWSTR;

    use super::{Line, NOTE_FATAL, crash_prefix};

    static CRASH_LOG: AtomicIsize = AtomicIsize::new(0);
    static SESSION: AtomicIsize = AtomicIsize::new(0);
    static ONCE: AtomicBool = AtomicBool::new(false);

    pub fn install(path: &Path) {
        let Ok(file) = OpenOptions::new().create(true).append(true).open(path) else {
            return;
        };
        // Kept open to the process end: the handler can't open files.
        CRASH_LOG.store(file.into_raw_handle() as isize, Ordering::SeqCst);
        // SAFETY: registers a function that only formats into a buffer on its stack and writes
        // to handles kept open; it lets the crash go on as before (continue search).
        unsafe {
            SetUnhandledExceptionFilter(Some(filter));
        }
    }

    pub fn session_file(file: &File) {
        SESSION.store(file.as_raw_handle() as isize, Ordering::SeqCst);
    }

    pub fn session_closed() {
        SESSION.store(0, Ordering::SeqCst);
    }

    /// Without a standard error (the release build started from Explorer), it becomes the log
    /// file. `true`: it did.
    pub fn stderr_to(file: &File) -> bool {
        // SAFETY: reads the process's standard handle.
        let there = unsafe { GetStdHandle(STD_ERROR_HANDLE) }
            .is_ok_and(|handle| !handle.is_invalid() && !handle.0.is_null());
        if there {
            return false;
        }
        let Ok(copy) = file.try_clone() else {
            return false;
        };
        // SAFETY: a handle of our own, open to the process end.
        unsafe { SetStdHandle(STD_ERROR_HANDLE, HANDLE(copy.into_raw_handle())) }.is_ok()
    }

    /// What an exception code usually means, for the people reading `crash.log`.
    fn meaning(code: u32) -> &'static str {
        match code {
            0xC000_0005 => " (access violation)",
            0xC06D_007E => " (a DLL is missing)",
            0xC06D_007F => " (a DLL lacks a function)",
            0xC000_00FD => " (stack overflow)",
            0xC000_0409 => " (stack buffer overrun)",
            0xC000_001D => " (illegal instruction)",
            0xC000_0017 => " (out of memory)",
            0xE06D_7363 => " (C++ exception)",
            _ => "",
        }
    }

    unsafe extern "system" fn filter(info: *const EXCEPTION_POINTERS) -> i32 {
        if ONCE.swap(true, Ordering::SeqCst) {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        // SAFETY: Windows passes valid pointers, or none.
        let record = unsafe { info.as_ref().and_then(|info| info.ExceptionRecord.as_ref()) };
        let (code, address) = record.map_or((0, 0), |r| {
            (r.ExceptionCode.0 as u32, r.ExceptionAddress as usize)
        });
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let mut line = Line::new();
        crash_prefix(&mut line, seconds);
        let _ = write!(line, "crash 0x{code:08X}{} at {address:#x}", meaning(code));
        let mut module = HMODULE::default();
        // SAFETY: looks up the module holding `address`, without holding it.
        let found = unsafe {
            GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                    | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                PCWSTR(address as *const u16),
                &mut module,
            )
        }
        .is_ok();
        if found {
            let mut name = [0u16; 260];
            // SAFETY: writes into the buffer on the stack.
            let len = unsafe { GetModuleFileNameW(Some(module), &mut name) } as usize;
            let name = &name[..len.min(name.len())];
            let start = name
                .iter()
                .rposition(|&c| c == u16::from(b'\\'))
                .map_or(0, |i| i + 1);
            let _ = line.write_str(" in ");
            for c in char::decode_utf16(name[start..].iter().copied()) {
                let _ = line.write_char(c.unwrap_or('?'));
            }
            let _ = write!(line, "+{:#x}", address.wrapping_sub(module.0 as usize));
        }
        let _ = line.write_char('\n');
        write_to(&CRASH_LOG, line.as_bytes());
        write_to(&SESSION, NOTE_FATAL.as_bytes());
        write_to(&SESSION, line.as_bytes());
        EXCEPTION_CONTINUE_SEARCH
    }

    fn write_to(handle: &AtomicIsize, bytes: &[u8]) {
        let raw = handle.load(Ordering::SeqCst);
        if raw != 0 {
            // SAFETY: a handle kept open while it is stored; borrowed, never closed here.
            let file = ManuallyDrop::new(unsafe { File::from_raw_handle(raw as *mut _) });
            let _ = (&*file).write_all(bytes);
        }
    }
}

/// Crashes outside Rust's panics: fatal signals (the signal's default follows: Cerno ends
/// as before).
#[cfg(target_os = "linux")]
mod native {
    use std::fmt::Write as _;
    use std::fs::{File, OpenOptions};
    use std::os::fd::{AsRawFd as _, IntoRawFd as _};
    use std::path::Path;
    use std::sync::atomic::{AtomicI32, Ordering};

    use super::{Line, NOTE_FATAL, crash_prefix};

    static CRASH_LOG: AtomicI32 = AtomicI32::new(-1);
    static SESSION: AtomicI32 = AtomicI32::new(-1);

    const SIGNALS: [(libc::c_int, &str); 5] = [
        (libc::SIGSEGV, "SIGSEGV"),
        (libc::SIGBUS, "SIGBUS"),
        (libc::SIGILL, "SIGILL"),
        (libc::SIGFPE, "SIGFPE"),
        (libc::SIGABRT, "SIGABRT"),
    ];

    pub fn install(path: &Path) {
        let Ok(file) = OpenOptions::new().create(true).append(true).open(path) else {
            return;
        };
        CRASH_LOG.store(file.into_raw_fd(), Ordering::SeqCst);
        for (signal, _) in SIGNALS {
            // SAFETY: a zeroed sigaction with our handler; SA_RESETHAND gives the default back
            // before it runs, SA_ONSTACK uses the alternate stack the standard library keeps
            // for a stack overflow.
            unsafe {
                let mut action: libc::sigaction = std::mem::zeroed();
                action.sa_sigaction = handler as *const () as usize;
                action.sa_flags = libc::SA_SIGINFO | libc::SA_RESETHAND | libc::SA_ONSTACK;
                libc::sigemptyset(&raw mut action.sa_mask);
                libc::sigaction(signal, &action, std::ptr::null_mut());
            }
        }
    }

    pub fn session_file(file: &File) {
        SESSION.store(file.as_raw_fd(), Ordering::SeqCst);
    }

    pub fn session_closed() {
        SESSION.store(-1, Ordering::SeqCst);
    }

    /// Linux keeps standard error where it was (a terminal, the desktop's log).
    pub fn stderr_to(_file: &File) -> bool {
        false
    }

    extern "C" fn handler(signal: libc::c_int, _: *mut libc::siginfo_t, _: *mut libc::c_void) {
        // SAFETY: time(NULL) is async-signal-safe.
        let seconds = u64::try_from(unsafe { libc::time(std::ptr::null_mut()) }).unwrap_or(0);
        let mut line = Line::new();
        crash_prefix(&mut line, seconds);
        let name = SIGNALS
            .iter()
            .find(|(s, _)| *s == signal)
            .map_or("?", |(_, name)| name);
        let _ = writeln!(line, "fatal signal {signal} ({name})");
        write_to(&CRASH_LOG, line.as_bytes());
        write_to(&SESSION, NOTE_FATAL.as_bytes());
        write_to(&SESSION, line.as_bytes());
        // The default is back (SA_RESETHAND): raised again, it ends Cerno as it would have –
        // also for a signal that was sent, not caused, which would otherwise be survived.
        // SAFETY: raise(3) is async-signal-safe.
        unsafe {
            libc::raise(signal);
        }
    }

    fn write_to(fd: &AtomicI32, bytes: &[u8]) {
        let fd = fd.load(Ordering::SeqCst);
        if fd >= 0 {
            // SAFETY: write(2) is async-signal-safe; the descriptor stays open while stored.
            let _ = unsafe { libc::write(fd, bytes.as_ptr().cast(), bytes.len()) };
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod native {
    use std::fs::File;
    use std::path::Path;

    pub fn install(_path: &Path) {}
    pub fn session_file(_file: &File) {}
    pub fn session_closed() {}
    pub fn stderr_to(_file: &File) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_utc_calendar_dates() {
        assert_eq!(utc(0), "1970-01-01 00:00:00");
        assert_eq!(utc(951_782_400), "2000-02-29 00:00:00");
        assert_eq!(utc(1_790_000_000), "2026-09-21 14:13:20");
        assert_eq!(utc(4_107_542_399), "2100-02-28 23:59:59");
    }

    #[test]
    fn a_line_names_version_thread_and_place() {
        let text = line(0, "main", "src/ui/filmstrip.rs:58", "index out of bounds");
        assert_eq!(
            text,
            format!(
                "1970-01-01 00:00:00 UTC  Cerno {}  thread 'main' panicked at \
                 src/ui/filmstrip.rs:58: index out of bounds\n",
                env!("CARGO_PKG_VERSION")
            )
        );
    }

    #[test]
    fn the_log_appends_and_starts_over_when_long() {
        let dir = std::env::temp_dir().join(format!("cerno-crashlog-{}", std::process::id()));
        let path = dir.join("crash.log");
        let _ = fs::remove_dir_all(&dir);
        append(&path, "one\n").unwrap();
        append(&path, "two\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "one\ntwo\n");
        fs::write(&path, vec![b'x'; MAX_BYTES as usize + 1]).unwrap();
        append(&path, "three\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "three\n");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_session_file_tells_the_card_and_the_last_crash() {
        assert_eq!(parse(""), LastRun::default());
        let text = "gpu\npanic first\nfatal 2027-01-02 01:12:43 UTC  Cerno 1.25.0  \
                    crash 0xC0000005 (access violation) at 0x1 in nvwgf2umx.dll+0x1\n";
        assert_eq!(
            parse(text),
            LastRun {
                gpu: true,
                crash: Some(
                    "crash 0xC0000005 (access violation) at 0x1 in nvwgf2umx.dll+0x1".to_owned()
                ),
            }
        );
    }

    /// A session file left unlocked is a run that ended badly; a clean one leaves none, and a
    /// locked one belongs to a Cerno still running.
    #[test]
    fn a_run_that_ended_badly_is_found_once() {
        let dir = std::env::temp_dir().join(format!("cerno-sessions-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("1.run"), "gpu\npanic boom\n").unwrap();
        let running = dir.join("2.run");
        fs::write(&running, "").unwrap();
        let held = File::options().write(true).open(&running).unwrap();
        held.try_lock().unwrap();
        let last = start_session(&dir).unwrap();
        assert_eq!(
            last,
            Some(LastRun {
                gpu: true,
                crash: Some("boom".to_owned())
            })
        );
        assert!(!dir.join("1.run").exists());
        assert!(running.exists(), "another Cerno's file stays");
        // This run's own file: it is found at the next start only without a clean exit.
        clean_exit();
        assert_eq!(start_session(&dir).unwrap(), None);
        clean_exit();
        drop(held);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_crash_line_fits_its_buffer() {
        use std::fmt::Write as _;
        let mut line = Line::new();
        crash_prefix(&mut line, 0);
        let _ = line.write_str(&"x".repeat(2000));
        let _ = line.write_char('\n');
        let text = std::str::from_utf8(line.as_bytes()).unwrap();
        assert!(text.starts_with("1970-01-01 00:00:00 UTC  Cerno "));
        assert!(text.ends_with("x\n"));
        assert_eq!(text.len(), 512);
    }
}
