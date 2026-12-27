//! Shows on Discord that the player is in a game, over the local connection
//! Discord offers to programs on the same computer. Nothing goes over the
//! internet from here, and nothing about the player's stats is included.

use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

/// The Discord application whose name is shown. Baked in by CI; builds without
/// it don't offer the feature.
const APPLICATION: Option<&str> = option_env!("AVENTAS_DISCORD_APP_ID");

const HANDSHAKE: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
/// Discord's replies are small; anything bigger isn't Discord.
const MAX_REPLY: u32 = 64 * 1024;
/// Discord may start, or restart, while the game is running.
const RENEW: Duration = Duration::from_secs(30);

fn application() -> Option<&'static str> {
    APPLICATION.filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
}

pub fn available() -> bool {
    cfg!(windows) && application().is_some()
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
    let refused = serde_json::from_slice::<Value>(&body).is_ok_and(|reply| reply["evt"] == "ERROR");
    if kind == CLOSE || refused { Err(io::ErrorKind::ConnectionRefused.into()) } else { Ok(()) }
}

fn greet(pipe: &mut (impl Read + Write), application: &str) -> io::Result<()> {
    send(pipe, HANDSHAKE, &json!({ "v": 1, "client_id": application }))?;
    receive(pipe)
}

/// Shows the player as in a game since `since`, in Unix milliseconds.
fn show(pipe: &mut (impl Read + Write), since: i64) -> io::Result<()> {
    let activity = json!({
        "details": "Playing VALORANT",
        "state": "Tracked by Aventas",
        "timestamps": { "start": since },
        "buttons": [{ "label": "See Aventas Companion", "url": format!("{}/tracker", crate::SITE) }],
    });
    let arguments = json!({ "pid": std::process::id(), "activity": activity });
    send(pipe, FRAME, &json!({ "cmd": "SET_ACTIVITY", "args": arguments, "nonce": since.to_string() }))?;
    receive(pipe)
}

#[cfg(windows)]
fn connect() -> Option<std::fs::File> {
    // Each running Discord, such as the beta beside the normal one, takes the
    // next number.
    (0..10).find_map(|n| {
        std::fs::OpenOptions::new().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{n}")).ok()
    })
}

#[cfg(not(windows))]
fn connect() -> Option<std::fs::File> {
    None
}

fn run(wanted: &Receiver<Option<i64>>, application: &str) {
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
            continue;
        };
        if pipe.is_none() {
            pipe = connect().and_then(|mut fresh| greet(&mut fresh, application).ok().map(|()| fresh));
        }
        if pipe.as_mut().is_some_and(|pipe| show(pipe, start).is_err()) {
            pipe = None;
        }
    }
}

/// The player's Discord status, kept up to date on a thread of its own.
pub struct Presence {
    wanted: Sender<Option<i64>>,
    shown: Option<i64>,
}

impl Presence {
    /// `None` where this build or system can't show a status.
    pub fn start() -> Option<Self> {
        let application = application().filter(|_| available())?;
        let (wanted, changes) = channel();
        thread::spawn(move || run(&changes, application));
        Some(Self { wanted, shown: None })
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
        assert_eq!(sent["args"]["activity"]["state"], "Tracked by Aventas");
    }

    #[test]
    fn refusals_and_nonsense_are_errors() {
        assert!(greet(&mut Fake::new(CLOSE, &json!({ "code": 4000 })), "1").is_err());
        assert!(show(&mut Fake::new(FRAME, &json!({ "evt": "ERROR" })), 0).is_err());
        let mut huge = Fake::new(FRAME, &json!({}));
        huge.replies.get_mut()[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(receive(&mut huge).is_err());
    }
}
