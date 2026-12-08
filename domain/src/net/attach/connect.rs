use super::{Attach, Response, SOCKET_TIMEOUT, Token};
use crate::net::frame;
use base::log::{error, info};
use std::{
    io, iter,
    mem::DropGuard,
    net::{SocketAddr, TcpStream},
};
use thiserror::Error;

pub fn connect<const N: usize>(addrs: [SocketAddr; N]) -> Result<(Token, [TcpStream; N]), Error> {
    let mut streams = Vec::with_capacity(N);
    let token = Token::new();
    let mut buf = vec![];

    for &addr in &addrs {
        let mut stream = match TcpStream::connect_timeout(&addr, SOCKET_TIMEOUT) {
            Ok(stream) => {
                info!("[{addr}] open TCP connection");
                stream
            }
            Err(e) => {
                error!("[{addr}] open TCP connection: {e}");
                return Err(Error::Connection { addr, source: e });
            }
        };

        let setup_guard = DropGuard::new((), |()| info!("[{token}] aborting connection setup"));

        if let Err(e) = stream.set_read_timeout(Some(SOCKET_TIMEOUT)) {
            error!("[{addr}] set read timeout: {e}");
            return Err(Error::Setup { source: e });
        }
        if let Err(e) = stream.set_write_timeout(Some(SOCKET_TIMEOUT)) {
            error!("[{addr}] set write timeout: {e}");
            return Err(Error::Setup { source: e });
        }

        DropGuard::dismiss(setup_guard);

        match frame::write(&mut stream, &Attach { token }, &mut buf) {
            Ok(()) => {}
            Err(frame::Error::Io(e))
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                error!("[{addr}] timed out writing attach request");
                return Err(Error::SetupTimedOut { source: e });
            }
            Err(e) => {
                error!("[{addr}] write attach request: {e}");
                return Err(Error::Frame(e));
            }
        }

        streams.push(stream);
    }

    for (stream, addr) in iter::zip(&mut streams, &addrs) {
        match frame::read(stream, &mut buf) {
            Ok(Response::Attached) => {
                let setup_guard = DropGuard::new((), |()| {
                    info!("[{token}] aborting connection setup");
                });

                if let Err(e) = stream.set_read_timeout(None) {
                    error!("[{addr}] clear read timeout: {e}");
                    return Err(Error::Setup { source: e });
                }
                if let Err(e) = stream.set_write_timeout(None) {
                    error!("[{addr}] clear write timeout: {e}");
                    return Err(Error::Setup { source: e });
                }

                DropGuard::dismiss(setup_guard);
            }
            Ok(Response::Rejected) => {
                error!("[{addr}] server rejected connection");
                return Err(Error::Rejected);
            }
            Err(frame::Error::Io(e))
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                error!("[{addr}] timed out waiting for attach confirmation");
                return Err(Error::SetupTimedOut { source: e });
            }
            Err(e) => {
                error!("[{addr}] read attach confirmation: {e}");
                return Err(Error::Frame(e));
            }
        }
    }
    info!("[{token}] attached");

    Ok((token, streams.try_into().unwrap()))
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("connect to {addr}: {source}")]
    Connection { addr: SocketAddr, source: io::Error },
    #[error("connection setup: {source}")]
    Setup { source: io::Error },
    #[error("connection setup timed out: {source}")]
    SetupTimedOut { source: io::Error },
    #[error("frame: {0}")]
    Frame(#[from] frame::Error),
    #[error("server rejected connection")]
    Rejected,
}
