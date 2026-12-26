//! Static build info for Easeus Todo Pctrans Pro.

pub const BUILD_VERSION: &str  = "v4.1.12";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "d78d2ae1f765";
pub const BUILD_TIMESTAMP: u64 = 1715412015;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Easeus Todo Pctrans Pro", BUILD_VERSION, BUILD_CHANNEL)
}
