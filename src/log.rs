use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

const MAX_LOG_BYTES: usize = 2 * 1024 * 1024;

#[cfg(windows)]
const EOL: &str = "\r\n";
#[cfg(not(windows))]
const EOL: &str = "\n";

struct Logger {
    path: PathBuf,
    file: Mutex<Option<File>>,
    bytes_written: AtomicUsize,
    start: Instant,
    to_stderr: bool,
}

static LOGGER: OnceLock<Logger> = OnceLock::new();

/// Returns the preferred log file path:
/// - Windows: `folderhop.log` next to `config.toml` / `folderhop.exe`
/// - Linux/Unix: `$XDG_CONFIG_HOME/folderhop/folderhop.log` or `~/.config/folderhop/folderhop.log`
pub fn log_file_path() -> PathBuf {
    #[cfg(windows)]
    {
        crate::config::config_path().with_file_name("folderhop.log")
    }
    #[cfg(not(windows))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            let trimmed = xdg.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed)
                    .join("folderhop")
                    .join("folderhop.log");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            let trimmed = home.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed)
                    .join(".config")
                    .join("folderhop")
                    .join("folderhop.log");
            }
        }
        PathBuf::from("/tmp/folderhop.log")
    }
}

/// Returns the actual active log file path (including temp-dir fallback if primary is read-only).
pub fn active_log_path() -> PathBuf {
    LOGGER
        .get()
        .map(|l| l.path.clone())
        .unwrap_or_else(log_file_path)
}

fn try_open_path(path: &PathBuf, append: bool) -> Option<File> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).ok()?;
        }
    }
    let mut opts = OpenOptions::new();
    opts.create(true);
    if append {
        opts.append(true);
    } else {
        opts.write(true).truncate(true);
    }
    opts.open(path).ok()
}

fn open_log_file(append: bool) -> (PathBuf, Option<File>) {
    let primary = log_file_path();
    if let Some(f) = try_open_path(&primary, append) {
        return (primary, Some(f));
    }
    let fallback = std::env::temp_dir().join("folderhop.log");
    if let Some(f) = try_open_path(&fallback, append) {
        return (fallback, Some(f));
    }
    (primary, None)
}

fn init_inner(to_stderr: bool, append: bool) {
    let (path, file) = open_log_file(append);
    let _ = LOGGER.set(Logger {
        path,
        file: Mutex::new(file),
        bytes_written: AtomicUsize::new(0),
        start: Instant::now(),
        to_stderr,
    });
}

/// Initializes the session logger, truncating any previous log file.
pub fn init(to_stderr: bool) {
    init_inner(to_stderr, false);
}

/// Initializes the logger in append mode (for short-lived subprocesses like `--settings`).
pub fn init_append(to_stderr: bool) {
    init_inner(to_stderr, true);
}

fn write_line(level: &str, msg: &str) {
    let Some(logger) = LOGGER.get() else {
        return;
    };
    let elapsed_ms = logger.start.elapsed().as_millis();
    let line = format!("[+{elapsed_ms}ms] [{level}] {msg}{EOL}");

    if logger.to_stderr {
        eprint!("{line}");
    }

    if logger.bytes_written.load(Ordering::Relaxed) >= MAX_LOG_BYTES {
        return;
    }

    if let Ok(mut guard) = logger.file.lock() {
        if let Some(ref mut f) = *guard {
            if f.write_all(line.as_bytes()).is_ok() {
                let _ = f.flush();
                logger
                    .bytes_written
                    .fetch_add(line.len(), Ordering::Relaxed);
            }
        }
    }
}

pub fn info(msg: &str) {
    write_line("INFO", msg);
}

pub fn warn(msg: &str) {
    write_line("WARN", msg);
}

pub fn debug(msg: &str) {
    write_line("DEBUG", msg);
}

pub fn is_verbose() -> bool {
    LOGGER.get().map(|l| l.to_stderr).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_file_path_ends_with_folderhop_log() {
        let p = log_file_path();
        assert_eq!(p.file_name().and_then(|n| n.to_str()), Some("folderhop.log"));
    }
}
