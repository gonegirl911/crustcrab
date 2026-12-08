pub mod admission;
pub mod connect;
mod rendezvous;
pub mod serve;

pub use connect::connect;
pub use serve::serve;

use serde::{Deserialize, Serialize};
use std::{
    fmt::{self, Display, Formatter},
    time::Duration,
};
use uuid::Uuid;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Token(Uuid);

impl Token {
    fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Display for Token {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Serialize, Deserialize)]
struct Attach {
    token: Token,
}

#[derive(Serialize, Deserialize)]
enum Response {
    Attached,
    Rejected,
}

const SOCKET_TIMEOUT: Duration = Duration::from_secs(10);
const RENDEZVOUS_TIMEOUT: Duration = Duration::from_secs(30);
