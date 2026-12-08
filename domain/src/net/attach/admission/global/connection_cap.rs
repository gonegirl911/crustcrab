use crate::net::attach::admission::Admission;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Clone)]
pub struct ConnectionCap {
    inner: Arc<Inner>,
}

impl ConnectionCap {
    pub fn new(limit: usize) -> Self {
        Self {
            inner: Arc::new(Inner {
                limit,
                pending: Default::default(),
            }),
        }
    }
}

impl Admission for ConnectionCap {
    type Permit = Permit;

    fn try_acquire(&self) -> Option<Self::Permit> {
        self.inner
            .pending
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |pending| {
                if pending < self.inner.limit {
                    Some(pending + 1)
                } else {
                    None
                }
            })
            .ok()?;

        Some(Permit {
            inner: self.inner.clone(),
        })
    }
}

pub struct Permit {
    inner: Arc<Inner>,
}

impl Drop for Permit {
    fn drop(&mut self) {
        self.inner.pending.fetch_sub(1, Ordering::Relaxed);
    }
}

struct Inner {
    limit: usize,
    pending: AtomicUsize,
}
