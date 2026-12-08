#![feature(impl_restriction, mut_restriction, normalize_lexically)]

mod app;
mod asset;
mod event;
mod frame;
mod game;
pub mod net;
mod renderer;
mod state;
mod window;

use app::App;
use crossbeam_channel::{Receiver, Sender};
use domain::protocol::{self, chunk, control};
use game::{clock, cloud, gui, player, shading, sky};
use net::disconnect;
use serde::Deserialize;
use thiserror::Error;
use winit::{
    error::EventLoopError,
    event_loop::{EventLoop, EventLoopProxy},
};

pub struct Client {
    event_loop: EventLoop,
}

impl Client {
    pub fn new() -> Result<Self, Error> {
        Ok(Self {
            event_loop: EventLoop::new()?,
        })
    }

    pub fn create_proxy(&self) -> EventLoopProxy {
        self.event_loop.create_proxy()
    }

    pub fn run(
        self,
        player_tx: Sender<protocol::player::Event>,
        control_rx: Receiver<control::Event>,
        chunk_rx: Receiver<chunk::Event>,
        disconnect_rx: Receiver<disconnect::Reason>,
    ) -> Result<(), Error> {
        let app = App::new(player_tx, control_rx, chunk_rx, disconnect_rx);
        self.event_loop.run_app(app)?;
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("event loop: {0}")]
    EventLoop(#[from] EventLoopError),
}

#[derive(Deserialize)]
struct Config {
    player: player::Config,
    sky: sky::Config,
    cloud: cloud::Config,
    shading: shading::Config,
    gui: gui::Config,
    clock: clock::Config,
}
