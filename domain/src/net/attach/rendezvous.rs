use super::{RENDEZVOUS_TIMEOUT, Token};
use enum_map::{Enum, EnumMap};
use rustc_hash::FxHashMap;
use std::time::{Duration, Instant};

pub(super) struct Rendezvous<R: Enum, C> {
    waiting: FxHashMap<Token, Waiting<R, C>>,
    timeout: Duration,
}

impl<R: Enum, C> Rendezvous<R, C> {
    #[rustfmt::skip]
    pub(super) fn arrive(
        &mut self,
        token: Token,
        role: R,
        connection: C,
        at: Instant,
    ) -> Arrival<R, C> {
        let mut waiting = self.waiting.remove(&token).unwrap_or_else(|| Waiting::new(at));
        let replaced = waiting.members.set(role, connection);
        match waiting.members.build() {
            Ok(completed) => Arrival::Completed(completed),
            Err(members) => {
                waiting.members = members;
                self.waiting.insert(token, waiting);
                match replaced {
                    Some(replaced) => Arrival::Replaced(replaced),
                    None => Arrival::Waiting,
                }
            }
        }
    }

    pub(super) fn next_deadline(&self) -> Option<Instant> {
        self.waiting
            .values()
            .map(|waiting| waiting.since + self.timeout)
            .min()
    }

    pub(super) fn evict_expired(&mut self, now: Instant) -> Vec<Token> {
        let expired = self.expired(now).collect::<Vec<_>>();
        for token in &expired {
            self.waiting.remove(token);
        }
        expired
    }

    fn expired(&self, now: Instant) -> impl Iterator<Item = Token> {
        self.waiting
            .iter()
            .filter(move |(_, waiting)| waiting.since + self.timeout <= now)
            .map(|(&token, _)| token)
    }
}

impl<R: Enum, S> Default for Rendezvous<R, S> {
    fn default() -> Self {
        Self {
            waiting: Default::default(),
            timeout: RENDEZVOUS_TIMEOUT,
        }
    }
}

struct Waiting<R: Enum, S> {
    members: enum_map::Builder<R, S>,
    since: Instant,
}

impl<R: Enum, S> Waiting<R, S> {
    fn new(since: Instant) -> Self {
        Self {
            members: Default::default(),
            since,
        }
    }
}

pub(super) enum Arrival<R: Enum, C> {
    Waiting,
    Replaced(C),
    Completed(EnumMap<R, C>),
}
