use std::time::{Duration, Instant};

pub(crate) struct Time {
    pub(crate) mut(self) now: Instant,
    pub(crate) mut(self) dt: Duration,
    last_frame: Option<Instant>,
}

impl Time {
    const MAX_DT: Duration = Duration::from_millis(200);

    pub(crate) fn sample_now(&mut self) {
        self.now = Instant::now();
    }

    pub(crate) fn begin_frame(&mut self) {
        if let Some(last_frame) = self.last_frame {
            self.dt = self.now - last_frame;
        }
        self.last_frame = Some(self.now);
    }
}

impl Default for Time {
    fn default() -> Self {
        Self {
            now: Instant::now(),
            dt: Default::default(),
            last_frame: None,
        }
    }
}
