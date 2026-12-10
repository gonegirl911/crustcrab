#[doc(hidden)]
#[macro_export]
macro_rules! __warn_once {
    ($($arg:tt)+) => {
        $crate::__log_once!($crate::log::Level::Warn, $($arg)+)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __log_once {
    ($level:path, $($arg:tt)+) => {{
        static LOGGED: ::std::sync::atomic::AtomicBool = ::std::sync::atomic::AtomicBool::new(false);

        let admitted = $crate::log::log_enabled!($level)
            && !LOGGED.swap(true, ::std::sync::atomic::Ordering::Relaxed);

        if admitted || $crate::log::log_enabled!($crate::log::Level::Debug) {
            let args = ::std::format_args!($($arg)+);

            if admitted {
                $crate::log::log!($level, "{}", args);
            }

            $crate::log::debug!("{}", args);
        }
    }};
}
