//! Static build info for Character Animator 2026.

pub const BUILD_VERSION: &str  = "v2.4.23";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "2deaade6c64a";
pub const BUILD_TIMESTAMP: u64 = 1749098042;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Character Animator 2026", BUILD_VERSION, BUILD_CHANNEL)
}
