use std::time::Duration;

pub struct ExponentialBackoff {
    initial: Duration,
    max: Duration,
    multiplier: u32,
    delay: Duration,
}

impl ExponentialBackoff {
    pub fn new(initial: Duration, max: Duration, multiplier: u32) -> Self {
        Self {
            initial,
            max,
            multiplier,
            delay: initial,
        }
    }

    pub fn next_backoff(&mut self) -> Duration {
        let delay = self.delay;
        self.delay = self.delay.saturating_mul(self.multiplier).min(self.max);
        delay
    }

    pub fn reset(&mut self) {
        self.delay = self.initial;
    }
}
