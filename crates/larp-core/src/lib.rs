//! Shared plumbing for every larp crate and tool.
//!
//! * [`config`]: where the user's files live (never inside the repository).
//! * [`policy`]: the runtime half of rule #1, refusing to write
//!   game-derived data into the source tree.
//! * [`logging`]: one tracing setup for all binaries.

pub mod config;
pub mod i18n;
pub mod logging;
pub mod pad;
pub mod policy;

pub use config::Config;
pub use policy::{PolicyError, ensure_outside_repo};

/// Native ultrawide output selected and verified by the runner before GPU startup.
pub static NATIVE_OUTPUT: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();

/// The resolution explicitly requested via `LARP_RESOLUTION`/`settings.ini`, set once by the
/// runner before any title thread starts, whichever resolution code path ends up servicing it.
/// Unlike [`NATIVE_OUTPUT`] (set only on the dedicated, verified native-ultrawide path), this is
/// set for any custom resolution, so it's safe for code that just wants the configured output
/// size without a live, possibly mid-resize, window query.
pub static REQUESTED_RESOLUTION: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();
