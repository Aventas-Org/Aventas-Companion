//! Windows integration: tray, startup, the `aventas://` link and one running
//! copy at a time. On other systems these do nothing, so the UI can be built
//! and tested anywhere.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;

use aventas_core::auth::is_app_link;
use aventas_core::recap::Recap;
use interprocess::local_socket::{
    GenericNamespaced, Listener, ListenerOptions, Name, Stream, ToNsName,
    traits::{ListenerExt as _, Stream as _},
};

use crate::tasks::{Event, Poster};

/// Launch flag used by "Start with Windows".
pub const TRAY_FLAG: &str = "--tray";
/// Launch flag for the recap window, followed by the recap as JSON.
pub const RECAP_FLAG: &str = "--recap";
/// Launch flag for the recap window with sample matches.
pub const EXAMPLE_FLAG: &str = "--recap-example";
/// Launch flag for the update window, followed by the version and what's new.
pub const UPDATE_FLAG: &str = "--update";
/// Tells the running copy to install the version it found.
pub const INSTALL: &str = "install";
/// Tells the running copy that the new version can wait.
pub const LATER: &str = "later";
/// Tells the running copy to open on the match list.
pub const MATCHES: &str = "matches";
const MAX_MESSAGE: u64 = 1025;

fn channel_name() -> Option<Name<'static>> {
    // Pipe names are shared by the whole computer, so keep one per user.
    let user = std::env::var(if cfg!(windows) { "USERNAME" } else { "USER" }).unwrap_or_default();
    format!("aventas-companion-{user}").to_ns_name::<GenericNamespaced>().ok()
}

/// Receives messages from later launches of the app.
pub struct Inbox(Listener);

pub enum Launch {
    /// This is the only copy.
    First(Option<Inbox>),
    /// Another copy is running and has been told to come forward.
    HandedOver,
}

/// Passes on what was chosen in a small window, starting the app if it has been
/// closed since and there is something to do.
pub fn tell(message: &str) {
    allow_foreground();
    let sent = channel_name()
        .and_then(|name| Stream::connect(name).ok())
        .is_some_and(|mut stream| writeln!(stream, "{message}").and_then(|()| stream.flush()).is_ok());
    if !sent
        && message != LATER
        && let Ok(exe) = std::env::current_exe()
    {
        let _ = std::process::Command::new(exe).spawn();
    }
}

/// Opens the recap in a process of its own, because a window hidden in the
/// tray draws nothing, not even its other windows.
pub fn show_recap(recap: Option<&Recap>) {
    let Ok(exe) = std::env::current_exe() else { return };
    let mut command = std::process::Command::new(exe);
    match recap.map(serde_json::to_string) {
        Some(Ok(json)) => command.args([RECAP_FLAG, &json]),
        _ => command.arg(EXAMPLE_FLAG),
    };
    // Nothing depends on it: without the window, the matches are in the app.
    let _ = command.spawn();
}

/// Offers a new version in a window of its own, for the same reason.
pub fn show_update(version: &str, notes: &str) {
    let Ok(exe) = std::env::current_exe() else { return };
    // Nothing depends on it: Companion offers the version too, once opened.
    let _ = std::process::Command::new(exe).args([UPDATE_FLAG, version, notes]).spawn();
}

/// Hands `link` to a running copy, or claims the role of first copy.
pub fn claim(link: Option<&str>) -> Launch {
    let Some(name) = channel_name() else { return Launch::First(None) };
    if let Ok(mut stream) = Stream::connect(name.clone()) {
        allow_foreground();
        if writeln!(stream, "{}", link.unwrap_or("show")).and_then(|()| stream.flush()).is_ok() {
            return Launch::HandedOver;
        }
    }
    Launch::First(ListenerOptions::new().name(name).create_sync().ok().map(Inbox))
}

