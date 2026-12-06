use std::fmt;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GaveUp {
    Exhausted,
    NotRetryable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure<E> {
    pub attempts: u32,
    pub last: E,
    pub gave_up: GaveUp,
}

#[derive(Debug, Clone, Copy)]
pub struct Policy {
    pub max_attempts: u32,
    pub base: Duration,
    pub factor: u32,
    pub max_delay: Duration,
    pub retry_if: Option<fn(&str) -> bool>,
}

impl Policy {
    pub fn new(max_attempts: u32, base: Duration) -> Policy {
        todo!("{max_attempts} {base:?}")
    }
}
