//! One JSON object per line over a local socket or named pipe, without blocking on either side.
//!
//! Both ends poll. That is the one mode that behaves the same for Unix sockets and Windows pipes,
//! and it lets the server thread notice a shutdown within milliseconds.

use crate::place::{self, Endpoint};
use interprocess::local_socket::{
    GenericFilePath, Listener, ListenerNonblockingMode, ListenerOptions, Name, Stream, ToFsName, prelude::*,
};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

pub const MAX_LINE: usize = 1 << 20;
/// Nobody needs more than this to say hello.
pub const MAX_LINE_BEFORE_HELLO: usize = 4096;
const MAX_UNSENT: usize = 8 << 20;

fn full_name(dir: &Path, name: &str) -> io::Result<Name<'static>> {
    let path = if cfg!(windows) { PathBuf::from(format!(r"\\.\pipe\{name}")) } else { dir.join(name) };
    path.to_fs_name::<GenericFilePath>()
}

/// A listening bridge. Dropping it removes the socket and the discovery file.
pub struct Port {
    listener: Listener,
    file: PathBuf,
    pub token: String,
}
impl Port {
    pub fn open() -> io::Result<Self> {
        let mut last = io::Error::new(ErrorKind::NotFound, "no home folder");
        for dir in place::run_dirs() {
            match Self::open_in(&dir) {
                Ok(p) => return Ok(p),
                Err(e) => last = e,
            }
        }
        Err(last)
    }
    fn open_in(dir: &Path) -> io::Result<Self> {
        place::prepare_dir(dir)?;
        let stem = place::random_hex(16)?;
        // Short on Unix, where the whole path must fit in about 104 bytes.
        let stem = if cfg!(unix) { &stem[..8] } else { &stem[..] };
        let name = place::endpoint_name(stem);
        let options = ListenerOptions::new().name(full_name(dir, &name)?).nonblocking(ListenerNonblockingMode::Both);
        #[cfg(windows)]
        let options = {
            use interprocess::os::windows::{local_socket::ListenerOptionsExt, security_descriptor::SecurityDescriptor};
            // Full access for the owner and the system, nobody else. Remote clients are refused by default.
            options.security_descriptor(SecurityDescriptor::deserialize(widestring::u16cstr!("D:P(A;;GA;;;OW)(A;;GA;;;SY)"))?)
        };
        let listener = options.create_sync()?;
        #[cfg(unix)]
        std::fs::set_permissions(dir.join(&name), std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
        let token = place::random_hex(32)?;
        let file = place::announce(dir, stem, &name, &token)?;
        Ok(Self { listener, file, token })
    }
    /// The next waiting client, if it runs as the same user.
    pub fn accept(&self) -> Option<Line> {
        let s = self.listener.accept().ok()?;
        #[cfg(unix)]
        if s.peer_creds().ok()?.euid() != Some(rustix::process::geteuid().as_raw()) {
            return None;
        }
        Some(Line::new(s))
    }
}
impl Drop for Port {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
    }
}

pub struct Line {
    stream: Stream,
    unread: Vec<u8>,
    unsent: Vec<u8>,
    closed: bool,
}
impl Line {
    fn new(stream: Stream) -> Self {
        Self { stream, unread: vec![], unsent: vec![], closed: false }
    }
    pub fn connect(e: &Endpoint) -> io::Result<Self> {
        let s = Stream::connect(full_name(&e.dir, &e.name)?)?;
        s.set_nonblocking(true)?;
        Ok(Self::new(s))
    }
    pub fn send(&mut self, v: &serde_json::Value) {
        self.unsent.extend_from_slice(v.to_string().as_bytes());
        self.unsent.push(b'\n');
    }
    pub fn is_flushed(&self) -> bool {
        self.unsent.is_empty()
    }
    /// Moves what can move. An error means the other side is gone or misbehaving.
    pub fn pump(&mut self, max_line: usize) -> io::Result<()> {
        while !self.unsent.is_empty() {
            match write(&mut self.stream, &self.unsent) {
                Ok(0) => break,
                Ok(n) => drop(self.unsent.drain(..n)),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        if self.unsent.len() > MAX_UNSENT {
            return Err(io::Error::new(ErrorKind::TimedOut, "the other side stopped reading"));
        }
        let mut buf = [0u8; 16 * 1024];
        while self.unread.len() <= max_line {
            #[cfg(windows)]
            match waiting(&self.stream) {
                Ok(0) => break,
                Ok(_) => {}
                Err(_) => {
                    self.closed = true;
                    break;
                }
            }
            match self.stream.read(&mut buf) {
                Ok(0) => {
                    self.closed = true;
                    break;
                }
                Ok(n) => self.unread.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                // Lines that arrived before the other side vanished still count.
                Err(_) => {
                    self.closed = true;
                    break;
                }
            }
        }
        Ok(())
    }
    /// The next complete line. An error means that the line is too long or no more will come.
    pub fn next(&mut self, max_line: usize) -> io::Result<Option<Vec<u8>>> {
        match self.unread.iter().position(|b| *b == b'\n') {
            Some(i) if i <= max_line => {
                let mut line: Vec<u8> = self.unread.drain(..=i).collect();
                line.pop();
                Ok(Some(line))
            }
            None if self.closed => Err(ErrorKind::UnexpectedEof.into()),
            None if self.unread.len() <= max_line => Ok(None),
            _ => Err(io::Error::new(ErrorKind::InvalidData, "line too long")),
        }
    }
}

/// A plain write to a socket whose other end has gone raises SIGPIPE, which would end the DAW.
#[cfg(unix)]
fn write(s: &mut Stream, data: &[u8]) -> io::Result<usize> {
    use std::os::fd::AsFd;
    let Stream::UdSocket(s) = s;
    #[cfg(target_vendor = "apple")]
    let flags = {
        rustix::net::sockopt::set_socket_nosigpipe(s.as_fd(), true)?;
        rustix::net::SendFlags::empty()
    };
    #[cfg(not(target_vendor = "apple"))]
    let flags = rustix::net::SendFlags::NOSIGNAL;
    Ok(rustix::net::send(s.as_fd(), data, flags)?)
}
/// A pipe without room for everything may take nothing at all and says "zero bytes", so offer what
/// fits its 512-byte buffer.
#[cfg(windows)]
fn write(s: &mut Stream, data: &[u8]) -> io::Result<usize> {
    io::Write::write(s, &data[..data.len().min(512)])
}

/// Bytes ready to be read. An empty pipe in non-blocking mode answers "no data", which
/// `interprocess` 2.4 cannot tell from the end of the stream, so ask before reading.
#[cfg(windows)]
fn waiting(s: &Stream) -> io::Result<u32> {
    use std::os::windows::io::{AsHandle, AsRawHandle};
    let Stream::NamedPipe(s) = s;
    let mut n = 0;
    let none = std::ptr::null_mut();
    // SAFETY: the handle is open for as long as `s` is borrowed, and only `n` is written to.
    let ok = unsafe { windows_sys::Win32::System::Pipes::PeekNamedPipe(s.inner().as_handle().as_raw_handle(), none, 0, none.cast(), &mut n, none.cast()) };
    if ok == 0 { Err(io::Error::last_os_error()) } else { Ok(n) }
}

/// `interprocess` hands unflushed pipes to a thread of its own that never ends. Inside a plugin
/// that thread would outlive the library and crash the host. Nothing worth waiting for is ever
/// left in a pipe we close.
#[cfg(windows)]
impl Drop for Line {
    fn drop(&mut self) {
        let Stream::NamedPipe(s) = &self.stream;
        s.inner().assume_flushed();
    }
}
