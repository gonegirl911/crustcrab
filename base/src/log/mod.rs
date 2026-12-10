#[doc(hidden)]
pub mod __rate_limit;
mod once;

pub use log::*;

pub use crate::{__warn_once as warn_once, __warn_rate_limited as warn_rate_limited};
