//! Where the session token lives: Windows Credential Manager, never a file.

#[cfg(windows)]
mod imp {
    fn entry() -> Result<keyring::Entry, keyring::Error> {
        keyring::Entry::new("Aventas Companion", "session")
    }

    pub fn load() -> Option<String> {
        entry().ok()?.get_password().ok()
    }

    pub fn save(token: &str) -> bool {
        entry().and_then(|e| e.set_password(token)).is_ok()
    }

    pub fn clear() {
        if let Ok(entry) = entry() {
            let _ = entry.delete_credential();
        }
    }
}

/// Development builds on other systems keep the session for one run only.
#[cfg(not(windows))]
mod imp {
    pub fn load() -> Option<String> {
        None
    }
    pub fn save(_: &str) -> bool {
        false
    }
    pub fn clear() {}
}

pub use imp::{clear, load, save};
