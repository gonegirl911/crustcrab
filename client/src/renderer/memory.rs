use std::slice;

pub(crate) enum State<'a, T: ?Sized, U = ()> {
    Immutable(&'a T),
    Mutable(&'a T),
    Uninit(U),
}

impl<T: ?Sized, U> State<'_, T, U> {
    pub(super) fn is_immutable(&self) -> bool {
        matches!(self, Self::Immutable(_))
    }
}

impl<T: ?Sized> State<'_, T, ()> {
    pub(crate) const UNINIT: Self = Self::Uninit(());
}

impl<'a, T, U> State<'a, [T], U> {
    pub(super) fn data(&self) -> Option<&[T]> {
        if let Self::Immutable(data) | Self::Mutable(data) = self {
            Some(data)
        } else {
            None
        }
    }
}

impl<'a, T> State<'a, [T], usize> {
    pub(super) fn from_ref(state: State<'a, T>) -> Self {
        match state {
            State::Immutable(value) => Self::Immutable(slice::from_ref(value)),
            State::Mutable(value) => Self::Mutable(slice::from_ref(value)),
            State::Uninit(()) => Self::Uninit(1),
        }
    }

    pub(super) fn len(&self) -> usize {
        match self {
            Self::Immutable(data) | Self::Mutable(data) => data.len(),
            &Self::Uninit(len) => len,
        }
    }
}

impl<T: ?Sized> Default for State<'_, T, ()> {
    fn default() -> Self {
        Self::UNINIT
    }
}

impl<T: ?Sized, U: Clone> Clone for State<'_, T, U> {
    fn clone(&self) -> Self {
        match self {
            &Self::Immutable(data) => Self::Immutable(data),
            &Self::Mutable(data) => Self::Mutable(data),
            Self::Uninit(fallback) => Self::Uninit(fallback.clone()),
        }
    }
}

impl<T: ?Sized, U: Copy> Copy for State<'_, T, U> {}
