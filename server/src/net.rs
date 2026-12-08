use super::connection::{self, Connection};
use base::log::{error, info, warn};
use crossbeam_channel::Receiver;
use domain::{
    net::{
        KEEP_ALIVE_TIMEOUT,
        attach::{self, admission::Admission},
        frame,
    },
    protocol::{control, player},
};
use enum_map::{Enum, EnumMap};
use std::{
    io::{self, BufReader, BufWriter},
    mem::DropGuard,
    net::{Shutdown, SocketAddr},
    sync::Arc,
    thread,
    time::Duration,
};
use thiserror::Error;

pub fn listen<A>(
    event_addr: SocketAddr,
    chunk_addr: SocketAddr,
    admission: A,
) -> Result<Listener, Error>
where
    A: Admission + Send + Sync + 'static,
    A::Permit: Send + Sync,
{
    let attached_rx = attach::serve(
        EnumMap::from_iter([(Role::Event, event_addr), (Role::Chunk, chunk_addr)]),
        admission,
    )?;

    let (connection_tx, connection_rx) = crossbeam_channel::unbounded();
    let (player_tx, player_rx) = crossbeam_channel::unbounded();

    thread::spawn(move || {
        for (token, attached) in attached_rx {
            let mut attached = attached.map(|_, admitted| Some(admitted));
            let event_stream = Arc::new(attached[Role::Event].take().unwrap());
            let event_addr = event_stream.addr;
            let chunk_stream = attached[Role::Chunk].take().unwrap();
            let chunk_addr = chunk_stream.addr;

            let setup_guard = DropGuard::new((), |()| info!("[{token}] aborting connection setup"));

            if let Err(e) = event_stream.set_read_timeout(Some(KEEP_ALIVE_TIMEOUT)) {
                error!("[{event_addr}] set read timeout: {e}");
                continue;
            }
            if let Err(e) = event_stream.set_write_timeout(Some(WRITE_TIMEOUT)) {
                error!("[{event_addr}] set write timeout: {e}");
                continue;
            }
            if let Err(e) = chunk_stream.set_write_timeout(Some(WRITE_TIMEOUT)) {
                error!("[{chunk_addr}] set write timeout: {e}");
                continue;
            }

            DropGuard::dismiss(setup_guard);

            if let Err(e) = event_stream.set_nodelay(true) {
                warn!("[{event_addr}] disable Nagle algorithm: {e}");
            }
            if let Err(e) = chunk_stream.set_nodelay(true) {
                warn!("[{chunk_addr}] disable Nagle algorithm: {e}");
            }

            let (control_tx, control_rx) = crossbeam_channel::unbounded();
            let (chunk_tx, chunk_rx) = crossbeam_channel::unbounded();

            let id = connection::Id::new();
            connection_tx
                .send(connection::Event::Opened(
                    id,
                    Connection {
                        control_tx,
                        chunk_tx,
                    },
                ))
                .unwrap();
            info!("[{event_addr}] opened connection {id}");

            thread::spawn({
                let connection_tx = connection_tx.clone();
                let player_tx = player_tx.clone();
                let event_stream = event_stream.clone();
                move || {
                    let mut player_reader = BufReader::new(&**event_stream);
                    let mut buf = vec![];
                    loop {
                        match frame::read(&mut player_reader, &mut buf) {
                            Ok(event) => {
                                if player_tx.send((id, event)).is_err() {
                                    break;
                                }
                            }
                            Err(frame::Error::Io(e))
                                if matches!(
                                    e.kind(),
                                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut,
                                ) =>
                            {
                                info!("[{event_addr}] inactive connection evicted");
                                break;
                            }
                            Err(frame::Error::ConnectionClosed) => break,
                            Err(e) => {
                                error!("[{event_addr}] read player event: {e}");
                                break;
                            }
                        }
                    }
                    info!("[{event_addr}] reading closed");
                    _ = connection_tx.send(connection::Event::Closed(id));
                }
            });

            thread::spawn({
                let event_stream = event_stream.clone();
                move || {
                    let mut control_writer = BufWriter::new(&**event_stream);
                    let mut buf = vec![];
                    for event in control_rx {
                        if let Err(e) = frame::write(&mut control_writer, &event, &mut buf) {
                            if let frame::Error::Io(e) = &e
                                && matches!(
                                    e.kind(),
                                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut,
                                )
                            {
                                info!("[{event_addr}] stalled connection evicted");
                                _ = event_stream.shutdown(Shutdown::Both);
                            } else {
                                error!("[{event_addr}] write control event: {e}");
                            }
                            break;
                        }

                        if matches!(event, control::Event::Kicked { .. }) {
                            info!("[{event_addr}] kicked connection closed");
                            _ = event_stream.shutdown(Shutdown::Both);
                            break;
                        }
                    }
                    info!("[{event_addr}] writing closed");
                }
            });

            thread::spawn(move || {
                let mut chunk_writer = BufWriter::new(&*chunk_stream);
                let mut buf = vec![];
                for event in chunk_rx {
                    if let Err(e) = frame::write(&mut chunk_writer, &event, &mut buf) {
                        if let frame::Error::Io(e) = &e
                            && matches!(
                                e.kind(),
                                io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut,
                            )
                        {
                            info!("[{chunk_addr}] stalled connection evicted");
                            _ = event_stream.shutdown(Shutdown::Both);
                        } else {
                            error!("[{chunk_addr}] write chunk event: {e}");
                        }

                        break;
                    }
                }
                info!("[{chunk_addr}] writing closed");
            });
        }
    });

    Ok(Listener {
        connection_rx,
        player_rx,
    })
}

#[derive(Clone, Copy, Enum)]
enum Role {
    Event,
    Chunk,
}

pub struct Listener {
    pub connection_rx: Receiver<connection::Event>,
    pub player_rx: Receiver<(connection::Id, player::Event)>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Attach(#[from] attach::serve::Error),
}

const WRITE_TIMEOUT: Duration = Duration::from_secs(10);
