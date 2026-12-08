use std::{
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

#[doc(hidden)]
#[macro_export]
macro_rules! __warn_rate_limited {
    ($window:expr, $($arg:tt)+) => {
        $crate::__log_rate_limited!($crate::log::Level::Warn, $window, $($arg)+)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __log_rate_limited {
    ($level:path, $window:expr, $($arg:tt)+) => {{
        static STATE: $crate::log::__rate_limit::State = $crate::log::__rate_limit::State::new();

        let suppressed = if $crate::log::log_enabled!($level) {
            STATE.admit($crate::log::__rate_limit::now_ms(), $window)
        } else {
            None
        };

        if suppressed.is_some() || $crate::log::log_enabled!($crate::log::Level::Debug) {
            let args = ::std::format_args!($($arg)+);

            if let Some(suppressed) = suppressed {
                $crate::log::log!($level, "{} (suppressed: {})", args, suppressed);
            }

            $crate::log::debug!("{}", args);
        }
    }};
}

pub struct State {
    last_emitted_ms: AtomicU64,
    suppressed: AtomicU64,
}

impl State {
    #[expect(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self {
            last_emitted_ms: AtomicU64::new(0),
            suppressed: AtomicU64::new(0),
        }
    }

    pub fn admit(&self, now_ms: u64, window: Duration) -> Option<u64> {
        let mut last_emitted_ms = self.last_emitted_ms.load(Ordering::Relaxed);
        let window_ms = window.as_millis_f64().ceil() as u64;

        loop {
            if last_emitted_ms != 0 && now_ms.saturating_sub(last_emitted_ms) < window_ms {
                self.suppressed.fetch_add(1, Ordering::Relaxed);
                break None;
            }

            if let Err(v) = self.last_emitted_ms.compare_exchange_weak(
                last_emitted_ms,
                now_ms,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                last_emitted_ms = v;
            } else {
                break Some(self.suppressed.swap(0, Ordering::Relaxed));
            }
        }
    }
}

pub fn now_ms() -> u64 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();

    EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}
