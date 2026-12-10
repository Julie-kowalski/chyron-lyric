//! Static build info for Chyron Lyric.

pub const BUILD_VERSION: &str  = "v1.7.19";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5c9dc7607c47";
pub const BUILD_TIMESTAMP: u64 = 1708962014;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Chyron Lyric", BUILD_VERSION, BUILD_CHANNEL)
}
