//! Bounded Poppler layout extraction for the two PDF admission paths.
//! The only document transport is an anonymous local socket. Neither the PDF
//! nor the layout or converter diagnostics go into files, argv or refusals.

use super::{OraclePin, mirror_role_check, ref_at};
use crate::clock::MonotonicTick;
use crate::sources::southern_prices::PdfTextExtractor;
use fforest_core::ids::Sha256;
use fforest_core::refusal::{REF_526, REF_553, Refusal};
use fforest_core::sha256::Sha256Hasher;
use std::fs::File;
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[cfg(test)]
pub(crate) mod tests;

#[derive(Clone, Copy)]
pub struct PdfLimits {
    pub max_pdf_bytes: u64,
    pub max_layout_bytes: u64,
    /// Maximum time for each child process, including the version probe.
    pub timeout: Duration,
}

pub struct PinnedPdfText {
    mirror_uid: u32,
    pin: OraclePin,
    limits: PdfLimits,
}

fn unpinned() -> Refusal {
    ref_at(REF_526, "mirror.pdftotext.pin")
}

fn failed(_: io::Error) -> Refusal {
    ref_at(REF_553, "mirror.pdftotext.io")
}

impl PinnedPdfText {
    /// Supply the configured mirror UID and an independently approved FF-ORA
    /// pin. The version is the complete number following "pdftotext version ".
    pub fn new(mirror_uid: u32, pin: &OraclePin, limits: PdfLimits) -> Result<Self, Refusal> {
        mirror_role_check(mirror_uid)?;
        if pin.tool != "pdftotext"
            || !pin.path.is_absolute()
            || pin.expected_version.trim().is_empty()
        {
            return Err(unpinned());
        }
        if limits.max_pdf_bytes == 0 || limits.max_layout_bytes == 0 || limits.timeout.is_zero() {
            return Err(ref_at(REF_553, "mirror.pdftotext.limits"));
        }
        let tool = Self {
            mirror_uid,
            pin: pin.clone(),
            limits,
        };
        // Poppler writes its version banner to stderr. During conversion
        // stderr is discarded so that a malformed document cannot leak text.
        let banner = tool.run(None).map_err(|_| unpinned())?;
        let version = std::str::from_utf8(&banner)
            .ok()
            .and_then(|s| s.lines().next())
            .and_then(|s| s.strip_prefix("pdftotext version "));
        if version != Some(pin.expected_version.as_str()) {
            return Err(unpinned());
        }
        Ok(tool)
    }

    fn checked_binary(&self) -> Result<File, Refusal> {
        if !self.pin.path.is_file() {
            return Err(unpinned());
        }
        let mut file = File::open(&self.pin.path).map_err(|_| unpinned())?;
        let mut hash = Sha256Hasher::new();
        let mut buf = [0; 16384];
        loop {
            let n = file.read(&mut buf).map_err(|_| unpinned())?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        if hash.finalize() != self.pin.expected_sha256 {
            return Err(unpinned());
        }
        Ok(file)
    }

    fn run(&self, pdf: Option<&[u8]>) -> Result<Vec<u8>, Refusal> {
        let binary = self.checked_binary()?;
        // On Linux execute the open, checked file even if a package update
        // replaces the original pathname between the digest and exec.
        #[cfg(target_os = "linux")]
        let mut command = {
            use std::os::fd::AsRawFd;
            Command::new(format!("/proc/self/fd/{}", binary.as_raw_fd()))
        };
        #[cfg(not(target_os = "linux"))]
        let mut command = Command::new(&self.pin.path);
        command.env_clear().env("LC_ALL", "C");
        let (input, limit) = if let Some(bytes) = pdf {
            command.args(["-layout", "-", "-"]);
            (bytes, self.limits.max_layout_bytes)
        } else {
            command.arg("-v");
            (&[][..], 8192)
        };
        let result = exchange(command, input, pdf.is_none(), limit, self.limits.timeout);
        drop(binary);
        // Refuse a change during execution even if the old copy succeeded.
        self.checked_binary()?;
        result
    }
}

impl PdfTextExtractor for PinnedPdfText {
    fn tool_name(&self) -> &str {
        &self.pin.tool
    }
    fn tool_version(&self) -> &str {
        &self.pin.expected_version
    }
    fn tool_sha256(&self) -> Sha256 {
        self.pin.expected_sha256
    }
    fn extract_layout(&self, pdf: &[u8]) -> Result<Vec<u8>, Refusal> {
        mirror_role_check(self.mirror_uid)?;
        if pdf.is_empty() || pdf.len() as u64 > self.limits.max_pdf_bytes {
            return Err(ref_at(REF_553, "mirror.pdftotext.input_size"));
        }
        self.run(Some(pdf))
    }
}

fn exchange(
    mut command: Command,
    input: &[u8],
    banner: bool,
    limit: u64,
    timeout: Duration,
) -> Result<Vec<u8>, Refusal> {
    let (mut local, peer) = UnixStream::pair().map_err(failed)?;
    local.set_nonblocking(true).map_err(failed)?;
    let output = Stdio::from(OwnedFd::from(peer.try_clone().map_err(failed)?));
    command.stdin(Stdio::from(OwnedFd::from(peer)));
    if banner {
        command.stdout(Stdio::null()).stderr(output);
    } else {
        command.stdout(output).stderr(Stdio::null());
    }
    let mut child = command.spawn().map_err(failed)?;
    drop(command); // Close our copies of the child's endpoints so EOF is visible.
    let result = pump(&mut child, &mut local, input, limit, timeout);
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

// Interleave both directions. Waiting for a large PDF to finish writing
// before draining stdout can deadlock when both kernel buffers are full.
fn pump(
    child: &mut Child,
    socket: &mut UnixStream,
    mut input: &[u8],
    limit: u64,
    timeout: Duration,
) -> Result<Vec<u8>, Refusal> {
    use io::ErrorKind::{Interrupted, WouldBlock};
    let start = MonotonicTick::now();
    let mut output = Vec::new();
    let mut buf = [0; 16384];
    let mut sent = false;
    let mut eof = false;
    loop {
        if MonotonicTick::now().saturating_duration_since(start) >= timeout {
            return Err(ref_at(REF_553, "mirror.pdftotext.timeout"));
        }
        let mut progress = false;
        if !input.is_empty() {
            match socket.write(input) {
                Ok(0) => return Err(ref_at(REF_553, "mirror.pdftotext.short_write")),
                Ok(n) => {
                    input = &input[n..];
                    progress = true;
                }
                Err(e) if matches!(e.kind(), WouldBlock | Interrupted) => {}
                Err(e) => return Err(failed(e)),
            }
        }
        if !sent && input.is_empty() {
            socket.shutdown(Shutdown::Write).map_err(failed)?;
            sent = true;
        }
        if !eof {
            match socket.read(&mut buf) {
                Ok(0) => eof = true,
                Ok(n) => {
                    if n as u64 > limit - output.len() as u64 {
                        return Err(ref_at(REF_553, "mirror.pdftotext.output_size"));
                    }
                    output.extend_from_slice(&buf[..n]);
                    progress = true;
                }
                Err(e) if matches!(e.kind(), WouldBlock | Interrupted) => {}
                Err(e) => return Err(failed(e)),
            }
        }
        if let Some(status) = child.try_wait().map_err(failed)? {
            if !status.success() || !sent {
                return Err(ref_at(REF_553, "mirror.pdftotext.exit"));
            }
            if eof {
                return Ok(output);
            }
        }
        if !progress {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}
