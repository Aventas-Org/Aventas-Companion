//! One hardened HTTPS agent shared by the API client and the updater.

use std::time::Duration;

use ureq::Agent;

/// Companion payloads are tens of kilobytes; anything past this is a fault.
pub const MAX_JSON_BYTES: u64 = 4 * 1024 * 1024;

fn agent(redirects: u32, timeout: Duration) -> Agent {
    Agent::config_builder()
        // Release builds never speak plain HTTP, so a token cannot leak to one.
        .https_only(!cfg!(debug_assertions))
        .http_status_as_error(false)
        .max_redirects(redirects)
        .max_redirects_will_error(false)
        .timeout_global(Some(timeout))
        .user_agent(format!("AventasCompanion/{} (Windows)", crate::VERSION))
        .build()
        .into()
}

/// Follows no redirects: requests carry the session token.
pub fn api_agent() -> Agent {
    agent(0, Duration::from_secs(20))
}

/// Follows redirects (release downloads need them) and allows large files.
pub fn download_agent() -> Agent {
    agent(5, Duration::from_secs(600))
}
