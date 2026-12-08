use base::{log::error, rayon};
use clap::Parser;
use domain::net::attach::admission::global;
use server::net::{self, Listener};
use std::{net::SocketAddr, process::ExitCode};

#[derive(Parser)]
struct Args {
    #[arg(long, default_value = "0.0.0.0:8008")]
    event_addr: SocketAddr,
    #[arg(long, default_value = "0.0.0.0:8009")]
    chunk_addr: SocketAddr,
    #[arg(long, default_value_t = 64)]
    connection_cap: usize,
}

fn main() -> ExitCode {
    env_logger::init();
    rayon::global::init(1);

    let Args {
        event_addr,
        chunk_addr,
        connection_cap,
    } = Parser::parse();

    let admission = global::ConnectionCap::new(connection_cap);

    let Listener {
        connection_rx,
        player_rx,
    } = match net::listen(event_addr, chunk_addr, admission) {
        Ok(v) => v,
        Err(e) => {
            error!("listen for connections: {e}");
            return ExitCode::FAILURE;
        }
    };

    server::run(connection_rx, player_rx);
    ExitCode::SUCCESS
}
