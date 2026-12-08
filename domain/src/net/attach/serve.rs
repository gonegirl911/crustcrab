use super::{
    Attach, Response, SOCKET_TIMEOUT, Token,
    admission::Admission,
    rendezvous::{Arrival, Rendezvous},
};
use crate::net::frame;
use base::{
    flow::backoff::ExponentialBackoff,
    log::{debug, error, info, warn, warn_rate_limited},
};
use crossbeam_channel::{Receiver, RecvTimeoutError};
use enum_map::{self, Enum, EnumMap};
use std::{
    io,
    mem::DropGuard,
    net::{SocketAddr, TcpListener, TcpStream},
    ops::Deref,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
use thiserror::Error;

pub fn serve<R, A>(
    addrs: EnumMap<R, SocketAddr>,
    admission: A,
) -> Result<Receiver<(Token, EnumMap<R, AdmittedTcpStream<A::Permit>>)>, Error>
where
    R: Enum + Send + 'static,
    A: Admission + Send + Sync + 'static,
    A::Permit: Send,
{
    let listeners = addrs
        .into_iter()
        .map(|(role, addr)| match TcpListener::bind(addr) {
            Ok(listener) => {
                info!("[{addr}] create TCP listener");
                Ok((role, addr, listener))
            }
            Err(e) => {
                error!("[{addr}] create TCP listener: {e}");
                Err(Error { addr, source: e })
            }
        })
        .collect::<Result<Vec<_>, _>>()?;

    let admission = Arc::new(admission);
    let (arrive_tx, arrive_rx) = crossbeam_channel::unbounded();
    let (attached_tx, attached_rx) = crossbeam_channel::unbounded();

    for (role, addr, listener) in listeners {
        thread::spawn({
            let admission = admission.clone();
            let arrive_tx = arrive_tx.clone();
            move || {
                let mut accept_retry_backoff = ExponentialBackoff::new(
                    ACCEPT_RETRY_INITIAL_DELAY,
                    ACCEPT_RETRY_MAX_DELAY,
                    ACCEPT_RETRY_DELAY_MULTIPLIER,
                );
                loop {
                    let (mut stream, addr) = match listener.accept() {
                        Ok((stream, peer_addr)) => {
                            accept_retry_backoff.reset();
                            debug!("[{addr}] accept TCP connection from {peer_addr}");
                            (stream, peer_addr)
                        }
                        Err(e) if e.kind() == io::ErrorKind::ConnectionAborted => {
                            continue;
                        }
                        Err(e) => {
                            warn!("[{addr}] accept TCP connection: {e}");
                            thread::sleep(accept_retry_backoff.next_backoff());
                            continue;
                        }
                    };

                    let mut buf = vec![];

                    let setup_guard = DropGuard::new((), |()| {
                        info!("[{addr}] dropping connection");
                    });

                    if let Err(e) = stream.set_write_timeout(Some(SOCKET_TIMEOUT)) {
                        error!("[{addr}] set write timeout: {e}");
                        continue;
                    }

                    let Some(permit) = admission.try_acquire() else {
                        DropGuard::dismiss(setup_guard);
                        warn_rate_limited!(REJECTION_LOG_WINDOW, "[{addr}] connection rejected");
                        if let Err(e) = frame::write(&mut stream, &Response::Rejected, &mut buf) {
                            warn_rate_limited!(
                                REJECTION_LOG_WINDOW,
                                "[{addr}] write rejection: {e}",
                            );
                        }
                        continue;
                    };

                    if let Err(e) = stream.set_read_timeout(Some(SOCKET_TIMEOUT)) {
                        error!("[{addr}] set read timeout: {e}");
                        continue;
                    }

                    DropGuard::dismiss(setup_guard);

                    thread::spawn({
                        let arrive_tx = arrive_tx.clone();
                        move || match frame::read(&mut stream, &mut buf) {
                            Ok(Attach { token }) => {
                                debug!("[{addr}] attach {token}");
                                _ = arrive_tx.send((
                                    token,
                                    role,
                                    AdmittedTcpStream {
                                        stream,
                                        addr,
                                        _permit: permit,
                                    },
                                ));
                            }
                            Err(frame::Error::Io(e))
                                if matches!(
                                    e.kind(),
                                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut,
                                ) =>
                            {
                                debug!("[{addr}] timed out waiting for attach request");
                            }
                            Err(frame::Error::ConnectionClosed) => {
                                debug!("[{addr}] reading closed");
                            }
                            Err(e) => {
                                debug!("[{addr}] read attach request: {e}");
                            }
                        }
                    });
                }
            }
        });
    }

    thread::spawn(move || {
        let mut rendezvous = Rendezvous::default();
        let mut buf = vec![];
        loop {
            let arrival = match rendezvous.next_deadline() {
                Some(deadline) => arrive_rx.recv_deadline(deadline),
                None => arrive_rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };

            let (token, role, admitted @ AdmittedTcpStream { addr, .. }) = match arrival {
                Ok(v) => v,
                Err(RecvTimeoutError::Timeout) => {
                    let expired = rendezvous.evict_expired(Instant::now());
                    for token in expired {
                        info!("[{token}] evict expired rendezvous");
                    }
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            };

            let mut completed = match rendezvous.arrive(token, role, admitted, Instant::now()) {
                Arrival::Waiting => continue,
                Arrival::Replaced(AdmittedTcpStream {
                    addr: replaced_addr,
                    ..
                }) => {
                    info!("[{replaced_addr}] replaced by [{addr}]");
                    continue;
                }
                Arrival::Completed(completed) => completed,
            };

            let mut ready = true;
            for AdmittedTcpStream { stream, addr, .. } in completed.values_mut() {
                if let Err(e) = frame::write(stream, &Response::Attached, &mut buf) {
                    warn!("[{addr}] write attach confirmation: {e}");
                    ready = false;
                    break;
                }

                if let Err(e) = stream.set_read_timeout(None) {
                    error!("[{addr}] clear read timeout: {e}");
                    ready = false;
                    break;
                }
                if let Err(e) = stream.set_write_timeout(None) {
                    error!("[{addr}] clear write timeout: {e}");
                    ready = false;
                    break;
                }
            }

            if ready {
                info!("[{token}] rendezvous complete");
                _ = attached_tx.send((token, completed));
            } else {
                warn!("[{token}] drop failed rendezvous");
            }
        }
    });

    Ok(attached_rx)
}

pub struct AdmittedTcpStream<P> {
    stream: TcpStream,
    pub addr: SocketAddr,
    _permit: P,
}

impl<P> Deref for AdmittedTcpStream<P> {
    type Target = TcpStream;

    fn deref(&self) -> &Self::Target {
        &self.stream
    }
}

#[derive(Debug, Error)]
#[error("serve {addr}: {source}")]
pub struct Error {
    addr: SocketAddr,
    source: io::Error,
}

const ACCEPT_RETRY_INITIAL_DELAY: Duration = Duration::from_secs(1);
const ACCEPT_RETRY_MAX_DELAY: Duration = Duration::from_secs(30);
const ACCEPT_RETRY_DELAY_MULTIPLIER: u32 = 2;
const REJECTION_LOG_WINDOW: Duration = Duration::from_secs(30);
