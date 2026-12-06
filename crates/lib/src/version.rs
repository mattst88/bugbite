//! Compile-time version, Git, build environment, and TLS backend metadata.

use const_format::concatcp;

use crate::tls::ACTIVE_TLS;

/// Package version from `Cargo.toml`.
pub const PKG_VERSION: &str = env!("CARGO_PKG_VERSION");

const RAW_GIT_SHA: Option<&str> = option_env!("VERGEN_GIT_SHA");
const RAW_GIT_DIRTY: Option<&str> = option_env!("VERGEN_GIT_DIRTY");

const CLEAN_GIT_SHA: &str = match RAW_GIT_SHA {
    Some(sha)
        if !matches!(
            sha.as_bytes(),
            b"VERGEN_IDEMPOTENT_OUTPUT" | b"VERGEN_UNAVAILABLE" | b""
        ) =>
    {
        sha
    }
    _ => "unknown",
};

/// Whether the working tree had uncommitted modifications at compile time.
pub const GIT_DIRTY: bool = match RAW_GIT_DIRTY {
    Some(dirty) => matches!(dirty.as_bytes(), b"true"),
    None => false,
};

/// Git commit SHA captured at compile time, suffixed with `-dirty` if uncommitted changes existed.
pub const GIT_SHA: &str = if GIT_DIRTY {
    concatcp!(CLEAN_GIT_SHA, "-dirty")
} else {
    CLEAN_GIT_SHA
};

/// Build date captured at compile time.
pub const BUILD_DATE: &str = env!("VERGEN_BUILD_DATE");

/// Build profile (`debug` or `release`).
pub const PROFILE: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "release"
};

/// Cargo target triple (e.g. `x86_64-unknown-linux-gnu`).
pub const TARGET: &str = env!("VERGEN_CARGO_TARGET_TRIPLE");

/// Rust compiler semantic version used to compile the binary.
pub const RUSTC_VERSION: &str = env!("VERGEN_RUSTC_SEMVER");

/// Active Cargo features enabled at compile time.
pub const FEATURES: &str = env!("VERGEN_CARGO_FEATURES");

/// Compact, single-line version string (e.g. for `-V`, HTTP `User-Agent`, or a TUI status bar).
pub const SHORT: &str = if matches!(CLEAN_GIT_SHA.as_bytes(), b"unknown") {
    concatcp!(
        PKG_VERSION,
        " (",
        BUILD_DATE,
        ") [tls: ",
        ACTIVE_TLS.as_str(),
        "]"
    )
} else {
    concatcp!(
        PKG_VERSION,
        " (",
        GIT_SHA,
        " ",
        BUILD_DATE,
        ") [tls: ",
        ACTIVE_TLS.as_str(),
        "]"
    )
};

const LONG_TAIL: &str = concatcp!(
    "\nbuilt:    ",
    BUILD_DATE,
    " (",
    PROFILE,
    ")",
    "\ntarget:   ",
    TARGET,
    "\nrustc:    ",
    RUSTC_VERSION,
    "\ntls:      ",
    ACTIVE_TLS.as_str(),
    "\nfeatures: ",
    FEATURES,
);

/// Detailed, multi-line version breakdown (e.g. for `--version` or an About modal).
pub const LONG: &str = if matches!(CLEAN_GIT_SHA.as_bytes(), b"unknown") {
    concatcp!(PKG_VERSION, LONG_TAIL)
} else {
    concatcp!(PKG_VERSION, "\ncommit:   ", GIT_SHA, LONG_TAIL)
};
