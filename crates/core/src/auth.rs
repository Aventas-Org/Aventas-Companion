//! Browser sign-in. The app opens `/desktop-link` with a challenge, the
//! signed-in member approves, and the site returns a two-minute single-use code
//! through `aventas://auth`. Only this process holds the matching verifier, so
//! another program that intercepts the link cannot redeem the code.

use std::hint::black_box;
use std::time::{Duration, Instant};

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};
use thiserror::Error;

pub const SCHEME: &str = "aventas";
const SIGN_IN_TTL: Duration = Duration::from_secs(120);

/// A sign-in that is waiting for the browser.
#[derive(Clone)]
pub struct PendingSignIn {
    verifier: String,
    state: String,
    started_at: Instant,
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum LinkError {
    #[error("That link isn't an Aventas sign-in link.")]
    Malformed,
    #[error("That sign-in was started somewhere else. Choose Sign in with browser to start again.")]
    WrongSession,
    #[error("That sign-in link expired. Choose Sign in with browser to start again.")]
    Expired,
}

fn random_token() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    black_box(diff) == 0
}

impl PendingSignIn {
    /// Fails only when the operating system has no randomness to give.
    pub fn start() -> Result<Self, getrandom::Error> {
        Ok(Self { verifier: random_token()?, state: random_token()?, started_at: Instant::now() })
    }

    pub fn verifier(&self) -> &str {
        &self.verifier
    }

    pub fn browser_url(&self, site: &str) -> String {
        let challenge: String = Sha256::digest(&self.verifier).iter().map(|b| format!("{b:02x}")).collect();
        format!("{site}/desktop-link?challenge={challenge}&state={}", self.state)
    }

    /// Returns the code from an `aventas://auth?...` link that answers this sign-in.
    pub fn accept(&self, link: &str) -> Result<String, LinkError> {
        self.accept_at(link, Instant::now())
    }

    fn accept_at(&self, link: &str, now: Instant) -> Result<String, LinkError> {
        let rest = link.strip_prefix("aventas://auth").ok_or(LinkError::Malformed)?;
        // Some browsers normalise the empty path to "/".
        let query = rest.strip_prefix('/').unwrap_or(rest).strip_prefix('?').ok_or(LinkError::Malformed)?;
        let value = |key: &str| {
            query.split('&').find_map(|pair| pair.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v))
        };
        let code = value("code").ok_or(LinkError::Malformed)?;
        if code.len() != 64 || !code.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(LinkError::Malformed);
        }
        if now.saturating_duration_since(self.started_at) > SIGN_IN_TTL {
            return Err(LinkError::Expired);
        }
        let state = value("state").ok_or(LinkError::WrongSession)?;
        if !constant_time_eq(state.as_bytes(), self.state.as_bytes()) {
            return Err(LinkError::WrongSession);
        }
        Ok(code.to_owned())
    }
}

/// True for links this app should act on.
pub fn is_app_link(argument: &str) -> bool {
    argument.starts_with("aventas://") && argument.len() <= 1024
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_site_contract() {
        let pending = PendingSignIn::start().unwrap();
        // VERIFIER in functions/api/desktop-link.ts
        assert!((43..=128).contains(&pending.verifier.len()));
        assert!(pending.verifier.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
        let url = pending.browser_url("https://x.test");
        let challenge = url.split("challenge=").nth(1).unwrap().split('&').next().unwrap();
        assert_eq!(challenge.len(), 64);
        assert!(challenge.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
    }

    #[test]
    fn accepts_only_its_own_state() {
        let pending = PendingSignIn::start().unwrap();
        let code = "a".repeat(64);
        for prefix in ["aventas://auth?", "aventas://auth/?"] {
            assert_eq!(pending.accept(&format!("{prefix}code={code}&state={}", pending.state)).as_ref(), Ok(&code));
        }
        assert_eq!(pending.accept(&format!("aventas://auth?code={code}&state=nope")), Err(LinkError::WrongSession));
        assert_eq!(pending.accept(&format!("aventas://auth?code={code}")), Err(LinkError::WrongSession));
        for bad in ["https://auth?code=1", "aventas://auth", "aventas://auth?code=zz&state=1", "aventas://authx?code=1"]
        {
            assert_eq!(pending.accept(bad), Err(LinkError::Malformed), "{bad}");
        }
    }

    #[test]
    fn rejects_same_length_state_mismatch() {
        let pending = PendingSignIn::start().unwrap();
        let code = "a".repeat(64);
        let mut altered = pending.state.as_bytes().to_vec();
        altered[0] = if altered[0] == b'a' { b'b' } else { b'a' };
        let wrong_state = std::str::from_utf8(&altered).unwrap();
        assert_eq!(
            pending.accept(&format!("aventas://auth?code={code}&state={wrong_state}")),
            Err(LinkError::WrongSession)
        );
        assert!(constant_time_eq(b"abc", b"abc"));
        assert!(!constant_time_eq(b"abc", b"abd"));
        assert!(!constant_time_eq(b"abc", b"ab"));
    }

    #[test]
    fn rejects_expired_sign_in() {
        let pending = PendingSignIn::start().unwrap();
        let code = "a".repeat(64);
        let link = format!("aventas://auth?code={code}&state={}", pending.state);

        assert_eq!(pending.accept_at(&link, pending.started_at + SIGN_IN_TTL).as_ref(), Ok(&code));
        assert_eq!(
            pending.accept_at(&link, pending.started_at + SIGN_IN_TTL + Duration::from_secs(1)),
            Err(LinkError::Expired)
        );
    }
}
