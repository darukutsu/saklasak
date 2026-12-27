//! saklasak library: storage, clipboard backends, daemon and CLI.
//!
//! The binary in `main.rs` is a thin wrapper around [`cli::run`].

/// Print a message to stderr, or drop it if nothing reads stderr any more:
/// `eprintln!` would panic, taking the daemon and the clipboard it serves
/// down. Used by all code the daemon runs.
macro_rules! log {
    ($($arg:tt)*) => {{
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

pub mod cli;
pub mod clipboard;
pub mod daemon;
pub mod db;
pub mod format;
pub mod images;
pub mod ipc;
pub mod model;
pub mod paths;
pub mod settings;
pub mod store;