fn read_message(stream: impl Read) -> Option<Event> {
    let mut line = String::new();
    BufReader::new(stream.take(MAX_MESSAGE)).read_line(&mut line).ok()?;
    match line.trim_end() {
        "show" => Some(Event::Activate(None)),
        MATCHES => Some(Event::OpenMatches),
        INSTALL => Some(Event::InstallUpdate),
        LATER => Some(Event::UpdateLater),
        link if is_app_link(link) => Some(Event::Activate(Some(link.to_owned()))),
        _ => None,
    }
}

impl Inbox {
    pub fn listen(self, poster: Poster) {
        std::thread::spawn(move || {
            for stream in self.0.incoming() {
                match stream {
                    Ok(stream) => {
                        if let Some(event) = read_message(stream) {
                            poster.post(event);
                        }
                    }
                    // Don't spin if the pipe breaks.
                    Err(_) => std::thread::sleep(std::time::Duration::from_secs(1)),
                }
            }
        });
    }
}

#[cfg(windows)]
mod imp {
    use super::{Event, Path, Poster, TRAY_FLAG};
    use std::os::windows::ffi::OsStringExt;
    use std::os::windows::process::CommandExt;
    use std::path::PathBuf;
    use std::sync::Arc;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::{FOLDERID_Pictures, FOLDERID_Videos, SHGetKnownFolderPath};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        ASFW_ANY, AllowSetForegroundWindow, SPI_GETCLIENTAREAANIMATION, SPI_GETWORKAREA, SystemParametersInfoW,
    };
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_VALUE: &str = "Aventas Companion";

    /// Settings > Accessibility > Visual effects > Animation effects.
    pub fn animations_enabled() -> bool {
        let mut on = 1i32;
        // SAFETY: for this query Windows writes one BOOL through the pointer,
        // which is valid for the whole call.
        let read =
            unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, std::ptr::from_mut(&mut on).cast(), 0) };
        read == 0 || on != 0
    }

    /// The bottom right corner of the main screen above the taskbar, in pixels.
    pub fn corner() -> Option<[f32; 2]> {
        let mut area = RECT::default();
        // SAFETY: for this query Windows writes one RECT through the pointer,
        // which is valid for the whole call.
        let read = unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, std::ptr::from_mut(&mut area).cast(), 0) };
        (read != 0).then_some([area.right as f32, area.bottom as f32])
    }

    /// The user's Pictures folder, wherever they or OneDrive moved it.
    pub fn pictures() -> Option<PathBuf> {
        folder(&FOLDERID_Pictures)
    }

    pub fn videos() -> Option<PathBuf> {
        folder(&FOLDERID_Videos)
    }

    fn folder(id: &windows_sys::core::GUID) -> Option<PathBuf> {
        let mut path = std::ptr::null_mut();
        // SAFETY: Windows stores a pointer to a new string through the last
        // argument, which is valid for the whole call. A null token means the
        // current user.
        let found = unsafe { SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut path) };
        let folder = (found == 0 && !path.is_null()).then(|| {
            // SAFETY: on success the string is null-terminated, so every read
            // up to the terminator, and the slice before it, is inside it.
            let wide = unsafe {
                let length = (0..).take_while(|&i| *path.add(i) != 0).count();
                std::slice::from_raw_parts(path, length)
            };
            std::ffi::OsString::from_wide(wide).into()
        });
        // SAFETY: the caller frees the string even on failure, null included,
        // and nothing borrows it any more.
        unsafe { CoTaskMemFree(path.cast()) };
        folder
    }

    /// Opens the folder holding `file` with it selected.
    pub fn show_file(file: &Path) {
        // Explorer reads its own quoting, which `arg` would get wrong. File
        // names on Windows can't hold a quote.
        let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", file.display())).spawn();
    }

    /// Lets the running copy take focus on behalf of this launch.
    pub fn allow_foreground() {
        // SAFETY: takes a constant and touches no memory of ours.
        unsafe { AllowSetForegroundWindow(ASFW_ANY) };
    }

    fn executable() -> Option<String> {
        Some(std::env::current_exe().ok()?.to_str()?.to_owned())
    }

    pub fn register_link_handler() {
        let Some(exe) = executable() else { return };
        let register = || -> std::io::Result<()> {
            let (root, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(r"Software\Classes\aventas")?;
            root.set_value("", &"URL:Aventas Companion")?;
            root.set_value("URL Protocol", &"")?;
            let (command, _) = root.create_subkey(r"shell\open\command")?;
            command.set_value("", &format!("\"{exe}\" \"%1\""))
        };
        // Sign-in then falls back to whatever the installer registered.
        let _ = register();
    }

    pub fn set_start_with_windows(on: bool) -> bool {
        let Ok((run, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY) else { return false };
        if on {
            executable().is_some_and(|exe| run.set_value(RUN_VALUE, &format!("\"{exe}\" {TRAY_FLAG}")).is_ok())
        } else {
            match run.delete_value(RUN_VALUE) {
                Err(error) => error.kind() == std::io::ErrorKind::NotFound,
                Ok(()) => true,
            }
        }
    }

    /// Starts the checked installer, which waits for this app to close.
    pub fn run_installer(installer: &Path) -> bool {
        std::process::Command::new(installer).args(["/SILENT", "/NORESTART"]).spawn().is_ok()
    }

    pub struct Tray {
        _icon: TrayIcon,
    }

    impl Tray {
        /// `None` when Windows refuses an icon; closing then really closes.
        pub fn create(poster: &Poster) -> Option<Self> {
            let image = image::load_from_memory(include_bytes!("../assets/tray-32.png")).ok()?.to_rgba8();
            let (width, height) = image.dimensions();
            let icon = Icon::from_rgba(image.into_raw(), width, height).ok()?;
            let open = MenuItem::new("Open Companion", true, None);
            let quit = MenuItem::new("Quit", true, None);
            let menu = Menu::with_items(&[&open, &quit]).ok()?;
            let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
            let events = poster.clone();
            MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
                if event.id == quit_id {
                    events.post(Event::Quit);
                } else if event.id == open_id {
                    events.post(Event::Activate(None));
                }
            })));
            let events = poster.clone();
            TrayIconEvent::set_event_handler(Some(move |event| {
                if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } =
                    event
                {
                    events.post(Event::Activate(None));
                }
            }));
            let icon = TrayIconBuilder::new()
                .with_icon(icon)
                .with_tooltip("Aventas Companion")
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .build()
                .ok()?;
            Some(Self { _icon: icon })
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{Path, Poster};
    use std::path::PathBuf;

    pub fn allow_foreground() {}
    pub fn animations_enabled() -> bool {
        true
    }
    pub fn corner() -> Option<[f32; 2]> {
        None
    }
    pub fn pictures() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("HOME")?).join("Pictures"))
    }
    pub fn videos() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("HOME")?).join("Videos"))
    }
    pub fn show_file(_: &Path) {}
    pub fn register_link_handler() {}
    pub fn set_start_with_windows(_: bool) -> bool {
        true
    }
    pub fn run_installer(_: &Path) -> bool {
        false
    }

    pub struct Tray;
    impl Tray {
        pub fn create(_: &Poster) -> Option<Self> {
            None
        }
    }
}

use imp::allow_foreground;
pub use imp::{
    Tray, animations_enabled, corner, pictures, register_link_handler, run_installer, set_start_with_windows,
    show_file, videos,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inbox_ignores_anything_but_its_own_messages() {
        assert!(matches!(read_message(&b"show\n"[..]), Some(Event::Activate(None))));
        assert!(matches!(read_message(&b"aventas://auth?code=1\n"[..]), Some(Event::Activate(Some(_)))));
        assert!(matches!(read_message(&b"matches\n"[..]), Some(Event::OpenMatches)));
        assert!(matches!(read_message(&b"install\n"[..]), Some(Event::InstallUpdate)));
        assert!(matches!(read_message(&b"later\n"[..]), Some(Event::UpdateLater)));
        assert!(read_message(&b"https://example.test\n"[..]).is_none());
        assert!(read_message(&b"\xff\xfe"[..]).is_none());
        assert!(read_message(&vec![b'a'; 1 << 20][..]).is_none());
    }
}
