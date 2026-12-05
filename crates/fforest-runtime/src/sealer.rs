//! Narrow safe sealer-facing OS boundary APIs (BD-072; LEAD DECISION B3D-WP-02b-04).
//!
//! Consumer: `fforest-sealer` (BD-081, layer E), so layer E holds no `unsafe` code,
//! no direct OS credential syscall, no `std::time::SystemTime::now()`, and no direct
//! entropy crate. No `asupersync` type appears in any public signature here.

use asupersync::util::{EntropySource, OsEntropy};
use fforest_core::refusal::{REF_110, REF_245, Refusal};
use fforest_core::time::ForestTime;
use std::fmt;
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(unix)]
use std::os::unix::net;

fn usage_refusal(locator: &'static str) -> Refusal {
    Refusal::at(REF_110, locator).expect("registered usage refusal and fixed locator")
}

fn io_refusal(locator: &'static str) -> Refusal {
    Refusal::at(REF_245, locator).expect("registered runtime io refusal and fixed locator")
}

/// Authenticated local Unix domain socket stream for the sealer boundary (BD-081).
///
/// Implements [`Read`] and [`Write`]; holds no public `asupersync` type.
#[cfg(unix)]
pub struct UnixStream {
    inner: net::UnixStream,
}

#[cfg(unix)]
impl fmt::Debug for UnixStream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnixStream").finish_non_exhaustive()
    }
}

#[cfg(unix)]
impl Read for UnixStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

#[cfg(unix)]
impl Write for UnixStream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.inner.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(unix)]
impl UnixStream {
    /// Connect to a local Unix domain socket at `path` and read the server's
    /// kernel-authenticated effective UID before any bytes are exchanged.
    pub fn connect(path: &Path) -> Result<(UnixStream, u32), Refusal> {
        if path.as_os_str().is_empty() {
            return Err(usage_refusal("runtime.unix_stream.connect"));
        }
        let std_stream =
            net::UnixStream::connect(path).map_err(|_| io_refusal("runtime.unix_stream.connect"))?;
        let uid = peer_uid(&std_stream)?;
        // `asupersync::net::unix::UnixStream::from_std` sets O_NONBLOCK on the shared kernel
        // open file description; restore blocking mode for synchronous Read/Write callers.
        std_stream
            .set_nonblocking(false)
            .map_err(|_| io_refusal("runtime.unix_stream.connect"))?;
        Ok((UnixStream { inner: std_stream }, uid))
    }

    /// Create a connected local Unix stream pair (useful for deterministic in-process tests).
    pub fn pair() -> Result<(UnixStream, UnixStream), Refusal> {
        let (a, b) = net::UnixStream::pair().map_err(|_| io_refusal("runtime.unix_stream.pair"))?;
        Ok((UnixStream { inner: a }, UnixStream { inner: b }))
    }

    /// Read the kernel-authenticated effective UID of this stream's peer.
    pub fn peer_uid(&self) -> Result<u32, Refusal> {
        peer_uid(&self.inner)
    }
}

/// Read the kernel-authenticated effective UID of the peer attached to `stream`
/// (`SO_PEERCRED` on Linux, `getpeereid` on macOS/BSD) with zero `unsafe` code.
#[cfg(unix)]
pub fn peer_uid(stream: &net::UnixStream) -> Result<u32, Refusal> {
    let cloned = stream
        .try_clone()
        .map_err(|_| io_refusal("runtime.unix_stream.peer_cred"))?;
    let async_stream = asupersync::net::unix::UnixStream::from_std(cloned)
        .map_err(|_| io_refusal("runtime.unix_stream.peer_cred"))?;
    let cred = async_stream
        .peer_cred()
        .map_err(|_| io_refusal("runtime.unix_stream.peer_cred"))?;
    drop(async_stream);
    // Restore blocking mode on the shared open file description because `from_std` enables
    // O_NONBLOCK on the duplicated descriptor.
    stream
        .set_nonblocking(false)
        .map_err(|_| io_refusal("runtime.unix_stream.peer_cred"))?;
    Ok(cred.uid)
}

