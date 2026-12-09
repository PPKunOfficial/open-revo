//! IPC protocol between the OpenRevo UI and the privileged Linux EC daemon.
//!
//! The daemon is the only component that talks to `/proc/acpi/call` (root),
//! because ACPI method invocation requires CAP_SYS_ADMIN. The UI connects to a
//! Unix socket and sends newline-delimited JSON requests.

use serde::{Deserialize, Serialize};

/// Default daemon socket. Override with `OPENREVO_EC_SOCKET`.
pub const DEFAULT_SOCKET: &str = "/run/openrevo/ec.sock";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum EcRequest {
    Ping,
    Read { addr: u16 },
    Write { addr: u16, val: u8 },
    ReadMany { addrs: Vec<u16> },
    WriteMany { pairs: Vec<(u16, u8)> },
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EcResponse {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl EcResponse {
    pub fn ok() -> Self {
        Self { ok: true, ..Default::default() }
    }

    pub fn err(msg: impl Into<String>) -> Self {
        Self { ok: false, error: Some(msg.into()), ..Default::default() }
    }
}

#[cfg(unix)]
fn socket_path() -> String {
    std::env::var("OPENREVO_EC_SOCKET").unwrap_or_else(|_| DEFAULT_SOCKET.to_string())
}

/// Sends one request and waits for one response. Reconnects once on failure.
#[cfg(unix)]
pub fn request(req: &EcRequest) -> Option<EcResponse> {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixStream;
    use std::sync::Mutex;

    static CONN: Mutex<Option<UnixStream>> = Mutex::new(None);

    let line = serde_json::to_string(req).ok()?;
    let mut guard = CONN.lock().ok()?;

    for attempt in 0..2 {
        if guard.is_none() {
            *guard = UnixStream::connect(socket_path()).ok();
        }
        let stream = guard.as_mut()?;

        let sent = stream.write_all(line.as_bytes()).is_ok()
            && stream.write_all(b"\n").is_ok()
            && stream.flush().is_ok();
        if !sent {
            *guard = None;
            if attempt == 0 {
                continue;
            }
            return None;
        }

        let cloned = match stream.try_clone() {
            Ok(s) => s,
            Err(_) => {
                *guard = None;
                if attempt == 0 {
                    continue;
                }
                return None;
            }
        };
        let mut reader = BufReader::new(cloned);
        let mut buf = String::new();
        match reader.read_line(&mut buf) {
            Ok(0) | Err(_) => {
                *guard = None;
                if attempt == 0 {
                    continue;
                }
                return None;
            }
            Ok(_) => return serde_json::from_str(&buf).ok(),
        }
    }

    None
}

/// Returns true when the Linux EC daemon is reachable.
pub fn ping() -> bool {
    #[cfg(unix)]
    {
        return matches!(request(&EcRequest::Ping), Some(r) if r.ok);
    }
    #[cfg(not(unix))]
    {
        false
    }
}

pub fn read(addr: u16) -> Option<u8> {
    #[cfg(unix)]
    {
        return request(&EcRequest::Read { addr }).and_then(|r| if r.ok { r.value } else { None });
    }
    #[cfg(not(unix))]
    {
        let _ = addr;
        None
    }
}

pub fn write(addr: u16, val: u8) -> bool {
    #[cfg(unix)]
    {
        return matches!(request(&EcRequest::Write { addr, val }), Some(r) if r.ok);
    }
    #[cfg(not(unix))]
    {
        let _ = (addr, val);
        false
    }
}

pub fn read_many(addrs: &[u16]) -> Option<Vec<u8>> {
    #[cfg(unix)]
    {
        return request(&EcRequest::ReadMany { addrs: addrs.to_vec() })
            .and_then(|r| if r.ok { r.values } else { None });
    }
    #[cfg(not(unix))]
    {
        let _ = addrs;
        None
    }
}

pub fn write_many(pairs: &[(u16, u8)]) -> bool {
    #[cfg(unix)]
    {
        return matches!(
            request(&EcRequest::WriteMany { pairs: pairs.to_vec() }),
            Some(r) if r.ok
        );
    }
    #[cfg(not(unix))]
    {
        let _ = pairs;
        false
    }
}
