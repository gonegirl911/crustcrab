use base::log::error;
use clap::Parser;
use client::{
    Client,
    net::{self, Connection},
};
use std::{net::SocketAddr, process::ExitCode};

#[derive(Parser)]
struct Args {
    #[arg(long, default_value = "127.0.0.1:8008")]
    event_addr: SocketAddr,
    #[arg(long, default_value = "127.0.0.1:8009")]
    chunk_addr: SocketAddr,
}

fn main() -> ExitCode {
    env_logger::init();

    let Args {
        event_addr,
        chunk_addr,
    } = Parser::parse();

    let client = match Client::new() {
        Ok(v) => v,
        Err(e) => {
            error!("initialize client: {e}");
            return ExitCode::FAILURE;
        }
    };

    let Connection {
        player_tx,
        control_rx,
        chunk_rx,
        disconnect_rx,
    } = match net::connect(event_addr, chunk_addr, client.create_proxy()) {
        Ok(v) => v,
        Err(e) => {
            error!("connect to server: {e}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(e) = client.run(player_tx, control_rx, chunk_rx, disconnect_rx) {
        error!("run client: {e}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
