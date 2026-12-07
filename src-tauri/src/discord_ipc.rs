//! Discord's local IPC protocol. No OAuth, bot token or user token.
use serde_json::{json, Value};
use std::io;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::time::{timeout, Duration};

fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "Discord IPC rejected the request") }

async fn write_frame<S: AsyncWrite + Unpin>(stream: &mut S, opcode: u32, body: &[u8]) -> io::Result<()> {
    if body.len() > 65536 { return Err(invalid()); }
    stream.write_all(&opcode.to_le_bytes()).await?;
    stream.write_all(&(body.len() as u32).to_le_bytes()).await?;
    stream.write_all(body).await?;
    stream.flush().await
}

async fn receive<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S, nonce: Option<&str>) -> io::Result<()> {
    for _ in 0..32 {
        let opcode = stream.read_u32_le().await?;
        let size = stream.read_u32_le().await? as usize;
        if size > 65536 { return Err(invalid()); }
        let mut body = vec![0; size];
        stream.read_exact(&mut body).await?;
        if opcode == 3 { write_frame(stream, 4, &body).await?; continue; }
        if opcode == 2 { return Err(invalid()); }
        if opcode != 1 { continue; }
        let event: Value = serde_json::from_slice(&body).map_err(|_| invalid())?;
        if event["evt"] == "ERROR" { return Err(invalid()); }
        match nonce {
            None if event["evt"] == "READY" => return Ok(()),
            Some(n) if event["nonce"].as_str() == Some(n) && event["cmd"] == "SET_ACTIVITY" => return Ok(()),
            _ => {}
        }
    }
    Err(invalid())
}

pub async fn handshake<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S, id: &str) -> io::Result<()> {
    timeout(Duration::from_secs(3), async {
        write_frame(stream, 0, json!({"v": 1, "client_id": id}).to_string().as_bytes()).await?;
        receive(stream, None).await
    }).await.map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
}

pub async fn publish<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S, activity: Option<&Value>, nonce: u64) -> io::Result<()> {
    let nonce = nonce.to_string();
    timeout(Duration::from_secs(3), async {
        let payload = json!({"cmd": "SET_ACTIVITY", "args": {"pid": std::process::id(), "activity": activity}, "nonce": nonce});
        write_frame(stream, 1, payload.to_string().as_bytes()).await?;
        receive(stream, Some(&nonce)).await
    }).await.map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
}

#[cfg(windows)]
pub type Connection = tokio::net::windows::named_pipe::NamedPipeClient;
#[cfg(windows)]
pub async fn connect(id: &str) -> io::Result<Connection> {
    for index in 0..10 {
        if let Ok(mut pipe) = tokio::net::windows::named_pipe::ClientOptions::new().open(format!(r"\\.\pipe\discord-ipc-{index}")) {
            handshake(&mut pipe, id).await?;
            return Ok(pipe);
        }
    }
    Err(io::Error::from(io::ErrorKind::NotConnected))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::duplex;

    async fn request(stream: &mut (impl AsyncRead + Unpin)) -> (u32, Value) {
        let op = stream.read_u32_le().await.unwrap();
        let len = stream.read_u32_le().await.unwrap();
        let mut data = vec![0; len as usize];
        stream.read_exact(&mut data).await.unwrap();
        (op, serde_json::from_slice(&data).unwrap())
    }

    #[tokio::test]
    async fn handshake_ping_ack_and_clear() {
        let (mut client, mut server) = duplex(4096);
        let peer = tokio::spawn(async move {
            let (op, req) = request(&mut server).await;
            assert_eq!(op, 0); assert_eq!(req["client_id"], "123456789012345678");
            write_frame(&mut server, 3, b"{}").await.unwrap();
            assert_eq!(request(&mut server).await.0, 4);
            write_frame(&mut server, 1, br#"{"evt":"READY"}"#).await.unwrap();
            for expected in [Some("Swiftplay"), None] {
                let (_, req) = request(&mut server).await;
                assert_eq!(req["args"]["activity"]["details"].as_str(), expected);
                assert_eq!(req["cmd"], "SET_ACTIVITY");
                let response = json!({"cmd":"SET_ACTIVITY", "nonce":req["nonce"]});
                write_frame(&mut server, 1, response.to_string().as_bytes()).await.unwrap();
            }
        });
        handshake(&mut client, "123456789012345678").await.unwrap();
        publish(&mut client, Some(&json!({"details":"Swiftplay"})), 1).await.unwrap();
        publish(&mut client, None, 2).await.unwrap();
        peer.await.unwrap();
    }

    #[tokio::test]
    async fn rejects_errors_and_oversized_frames() {
        for oversized in [false, true] {
            let (mut client, mut server) = duplex(4096);
            let peer = tokio::spawn(async move {
                request(&mut server).await;
                if oversized {
                    server.write_u32_le(1).await.unwrap();
                    server.write_u32_le(65537).await.unwrap();
                } else {
                    write_frame(&mut server, 1, br#"{"evt":"ERROR"}"#).await.unwrap();
                }
            });
            assert!(handshake(&mut client, "123456789012345678").await.is_err());
            peer.await.unwrap();
        }
    }

    #[tokio::test]
    async fn silent_peer_times_out() {
        let (mut client, _server) = duplex(4096);
        assert_eq!(handshake(&mut client, "123456789012345678").await.unwrap_err().kind(), io::ErrorKind::TimedOut);
    }
}
