//! Static build info for Waves Kramer Hls Channel.

pub const BUILD_VERSION: &str  = "v1.8.13";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "042667b01555";
pub const BUILD_TIMESTAMP: u64 = 1782604357;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Kramer Hls Channel", BUILD_VERSION, BUILD_CHANNEL)
}