/// Return the kernel-authenticated effective UID of the current process using a
/// local anonymous Unix socket pair (`SO_PEERCRED` on Linux, `getpeereid` on macOS/BSD)
/// with zero `unsafe` code and zero external credential crates outside `fforest-runtime`.
#[cfg(unix)]
#[must_use]
pub fn own_uid() -> u32 {
    let (a, _b) = net::UnixStream::pair().expect("OS anonymous unix socketpair");
    peer_uid(&a).expect("kernel peer credentials on anonymous unix socketpair")
}

/// Local Unix domain socket listener returning peer OS credentials on [`accept`](Self::accept).
///
/// Backed by `asupersync::net::unix::UnixStream::peer_cred` (`SO_PEERCRED` on Linux,
/// `getpeereid` on macOS/BSD) with zero `unsafe` code in forestry.
#[cfg(unix)]
pub struct UnixListener {
    inner: net::UnixListener,
}

#[cfg(unix)]
impl fmt::Debug for UnixListener {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnixListener").finish_non_exhaustive()
    }
}

#[cfg(unix)]
impl UnixListener {
    /// Bind a new local Unix domain socket at `path`.
    pub fn bind(path: &Path) -> Result<UnixListener, Refusal> {
        if path.as_os_str().is_empty() {
            return Err(usage_refusal("runtime.unix_listener.bind"));
        }
        let inner =
            net::UnixListener::bind(path).map_err(|_| io_refusal("runtime.unix_listener.bind"))?;
        Ok(Self { inner })
    }

    /// Accept one local peer connection and read its kernel-authenticated effective UID.
    pub fn accept(&self) -> Result<(UnixStream, u32), Refusal> {
        let (std_stream, _addr) = self
            .inner
            .accept()
            .map_err(|_| io_refusal("runtime.unix_listener.accept"))?;
        // Read OS peer credentials safely via the pinned asupersync runtime, then restore
        // blocking mode on the cloned std stream for synchronous Read/Write callers.
        let async_stream = asupersync::net::unix::UnixStream::from_std(std_stream)
            .map_err(|_| io_refusal("runtime.unix_listener.peer_cred"))?;
        let cred = async_stream
            .peer_cred()
            .map_err(|_| io_refusal("runtime.unix_listener.peer_cred"))?;
        let inner = async_stream
            .as_std()
            .try_clone()
            .map_err(|_| io_refusal("runtime.unix_listener.accept"))?;
        drop(async_stream);
        inner
            .set_nonblocking(false)
            .map_err(|_| io_refusal("runtime.unix_listener.accept"))?;
        Ok((UnixStream { inner }, cred.uid))
    }
}

/// Fill `buf` with OS-backed cryptographic entropy via the pinned runtime (`getrandom`-backed).
///
/// An empty buffer succeeds immediately without touching the OS entropy source.
pub fn entropy(buf: &mut [u8]) -> Result<(), Refusal> {
    if buf.is_empty() {
        return Ok(());
    }
    OsEntropy.fill_bytes(buf);
    Ok(())
}

/// Read the host wall clock as signed microseconds since `1970-01-01T00:00:00Z`.
///
/// Authorized only for host-boundary services (such as `fforest-sealer`, BD-081); pure
/// kernels must continue to take logical time from `KernelCtl.now`.
#[must_use]
pub fn wall_clock() -> ForestTime {
    let now = SystemTime::now();
    match now.duration_since(UNIX_EPOCH) {
        Ok(d) => {
            let us = i64::try_from(d.as_micros()).unwrap_or(i64::MAX);
            ForestTime::from_micros(us)
        }
        Err(err) => {
            let d = err.duration();
            let us = i64::try_from(d.as_micros())
                .ok()
                .and_then(i64::checked_neg)
                .unwrap_or(i64::MIN);
            ForestTime::from_micros(us)
        }
    }
}
