//! OpenRevo Linux EC daemon.
//!
//! Runs as root, owns `/proc/acpi/call`, and exposes a small JSON-over-Unix-socket
//! API so the unprivileged UI can read/write EC registers. The firmware-sanctioned
//! ACPI methods `\_SB.INOU.ECRR` / `\_SB.INOU.ECRW` are used (16-bit EC addresses,
//! MMIO window 0xFED50000), matching the Windows UWACPIDriver register map.
//!
//! Usage:
//!   OPENREVO_EC_SOCKET=/tmp/openrevo-ec.sock OPENREVO_EC_DEV=1 \
//!     openrevo-ec-daemon
//!
//! Environment:
//!   OPENREVO_EC_SOCKET       socket path (default /run/openrevo/ec.sock)
//!   OPENREVO_EC_DEV=1        chmod socket 0666 instead of 0660 (development)
//!   OPENREVO_ACPI_CALL_KO    path to a locally built acpi_call.ko to insmod
//!   OPENREVO_EC_READ_METHOD  ACPI read method (default \_SB.INOU.ECRR)
//!   OPENREVO_EC_WRITE_METHOD ACPI write method (default \_SB.INOU.ECRW)

#[cfg(unix)]
fn main() {
    use openrevo_core::driver::ec_ipc::{EcRequest, EcResponse};
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::Path;
    use std::sync::Mutex;

    const CALL_PATH: &str = "/proc/acpi/call";
    /// INOU _CRS declares a 0x1000-byte MMIO window at 0xFED50000.
    const INOU_EC_MAX_ADDR: u16 = 0x0FFF;

    static EC_LOCK: Mutex<()> = Mutex::new(());

    fn validate_addr(addr: u16) -> Result<(), String> {
        if addr > INOU_EC_MAX_ADDR {
            Err(format!(
                "EC address 0x{addr:04X} is outside the INOU window (0x0000..=0x0FFF)"
            ))
        } else {
            Ok(())
        }
    }

    fn read_method() -> String {
        std::env::var("OPENREVO_EC_READ_METHOD")
            .unwrap_or_else(|_| r"\_SB.INOU.ECRR".to_string())
    }

    fn write_method() -> String {
        std::env::var("OPENREVO_EC_WRITE_METHOD")
            .unwrap_or_else(|_| r"\_SB.INOU.ECRW".to_string())
    }

    fn ensure_acpi_call() -> Result<(), String> {
        if Path::new(CALL_PATH).exists() {
            return Ok(());
        }

        let loaded = match std::env::var("OPENREVO_ACPI_CALL_KO") {
            Ok(ko) if Path::new(&ko).is_file() => {
                std::process::Command::new("insmod").arg(ko).status()
            }
            _ => std::process::Command::new("modprobe")
                .arg("acpi_call")
                .status(),
        };

        match loaded {
            Ok(status) if status.success() => {}
            Ok(status) => {
                return Err(format!(
                    "failed to load acpi_call (exit {}). Install acpi_call for the running kernel \
                     or set OPENREVO_ACPI_CALL_KO to a locally built module.",
                    status.code().unwrap_or(-1)
                ))
            }
            Err(e) => return Err(format!("failed to run module loader: {e}")),
        }

        if Path::new(CALL_PATH).exists() {
            Ok(())
        } else {
            Err("acpi_call loaded but /proc/acpi/call is still missing".to_string())
        }
    }

    fn invoke(line: &str) -> Result<Vec<u8>, String> {
        std::fs::write(CALL_PATH, format!("{line}\n")).map_err(|e| format!("write {CALL_PATH}: {e}"))?;
        std::fs::read(CALL_PATH).map_err(|e| format!("read {CALL_PATH}: {e}"))
    }

    /// acpi_call reports `0x1A\0called` (the buffer is reused without a clean
    /// reset), so cut at the first NUL and tolerate a trailing "called".
    fn parse_value(raw: &[u8]) -> Option<u8> {
        let first = raw.split(|b| *b == 0).next()?;
        let text = std::str::from_utf8(first).ok()?.trim();
        let text = text.trim_end_matches("called").trim();
        let digits = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"))?;
        u8::from_str_radix(digits, 16).ok()
    }

    fn read_ec(addr: u16) -> Result<u8, String> {
        validate_addr(addr)?;
        let _guard = EC_LOCK.lock().map_err(|_| "EC lock poisoned".to_string())?;
        let raw = invoke(&format!("{} 0x{:X}", read_method(), addr))?;
        parse_value(&raw).ok_or_else(|| {
            format!(
                "ECRR 0x{:X} failed: {}",
                addr,
                String::from_utf8_lossy(&raw).replace('\0', "\\0").trim()
            )
        })
    }

    fn write_ec(addr: u16, val: u8) -> Result<(), String> {
        validate_addr(addr)?;
        let _guard = EC_LOCK.lock().map_err(|_| "EC lock poisoned".to_string())?;
        eprintln!("openrevo-ec-daemon: ECRW 0x{addr:04X} <- 0x{val:02X}");
        let raw = invoke(&format!("{} 0x{:X} 0x{:X}", write_method(), addr, val))?;
        let text = String::from_utf8_lossy(&raw);
        if text.contains("Error") || text.contains("failed") {
            Err(text.replace('\0', "\\0").trim().to_string())
        } else {
            Ok(())
        }
    }

    fn dispatch(req: &EcRequest) -> EcResponse {
        match req {
            EcRequest::Ping => EcResponse::ok(),
            EcRequest::Read { addr } => match read_ec(*addr) {
                Ok(mut v) => {
                    v = v & 0xFF;
                    EcResponse { ok: true, value: Some(v), ..Default::default() }
                }
                Err(e) => EcResponse::err(e),
            },
            EcRequest::Write { addr, val } => match write_ec(*addr, *val) {
                Ok(()) => EcResponse::ok(),
                Err(e) => EcResponse::err(e),
            },
            EcRequest::ReadMany { addrs } => {
                let mut out = Vec::with_capacity(addrs.len());
                for addr in addrs {
                    match read_ec(*addr) {
                        Ok(v) => out.push(v),
                        Err(e) => return EcResponse::err(e),
                    }
                }
                EcResponse { ok: true, values: Some(out), ..Default::default() }
            }
            EcRequest::WriteMany { pairs } => {
                for (addr, val) in pairs {
                    if let Err(e) = write_ec(*addr, *val) {
                        return EcResponse::err(e);
                    }
                }
                EcResponse::ok()
            }
        }
    }

    fn handle_client(stream: UnixStream) {
        let reader = match stream.try_clone() {
            Ok(s) => BufReader::new(s),
            Err(_) => return,
        };
        let mut writer = stream;

        for line in reader.lines() {
            let line = match line {
                Ok(l) => l,
                Err(_) => break,
            };
            if line.trim().is_empty() {
                continue;
            }

            let response = match serde_json::from_str::<EcRequest>(&line) {
                Ok(req) => dispatch(&req),
                Err(e) => EcResponse::err(format!("bad request: {e}")),
            };

            let encoded = match serde_json::to_string(&response) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("openrevo-ec-daemon: serialize response failed: {e}");
                    break;
                }
            };
            if writeln!(writer, "{encoded}").is_err() {
                break;
            }
        }
    }

    fn run() -> Result<(), String> {
        ensure_acpi_call()?;

        let socket = std::env::var("OPENREVO_EC_SOCKET")
            .unwrap_or_else(|_| openrevo_core::driver::ec_ipc::DEFAULT_SOCKET.to_string());
        if let Some(parent) = Path::new(&socket).parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        let _ = std::fs::remove_file(&socket);

        let listener =
            UnixListener::bind(&socket).map_err(|e| format!("bind {socket}: {e}"))?;

        let dev_mode = std::env::var("OPENREVO_EC_DEV").ok().as_deref() == Some("1");
        let mode = if dev_mode { 0o666 } else { 0o660 };
        std::fs::set_permissions(&socket, PermissionsExt::from_mode(mode))
            .map_err(|e| format!("chmod {socket}: {e}"))?;

        if !dev_mode {
            // Best-effort group ownership so members of "openrevo" can use the socket.
            let _ = std::process::Command::new("chgrp")
                .arg("openrevo")
                .arg(&socket)
                .status();
        }

        eprintln!(
            "openrevo-ec-daemon: listening on {socket} (mode {:o}, read={}, write={})",
            mode,
            read_method(),
            write_method()
        );

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    std::thread::spawn(move || handle_client(stream));
                }
                Err(e) => eprintln!("openrevo-ec-daemon: accept failed: {e}"),
            }
        }

        Ok(())
    }

    if let Err(e) = run() {
        eprintln!("openrevo-ec-daemon: fatal: {e}");
        std::process::exit(1);
    }
}

#[cfg(not(unix))]
fn main() {
    eprintln!("openrevo-ec-daemon is only supported on Linux/Unix");
}
