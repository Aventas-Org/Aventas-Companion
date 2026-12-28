//! Shows on Discord that the player is in a game, over the local connection
//! Discord offers to programs on the same computer. Nothing goes over the
//! internet from here, and nothing about the player's stats is included.

use std::fs::File;
use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

/// The "Aventas Tracker" application on Discord, whose name is shown. The ID is
/// public.
const APPLICATION: &str = "1586764947965214974";

/// What Discord calls its connections, before their number.
const PIPE: &str = "discord-ipc";

const HANDSHAKE: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
/// Discord's replies are small; anything bigger isn't Discord.
const MAX_REPLY: u32 = 64 * 1024;
/// Discord may start, or restart, while the game is running.
const RENEW: Duration = Duration::from_secs(30);
/// Another program can hold Discord's connection and never answer.
const ANSWER: Duration = Duration::from_secs(5);

/// How the last attempt to reach Discord went.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Link {
    /// Nothing to show, so Discord hasn't been asked.
    #[default]
    Idle,
    Connecting,
    /// No Discord on this computer answered.
    Missing,
    /// Discord answered, and this is why it said no.
    Refused(String),
    Shown,
}

pub fn available() -> bool {
    cfg!(windows)
}

fn send(pipe: &mut impl Write, kind: u32, body: &Value) -> io::Result<()> {
    let body = body.to_string();
    let mut message = Vec::with_capacity(8 + body.len());
    message.extend(kind.to_le_bytes());
    message.extend((body.len() as u32).to_le_bytes());
    message.extend(body.as_bytes());
    // One write, so Discord never sees half a header.
    pipe.write_all(&message)?;
    pipe.flush()
}

