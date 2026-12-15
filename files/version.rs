//! Static build info for Soundiron Emotional Piano.

pub const BUILD_VERSION: &str  = "v4.1.28";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "c75158b98a06";
pub const BUILD_TIMESTAMP: u64 = 1749144135;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Soundiron Emotional Piano", BUILD_VERSION, BUILD_CHANNEL)
}
