//! Bounded synchronous TCP primitives for the native runtime.
//!
//! These are Rust runtime APIs only. They are not yet exported through the
//! generated-code ABI or importable from Hertz source.

#![allow(clippy::missing_errors_doc)] // All fallible operations return the documented NetworkError.

use std::{
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener as StdTcpListener, TcpStream as StdTcpStream, ToSocketAddrs},
    time::Duration,
};

#[derive(Debug)]
pub enum NetworkError {
    Io(io::Error),
    InvalidAddress(String),
    LimitExceeded { limit: usize },
}

impl std::fmt::Display for NetworkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "network I/O error: {error}"),
            Self::InvalidAddress(address) => write!(f, "invalid network address: {address}"),
            Self::LimitExceeded { limit } => write!(f, "network read exceeded {limit} bytes"),
        }
    }
}
impl std::error::Error for NetworkError {}
impl From<io::Error> for NetworkError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

/// An owned TCP listener. Dropping it closes the operating-system handle.
pub struct TcpListener {
    inner: StdTcpListener,
}
impl TcpListener {
    /// Bind the first resolved address.
    pub fn bind(address: impl ToSocketAddrs) -> Result<Self, NetworkError> {
        Ok(Self {
            inner: StdTcpListener::bind(address)?,
        })
    }
    pub fn local_addr(&self) -> Result<SocketAddr, NetworkError> {
        Ok(self.inner.local_addr()?)
    }
    pub fn accept(&self) -> Result<(TcpStream, SocketAddr), NetworkError> {
        let (stream, address) = self.inner.accept()?;
        Ok((TcpStream { inner: stream }, address))
    }
    pub fn set_nonblocking(&self, enabled: bool) -> Result<(), NetworkError> {
        Ok(self.inner.set_nonblocking(enabled)?)
    }
}

/// An owned TCP stream with explicit bounded reads and write-all semantics.
pub struct TcpStream {
    inner: StdTcpStream,
}
impl TcpStream {
    pub fn connect(address: impl ToSocketAddrs, timeout: Duration) -> Result<Self, NetworkError> {
        let mut addresses = address.to_socket_addrs().map_err(NetworkError::Io)?;
        let first = addresses
            .next()
            .ok_or_else(|| NetworkError::InvalidAddress("no resolved address".into()))?;
        Ok(Self {
            inner: StdTcpStream::connect_timeout(&first, timeout)?,
        })
    }
    #[must_use]
    pub fn from_std(inner: StdTcpStream) -> Self {
        Self { inner }
    }
    pub fn peer_addr(&self) -> Result<SocketAddr, NetworkError> {
        Ok(self.inner.peer_addr()?)
    }
    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> Result<(), NetworkError> {
        Ok(self.inner.set_read_timeout(timeout)?)
    }
    pub fn set_write_timeout(&self, timeout: Option<Duration>) -> Result<(), NetworkError> {
        Ok(self.inner.set_write_timeout(timeout)?)
    }
    /// Read until EOF or `max_bytes`; an additional byte is probed to detect overflow.
    pub fn read_bounded(&mut self, max_bytes: usize) -> Result<Vec<u8>, NetworkError> {
        let mut output = Vec::with_capacity(max_bytes.min(8192));
        let mut chunk = [0_u8; 4096];
        loop {
            let remaining = max_bytes.saturating_sub(output.len());
            let read_limit = chunk.len().min(remaining.saturating_add(1));
            let count = self.inner.read(&mut chunk[..read_limit.max(1)])?;
            if count == 0 {
                return Ok(output);
            }
            if count > remaining {
                return Err(NetworkError::LimitExceeded { limit: max_bytes });
            }
            output.extend_from_slice(&chunk[..count]);
        }
    }
    pub fn write_all(&mut self, bytes: &[u8]) -> Result<(), NetworkError> {
        Ok(self.inner.write_all(bytes)?)
    }
    pub fn flush(&mut self) -> Result<(), NetworkError> {
        Ok(self.inner.flush()?)
    }
    pub fn shutdown(&self) -> Result<(), NetworkError> {
        Ok(self.inner.shutdown(std::net::Shutdown::Both)?)
    }
}

#[cfg(test)]
mod tests {
    use super::{NetworkError, TcpListener, TcpStream};
    use std::{
        io::{Read, Write},
        net::TcpStream as StdTcpStream,
        thread,
        time::Duration,
    };

    #[test]
    fn loopback_accepts_and_transfers_bytes() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("local address");
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("accept");
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .expect("timeout");
            let mut request = [0; 4];
            let mut inner = stream.inner;
            inner.read_exact(&mut request).expect("read");
            inner.write_all(b"pong").expect("write");
        });
        let mut client = StdTcpStream::connect(address).expect("connect");
        client.write_all(b"ping").expect("send");
        let mut response = [0; 4];
        client.read_exact(&mut response).expect("receive");
        assert_eq!(&response, b"pong");
        server.join().expect("server");
    }

    #[test]
    fn bounded_read_rejects_more_than_limit() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = listener.local_addr().expect("address");
        let writer = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            stream.write_all(b"12345").expect("write");
        });
        let mut stream = TcpStream::connect(address, Duration::from_secs(2)).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .expect("timeout");
        assert!(matches!(
            stream.read_bounded(4),
            Err(NetworkError::LimitExceeded { limit: 4 })
        ));
        writer.join().expect("writer");
    }
}