/// Reads one reply, failing if Discord refused what was sent.
fn receive(pipe: &mut impl Read) -> io::Result<()> {
    let mut header = [0; 8];
    pipe.read_exact(&mut header)?;
    let [a, b, c, d, e, f, g, h] = header;
    let (kind, length) = (u32::from_le_bytes([a, b, c, d]), u32::from_le_bytes([e, f, g, h]));
    if length > MAX_REPLY {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut body = vec![0; length as usize];
    pipe.read_exact(&mut body)?;
    let reply: Value = serde_json::from_slice(&body).unwrap_or_default();
    if kind != CLOSE && reply["evt"] != "ERROR" {
        return Ok(());
    }
    let why = if kind == CLOSE { &reply } else { &reply["data"] };
    let message = why["message"].as_str().unwrap_or("no reason given");
    Err(io::Error::new(io::ErrorKind::ConnectionRefused, format!("{message} ({})", why["code"])))
}

fn greet(pipe: &mut (impl Read + Write), application: &str) -> io::Result<()> {
    send(pipe, HANDSHAKE, &json!({ "v": 1, "client_id": application }))?;
    receive(pipe)
}

/// Shows the player as in a game since `since`, in Unix milliseconds.
fn show(pipe: &mut (impl Read + Write), since: i64) -> io::Result<()> {
    let activity = json!({
        "details": "Playing VALORANT",
        "state": "With Aventas Companion",
        "timestamps": { "start": since },
        "buttons": [{ "label": "See Aventas Companion", "url": format!("{}/tracker", crate::SITE) }],
    });
    let arguments = json!({ "pid": std::process::id(), "activity": activity });
    send(pipe, FRAME, &json!({ "cmd": "SET_ACTIVITY", "args": arguments, "nonce": since.to_string() }))?;
    receive(pipe)
}

/// Each running Discord, such as the beta beside the normal one, takes the
/// next number after `name`.
#[cfg(windows)]
fn open(name: &str) -> impl Iterator<Item = File> {
    (0..10).filter_map(move |n| File::options().read(true).write(true).open(format!(r"\\.\pipe\{name}-{n}")).ok())
}

#[cfg(not(windows))]
fn open(_: &str) -> impl Iterator<Item = File> {
    std::iter::empty()
}

/// Greets on a thread of its own, since reading from a pipe has no time limit.
fn greet_in_time(mut pipe: File, application: &'static str) -> io::Result<File> {
    let (done, answer) = channel();
    thread::spawn(move || done.send(greet(&mut pipe, application).map(|()| pipe)));
    answer.recv_timeout(ANSWER).unwrap_or_else(|_| Err(io::ErrorKind::TimedOut.into()))
}

/// The first Discord that accepts the application.
fn connect(name: &str, application: &'static str) -> Result<File, Link> {
    let mut failure = Link::Missing;
    for pipe in open(name) {
        match greet_in_time(pipe, application) {
            Ok(pipe) => return Ok(pipe),
            Err(error) => failure = failed(&error).unwrap_or(failure),
        }
    }
    Err(failure)
}

fn failed(error: &io::Error) -> Option<Link> {
    (error.kind() == io::ErrorKind::ConnectionRefused).then(|| Link::Refused(error.to_string()))
}

fn run(wanted: &Receiver<Option<i64>>, link: &Mutex<Link>, name: &str, application: &'static str) {
    let report = |now| *link.lock().unwrap_or_else(PoisonError::into_inner) = now;
    let mut since = None;
    let mut pipe = None;
    loop {
        let news = if since.is_some() { wanted.recv_timeout(RENEW) } else { wanted.recv().map_err(Into::into) };
        match news {
            Ok(change) => since = change,
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let Some(start) = since else {
            // Discord clears the status when the connection closes.
            pipe = None;
            report(Link::Idle);
            continue;
        };
        // A pipe left from before may belong to a Discord that has since closed.
        if let Some(open) = pipe.as_mut() {
            if show(open, start).is_ok() {
                report(Link::Shown);
                continue;
            }
            pipe = None;
        }
        report(Link::Connecting);
        report(match connect(name, application) {
            Ok(mut fresh) => match show(&mut fresh, start) {
                Ok(()) => {
                    pipe = Some(fresh);
                    Link::Shown
                }
                Err(error) => failed(&error).unwrap_or(Link::Missing),
            },
            Err(link) => link,
        });
    }
}

/// The player's Discord status, kept up to date on a thread of its own.
pub struct Presence {
    wanted: Sender<Option<i64>>,
    shown: Option<i64>,
    link: Arc<Mutex<Link>>,
}

impl Presence {
    /// `None` where the system can't show a status.
    pub fn start() -> Option<Self> {
        if !available() {
            return None;
        }
        Some(Self::over(PIPE, APPLICATION))
    }

    fn over(name: &'static str, application: &'static str) -> Self {
        let (wanted, changes) = channel();
        let link = Arc::new(Mutex::new(Link::Idle));
        let reports = link.clone();
        thread::spawn(move || run(&changes, &reports, name, application));
        Self { wanted, shown: None, link }
    }

    pub fn link(&self) -> Link {
        self.link.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// When the current game was noticed, or `None` to show nothing.
    pub fn set(&mut self, since: Option<i64>) {
        if self.shown != since {
            self.shown = since;
            let _ = self.wanted.send(since);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Discord's side of the connection: canned replies, and what it was sent.
    struct Fake {
        replies: io::Cursor<Vec<u8>>,
        sent: Vec<u8>,
    }

    impl Fake {
        fn new(kind: u32, reply: &Value) -> Self {
            let mut replies = Vec::new();
            send(&mut replies, kind, reply).unwrap();
            Self { replies: io::Cursor::new(replies), sent: Vec::new() }
        }
    }

    impl Read for Fake {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.replies.read(buffer)
        }
    }

    impl Write for Fake {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.sent.write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn speaks_discords_framing() {
        let mut discord = Fake::new(FRAME, &json!({ "evt": "READY" }));
        greet(&mut discord, "123").unwrap();
        assert_eq!(discord.sent[..4], HANDSHAKE.to_le_bytes());
        assert_eq!(discord.sent[4..8], (discord.sent.len() as u32 - 8).to_le_bytes());
        let hello: Value = serde_json::from_slice(&discord.sent[8..]).unwrap();
        assert_eq!(hello, json!({ "v": 1, "client_id": "123" }));

        let mut discord = Fake::new(FRAME, &json!({ "evt": null }));
        show(&mut discord, 1_800_000_000_000).unwrap();
        let sent: Value = serde_json::from_slice(&discord.sent[8..]).unwrap();
        assert_eq!(sent["cmd"], "SET_ACTIVITY");
        assert_eq!(sent["args"]["activity"]["state"], "With Aventas Companion");
    }

    #[test]
    fn refusals_and_nonsense_are_errors() {
        let closed = json!({ "code": 4000, "message": "Invalid Client ID" });
        let error = greet(&mut Fake::new(CLOSE, &closed), "1").unwrap_err();
        assert_eq!(failed(&error), Some(Link::Refused("Invalid Client ID (4000)".into())));
        let refused = json!({ "evt": "ERROR", "data": { "code": 4002, "message": "Bad activity" } });
        let error = show(&mut Fake::new(FRAME, &refused), 0).unwrap_err();
        assert_eq!(failed(&error), Some(Link::Refused("Bad activity (4002)".into())));
        let mut huge = Fake::new(FRAME, &json!({}));
        huge.replies.get_mut()[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(receive(&mut huge).is_err());
    }

    /// Real Windows pipes, with a program that hangs up holding the first one.
    #[cfg(windows)]
    #[test]
    fn finds_discord_past_another_program() {
        use std::os::windows::io::FromRawHandle;
        use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
        use windows_sys::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
        use windows_sys::Win32::System::Pipes::{ConnectNamedPipe, CreateNamedPipeW};

        fn listen(name: &str) -> File {
            let name: Vec<u16> = format!(r"\\.\pipe\{name}").encode_utf16().chain([0]).collect();
            // SAFETY: `name` ends in a zero and outlives the call.
            let handle =
                unsafe { CreateNamedPipeW(name.as_ptr(), PIPE_ACCESS_DUPLEX, 0, 1, 4096, 4096, 0, std::ptr::null()) };
            assert_ne!(handle, INVALID_HANDLE_VALUE);
            // SAFETY: the handle was just made and nothing else owns it.
            unsafe { File::from_raw_handle(handle) }
        }
        fn accept(pipe: &File) {
            use std::os::windows::io::AsRawHandle;
            // SAFETY: `pipe` keeps the handle open. Failing means the app got there first.
            unsafe { ConnectNamedPipe(pipe.as_raw_handle(), std::ptr::null_mut()) };
        }
        fn read(pipe: &mut File) -> Value {
            let mut header = [0; 8];
            pipe.read_exact(&mut header).unwrap();
            let mut body = vec![0; u32::from_le_bytes(header[4..].try_into().unwrap()) as usize];
            pipe.read_exact(&mut body).unwrap();
            serde_json::from_slice(&body).unwrap()
        }

        let (other, mut discord) = (listen("aventas-test-0"), listen("aventas-test-1"));
        thread::spawn(move || accept(&other));
        let mut presence = Presence::over("aventas-test", "123");
        presence.set(Some(1_800_000_000_000));
        accept(&discord);
        assert_eq!(read(&mut discord)["client_id"], "123");
        send(&mut discord, FRAME, &json!({ "evt": "READY" })).unwrap();
        assert_eq!(read(&mut discord)["args"]["activity"]["details"], "Playing VALORANT");
        send(&mut discord, FRAME, &json!({ "evt": null })).unwrap();
        for _ in 0..100 {
            if presence.link() == Link::Shown {
                return;
            }
            thread::sleep(Duration::from_millis(50));
        }
        panic!("still {:?}", presence.link());
    }
}
