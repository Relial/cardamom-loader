use std::{
    cell::RefCell,
    fmt::Arguments,
    io::Write,
    sync::atomic::{AtomicUsize, Ordering},
};

pub use std::{format_args, module_path};

use serde::{Deserialize, Serialize};

static MAX_LOG_LEVEL: AtomicUsize = AtomicUsize::new(0);

#[inline(always)]
pub fn max_level() -> LogLevel {
    unsafe { std::mem::transmute(MAX_LOG_LEVEL.load(Ordering::Relaxed)) }
}

#[inline]
pub fn set_max_level(level: LogLevel) {
    MAX_LOG_LEVEL.store(level as usize, Ordering::Relaxed);
}

#[clippy::format_args]
macro_rules! log {
    // log!(target: "my_target", level::Info, "a {} event", "log")
    (target: $target:expr, $lvl:expr, $($arg:tt)+) => {
        let lvl = $lvl;
        if lvl <= $crate::logging::max_level() {
            $crate::logging::__log(
                $crate::logging::format_args!($($arg)+),
                lvl,
                $target
            );
        }
    };

    // log!(Level::Info, "a {} event", "log")
    ($lvl:expr, $($arg:tt)+) => {
        let lvl = $lvl;
        if lvl <= $crate::logging::max_level() {
            $crate::logging::__log(
                $crate::logging::format_args!($($arg)+),
                lvl,
                $crate::logging::module_path!(),
            );
        }
    };
}

#[clippy::format_args]
macro_rules! error {
    // error!(target: "my_target", "a {} event", "log")
    (target: $target:expr, $($arg:tt)+) => {
        $crate::logging::log!(target: $target, $crate::LogLevel::Error, $($arg)+)
    };

    // error!("a {} event", "log")
    ($($arg:tt)+) => {
        $crate::logging::log!($crate::LogLevel::Error, $($arg)+)
    };
}

#[clippy::format_args]
macro_rules! _warn {
    // warn!(target: "my_target", "a {} event", "log")
    (target: $target:expr, $($arg:tt)+) => {
        $crate::logging::log!(target: $target, $crate::LogLevel::Warn, $($arg)+)
    };

    // warn!("a {} event", "log")
    ($($arg:tt)+) => {
        $crate::logging::log!($crate::LogLevel::Warn, $($arg)+)
    };
}

#[clippy::format_args]
macro_rules! info {
    // info!(target: "my_target", "a {} event", "log")
    (target: $target:expr, $($arg:tt)+) => {
        $crate::logging::log!(target: $target, $crate::LogLevel::Info, $($arg)+)
    };

    // info!("a {} event", "log")
    ($($arg:tt)+) => {
        $crate::logging::log!($crate::LogLevel::Info, $($arg)+)
    };
}

#[clippy::format_args]
macro_rules! debug {
    // debug!(target: "my_target", "a {} event", "log")
    (target: $target:expr, $($arg:tt)+) => {
        $crate::logging::log!(target: $target, $crate::LogLevel::Debug, $($arg)+)
    };

    // debug!("a {} event", "log")
    ($($arg:tt)+) => {
        $crate::logging::log!($crate::LogLevel::Debug, $($arg)+)
    };
}

pub(crate) use {_warn as warn, debug, error, info, log};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(usize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LogLevel {
    Off = 0,
    Error = 1,
    Warn = 2,
    #[default]
    Info = 3,
    Debug = 4,
    Trace = 5,
}

pub const OFF_STR: &str = "OFF";
pub const ERROR_STR: &str = "ERROR";
pub const WARN_STR: &str = "WARN";
pub const INFO_STR: &str = "INFO";
pub const DEBUG_STR: &str = "DEBUG";
pub const TRACE_STR: &str = "TRACE";

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Off => OFF_STR,
            LogLevel::Error => ERROR_STR,
            LogLevel::Warn => WARN_STR,
            LogLevel::Info => INFO_STR,
            LogLevel::Debug => DEBUG_STR,
            LogLevel::Trace => TRACE_STR,
        }
    }
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogLevel::Off => f.pad(OFF_STR),
            LogLevel::Error => f.pad(ERROR_STR),
            LogLevel::Warn => f.pad(WARN_STR),
            LogLevel::Info => f.pad(INFO_STR),
            LogLevel::Debug => f.pad(DEBUG_STR),
            LogLevel::Trace => f.pad(TRACE_STR),
        }
    }
}

pub fn __log(args: Arguments, level: LogLevel, target: &str) {
    thread_local! {
        static FORMATTER: RefCell<Vec<u8>> = const { RefCell::new(vec![]) };
    }

    let printed = FORMATTER
        .try_with(|buf| {
            if let Ok(mut buf) = buf.try_borrow_mut() {
                print_log(&mut buf, args, level, target);
            } else {
                print_log(&mut vec![], args, level, target);
            }
        })
        .is_ok();

    if !printed {
        print_log(&mut vec![], args, level, target);
    }
}

fn print_log(buf: &mut Vec<u8>, args: Arguments, level: LogLevel, target: &str) {
    let _ = print_log_impl(buf, args, level, target);
    buf.clear();
}

fn print_log_impl(
    buf: &mut Vec<u8>,
    args: Arguments,
    level: LogLevel,
    target: &str,
) -> std::io::Result<()> {
    write!(buf, "{level:>5}")?;
    write!(buf, " {target}:")?;
    writeln!(buf, " {args}")?;
    let stream = std::io::stdout();
    let mut stream = stream.lock();
    stream.write_all(buf)?;
    stream.flush()?;
    Ok(())
}
