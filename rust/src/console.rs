//! console.rs: logging of the library through the engine console.
//!
//! The engine console is not thread safe and Servo logs from many threads, so
//! records (from `log`, our own code and the panic hook) go into a queue. The
//! engine thread delivers them to `ServoViewConfig::log` from `cs_web_*` calls.
//!
//! The client filters by level (see csw::Log). `set_debug_level` only decides
//! whether the `log` crate records anything at all.

use std::collections::VecDeque;
use std::ffi::CString;
use std::sync::{Mutex, Once};

use crate::types::{LogCallback, lock};

/// Same numbers as in cl_dll/cs_web/csw_internal.h (Info = 0 is printed by the client).
#[repr(i32)]
#[derive(Clone, Copy)]
pub(crate) enum LogLevel {
    Debug = 1,
    Warn = 2,
    Error = 3,
    Panic = 4,
}

/// The oldest messages are dropped if the engine does not drain for a long time.
const QUEUE_CAP: usize = 1024;

static QUEUE: Mutex<VecDeque<(LogLevel, String)>> = Mutex::new(VecDeque::new());
static CALLBACK: Mutex<LogCallback> = Mutex::new(None);
static INSTALL: Once = Once::new();
static LOGGER: Logger = Logger;

struct Logger;

impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record) {
        let level = match record.level() {
            log::Level::Error => LogLevel::Error,
            log::Level::Warn => LogLevel::Warn,
            _ => LogLevel::Debug,
        };
        push(level, format!("{}: {}", record.target(), record.args()));
    }

    fn flush(&self) {}
}

/// Remember the engine callback and (once) install the logger and the panic hook.
pub(crate) fn install(callback: LogCallback) {
    if callback.is_some() {
        *lock(&CALLBACK) = callback;
    }

    INSTALL.call_once(|| {
        let _ = log::set_logger(&LOGGER);

        std::panic::set_hook(Box::new(|info| {
            let thread = std::thread::current();
            let name = thread.name().unwrap_or("<unnamed>");
            push(LogLevel::Panic, format!("thread '{name}': {info}"));
        }));
    });
}

/// csweb_debug: 0 = record nothing from `log`, otherwise everything up to info.
pub(crate) fn set_debug_level(level: i32) {
    log::set_max_level(if level <= 0 {
        log::LevelFilter::Off
    } else {
        log::LevelFilter::Info
    });
}

pub(crate) fn push(level: LogLevel, text: String) {
    let mut queue = lock(&QUEUE);

    if queue.len() >= QUEUE_CAP {
        queue.pop_front();
    }
    queue.push_back((level, text));
}

/// Delivers the queue to the engine. Only from `cs_web_*` entry points (engine thread).
pub(crate) fn drain() {
    let Some(callback) = *lock(&CALLBACK) else {
        return; // nobody to deliver to yet, the messages stay queued
    };
    let entries: Vec<_> = lock(&QUEUE).drain(..).collect();

    for (level, text) in entries {
        if let Ok(text) = CString::new(text.replace('\0', " ")) {
            // the callback is printf-like, "%s" keeps '%' in messages harmless
            unsafe { callback(level as i32, c"%s".as_ptr(), text.as_ptr()) };
        }
    }
}