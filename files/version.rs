//! Static build info for Spitfire Audio Eric Whitacre Choir.

pub const BUILD_VERSION: &str  = "v1.7.6";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "b82f9c42727d";
pub const BUILD_TIMESTAMP: u64 = 1724838583;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Spitfire Audio Eric Whitacre Choir", BUILD_VERSION, BUILD_CHANNEL)
}
