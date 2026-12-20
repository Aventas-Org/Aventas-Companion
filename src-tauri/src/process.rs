use serde::{Deserialize, Serialize};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

/// Status of the VALORANT game process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValorantProcessStatus {
    /// The VALORANT game process is running.
    Running,
    /// The VALORANT game process is not running.
    NotRunning,
    /// Process detection is unavailable or failed.
    Unavailable,
}

/// Response returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValorantProcessResponse {
    pub status: ValorantProcessStatus,
    /// The executable name if running, otherwise None.
    pub process_name: Option<String>,
}

/// Checks whether the VALORANT game process is running on Windows.
///
/// Uses the ToolHelp32 snapshot API (CreateToolhelp32Snapshot + Process32FirstW/NextW)
/// to enumerate processes and match against the known VALORANT game executable name.
/// This is a read-only enumeration; it does not open, inject into, or modify any process.
/// Detect the actual game executable rather than the Riot Client or launcher.
///
/// Official Riot support lists VALORANT-Win64-Shipping alongside VALORANT.exe.
/// The launcher alone does not establish a playable game session.
const VALORANT_EXE_ASCII: &[u8] = b"VALORANT-Win64-Shipping.exe";

/// Matches `PROCESSENTRY32W::szExeFile` directly against `VALORANT-Win64-Shipping.exe`
/// (case-insensitive ASCII) without heap allocation.
fn is_valorant_game_executable_wide(wide: &[u16]) -> bool {
    let len = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
    let slice = &wide[..len];
    if slice.len() != VALORANT_EXE_ASCII.len() {
        return false;
    }
    slice
        .iter()
        .zip(VALORANT_EXE_ASCII.iter())
        .all(|(&w, &b)| u8::try_from(w).is_ok_and(|c| c.eq_ignore_ascii_case(&b)))
}

#[cfg(test)]
fn is_valorant_game_executable(name: &str) -> bool {
    name.eq_ignore_ascii_case("VALORANT-Win64-Shipping.exe")
}

pub fn check_valorant_process() -> ValorantProcessResponse {

    // Snapshot all processes.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };

    let snapshot = match snapshot {
        Ok(h) => h,
        Err(_) => {
            return ValorantProcessResponse {
                status: ValorantProcessStatus::Unavailable,
                process_name: None,
            };
        }
    };

    // Prepare the process entry structure.
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    // Get the first process.
    let mut has_process = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();

    let mut found = false;
    let mut found_name = None;

    while has_process {
        // Match only the actual game process, not the launcher or Vanguard,
        // without allocating a String for every process in the snapshot.
        if is_valorant_game_executable_wide(&entry.szExeFile) {
            found = true;
            found_name = Some(wide_to_string(&entry.szExeFile));
            break;
        }

        // Move to the next process.
        has_process = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
    }

    // Close the snapshot handle.
    unsafe {
        let _ = windows::Win32::Foundation::CloseHandle(snapshot);
    };

    ValorantProcessResponse {
        status: if found {
            ValorantProcessStatus::Running
        } else {
            ValorantProcessStatus::NotRunning
        },
        process_name: found_name,
    }
}

/// Converts a fixed-size wide-char array (from PROCESSENTRY32W::szExeFile)
/// to a Rust String, stopping at the first null terminator.
fn wide_to_string(wide: &[u16; 260]) -> String {
    let len = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..len])
}

#[cfg(test)]
mod tests {
    use super::{is_valorant_game_executable, is_valorant_game_executable_wide};

    fn to_wide_260(s: &str) -> [u16; 260] {
        let mut buf = [0u16; 260];
        for (i, u) in s.encode_utf16().take(259).enumerate() {
            buf[i] = u;
        }
        buf
    }

    #[test]
    fn detects_shipping_binary_case_insensitively() {
        assert!(is_valorant_game_executable("VALORANT-Win64-Shipping.exe"));
        assert!(is_valorant_game_executable("valorant-win64-shipping.EXE"));
        assert!(is_valorant_game_executable_wide(&to_wide_260(
            "VALORANT-Win64-Shipping.exe"
        )));
        assert!(is_valorant_game_executable_wide(&to_wide_260(
            "valorant-win64-shipping.EXE"
        )));
    }

    #[test]
    fn ignores_launcher_services_and_substring_spoofs() {
        for name in ["VALORANT.exe", "RiotClientServices.exe", "vgc.exe",
                     "not-VALORANT-Win64-Shipping.exe", "VALORANT-Win64-Shipping.exe.bak"] {
            assert!(!is_valorant_game_executable(name), "{name}");
            assert!(!is_valorant_game_executable_wide(&to_wide_260(name)), "{name}");
        }
    }
}
