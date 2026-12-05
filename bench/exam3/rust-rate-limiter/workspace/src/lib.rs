pub trait Clock {
    fn now_ms(&self) -> u64;
}

pub enum Denied {
    TooMany,
    RetryAfter(u64),
}

pub struct Limiter<C> {
    clock: C,
}
