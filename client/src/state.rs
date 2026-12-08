use crate::window::{self, Window};
use std::{sync::Arc, task::Wake};
use thiserror::Error;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};

pub(super) struct State {
    proxy: EventLoopProxy,
    window: Window,
    phase: Phase,
}

impl State {
    pub(super) fn new(event_loop: &dyn ActiveEventLoop) -> Result<Self, Error> {
        let proxy = event_loop.create_proxy();
        let window = Window::new(event_loop)?;
        Ok(Self {
            proxy,
            window,
            phase: todo!(),
        })
    }
}

enum Phase {}

struct EventLoopProxyWaker(EventLoopProxy);

impl Wake for EventLoopProxyWaker {
    fn wake(self: Arc<Self>) {
        self.0.wake_up();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.wake_up();
    }
}

#[derive(Debug, Error)]
pub(super) enum Error {
    #[error("initialize window: {0}")]
    Window(#[from] window::Error),
}
