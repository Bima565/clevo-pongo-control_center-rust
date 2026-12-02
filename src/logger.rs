use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

struct LoggerState {
    started_at: Instant,
    file: Option<File>,
    log_path: PathBuf,
}

static LOGGER: OnceLock<Mutex<LoggerState>> = OnceLock::new();

pub fn init() {
    let log_path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("pongo-control-center.log")))
        .unwrap_or_else(|| PathBuf::from("pongo-control-center.log"));

    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&log_path)
        .ok();

    let _ = LOGGER.set(Mutex::new(LoggerState {
        started_at: Instant::now(),
        file,
        log_path: log_path.clone(),
    }));

    // Capture any Rust panic into the log file + stderr
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let loc = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "unknown".to_owned());
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_owned()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "non-string panic payload".to_owned()
        };
        error("PANIC", &format!("{payload} at {loc}"));
        prev_hook(info);
    }));

    info(
        "BOOT",
        &format!("Logger initialized -> {}", log_path.display()),
    );
}

fn write_line(level: &str, tag: &str, msg: &str) {
    let Some(cell) = LOGGER.get() else {
        eprintln!("[{level}] [{tag}] {msg}");
        return;
    };

    if let Ok(mut st) = cell.lock() {
        let elapsed = st.started_at.elapsed().as_secs_f64();
        let line = format!("[+{elapsed:07.3}s] [{level:<5}] [{tag}] {msg}");
        eprintln!("{line}");
        if let Some(ref mut f) = st.file {
            let _ = writeln!(f, "{line}");
            let _ = f.flush();
        }
    }
}

pub fn info(tag: &str, msg: &str) {
    write_line("INFO", tag, msg);
}

pub fn warn(tag: &str, msg: &str) {
    write_line("WARN", tag, msg);
}

pub fn error(tag: &str, msg: &str) {
    write_line("ERROR", tag, msg);
}

#[allow(dead_code)]
pub fn log_path() -> Option<PathBuf> {
    LOGGER.get()?.lock().ok().map(|s| s.log_path.clone())
}
