use crate::{frame, net::disconnect, state::State};
use crossbeam_channel::{Receiver, Sender};
use domain::protocol::{chunk, control, player};
use std::time::Duration;
use winit::{
    application::ApplicationHandler,
    event::{DeviceEvent, DeviceId, StartCause, WindowEvent},
    event_loop::ActiveEventLoop,
    window::WindowId,
};

pub(super) struct App {
    player_tx: Sender<player::Event>,
    control_rx: Receiver<control::Event>,
    chunk_rx: Receiver<chunk::Event>,
    disconnect_rx: Receiver<disconnect::Reason>,
    frame_time: frame::Time,
    frame_budget: frame::Budget,
    instance: wgpu::Instance,
    state: Option<State>,
}

impl App {
    const IDLE_WAKEUP_INTERVAL: Duration = Duration::from_millis(50);

    pub(super) fn new(
        player_tx: Sender<player::Event>,
        control_rx: Receiver<control::Event>,
        chunk_rx: Receiver<chunk::Event>,
        disconnect_rx: Receiver<disconnect::Reason>,
    ) -> Self {
        let instance = Default::default();
        Self {
            player_tx,
            control_rx,
            chunk_rx,
            disconnect_rx,
            frame_time: Default::default(),
            frame_budget: Default::default(),
            instance,
            state: None,
        }
    }
}

impl ApplicationHandler for App {
    fn new_events(&mut self, _: &dyn ActiveEventLoop, cause: StartCause) {}

    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {}

    fn proxy_wake_up(&mut self, event_loop: &dyn ActiveEventLoop) {}

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, _: WindowId, event: WindowEvent) {}

    fn device_event(&mut self, _: &dyn ActiveEventLoop, _: Option<DeviceId>, event: DeviceEvent) {}

    fn about_to_wait(&mut self, event_loop: &dyn ActiveEventLoop) {}

    fn destroy_surfaces(&mut self, _: &dyn ActiveEventLoop) {}

    fn memory_warning(&mut self, _: &dyn ActiveEventLoop) {}
}
