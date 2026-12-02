use log::Log;
use std::sync::Mutex;

const MAX_ENTRIES: usize = 1000;

pub struct Entry {
    pub level: log::Level,
    pub target: String,
    pub message: String,
}

static ENTRIES: Mutex<Vec<Entry>> = Mutex::new(Vec::new());

struct Logger {
    stderr: env_logger::Logger,
}

impl Logger {
    fn captures(metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn
            || (metadata.level() <= log::Level::Info
                && metadata.target().starts_with(env!("CARGO_CRATE_NAME")))
    }
}

impl Log for Logger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        self.stderr.enabled(metadata) || Self::captures(metadata)
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.stderr.enabled(record.metadata()) {
            self.stderr.log(record);
        }

        if Self::captures(record.metadata())
            && let Ok(mut entries) = ENTRIES.lock()
        {
            if entries.len() >= MAX_ENTRIES {
                entries.remove(0);
            }
            entries.push(Entry {
                level: record.level(),
                target: record.target().to_owned(),
                message: record.args().to_string(),
            });
        }
    }

    fn flush(&self) {
        self.stderr.flush();
    }
}

pub fn init() {
    let stderr = env_logger::Builder::from_default_env().build();
    let max = stderr.filter().max(log::LevelFilter::Info);
    if log::set_boxed_logger(Box::new(Logger { stderr })).is_ok() {
        log::set_max_level(max);
    }
}

pub fn with_entries<R>(f: impl FnOnce(&[Entry]) -> R) -> R {
    match ENTRIES.lock() {
        Ok(entries) => f(&entries),
        Err(poisoned) => f(&poisoned.into_inner()),
    }
}

pub fn clear() {
    if let Ok(mut entries) = ENTRIES.lock() {
        entries.clear();
    }
}
