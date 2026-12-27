//! Notices VALORANT starting and stopping from the system process list.
//!
//! Deliberately shallow: names from a ToolHelp snapshot, nothing else. No
//! handle to the game is opened and no memory, file or socket of it is read.

pub const GAME_PROCESS: &str = "VALORANT-Win64-Shipping.exe";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    Started,
    Ended,
}

/// Turns repeated "is it running?" answers into start and end events.
#[derive(Debug, Default)]
pub struct GameWatch {
    running: bool,
}

impl GameWatch {
    pub fn observe(&mut self, running: bool) -> Option<GameEvent> {
        if running == self.running {
            return None;
        }
        self.running = running;
        Some(if running { GameEvent::Started } else { GameEvent::Ended })
    }
}

/// `None` when the process list could not be read; treat as "no change".
#[cfg(windows)]
pub fn is_running() -> Option<bool> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };

    // SAFETY: plain flags; the returned handle is checked and closed below.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return None;
    }
    let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    let mut found = false;
    // SAFETY: `snapshot` is valid and `entry.dwSize` is set as the API requires.
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) } != 0;
    while more && !found {
        let end = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
        found = String::from_utf16_lossy(&entry.szExeFile[..end]).eq_ignore_ascii_case(GAME_PROCESS);
        // SAFETY: as above.
        more = unsafe { Process32NextW(snapshot, &mut entry) } != 0;
    }
    // SAFETY: closes the handle opened above, exactly once.
    unsafe { CloseHandle(snapshot) };
    Some(found)
}

#[cfg(not(windows))]
pub fn is_running() -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_each_edge_once() {
        let mut watch = GameWatch::default();
        let events: Vec<_> = [false, true, true, false, false, true].map(|r| watch.observe(r)).into();
        use GameEvent::{Ended, Started};
        assert_eq!(events, [None, Some(Started), None, Some(Ended), None, Some(Started)]);
    }

    #[cfg(windows)]
    #[test]
    fn reads_the_process_list() {
        assert!(is_running().is_some());
    }
}
