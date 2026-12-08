pub mod global;

pub trait Admission {
    type Permit;

    fn try_acquire(&self) -> Option<Self::Permit>;
}
