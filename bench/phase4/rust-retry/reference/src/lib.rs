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
        Policy { max_attempts, base, factor: 2, max_delay: Duration::from_secs(60), retry_if: None }
    }

    pub fn factor(self, factor: u32) -> Policy {
        Policy { factor, ..self }
    }

    pub fn max_delay(self, max_delay: Duration) -> Policy {
        Policy { max_delay, ..self }
    }

    pub fn retry_if(self, f: fn(&str) -> bool) -> Policy {
        Policy { retry_if: Some(f), ..self }
    }

    fn delay(&self, n: u32) -> Duration {
        let mut d = self.base;
        for _ in 2..n {
            d = d.checked_mul(self.factor).unwrap_or(self.max_delay);
            if d >= self.max_delay {
                break;
            }
        }
        d.min(self.max_delay)
    }
}

impl<E: fmt::Display> fmt::Display for Failure<E> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "failed after {} attempts: {}", self.attempts, self.last)
    }
}

impl<E: std::error::Error> std::error::Error for Failure<E> {}

pub fn retry<T, E, Op, Wait>(policy: &Policy, mut op: Op, mut wait: Wait) -> Result<T, Failure<E>>
where
    Op: FnMut(u32) -> Result<T, E>,
    Wait: FnMut(Duration),
    E: fmt::Display,
{
    let max = policy.max_attempts.max(1);
    let mut n = 1;
    loop {
        if n > 1 {
            wait(policy.delay(n));
        }
        match op(n) {
            Ok(v) => return Ok(v),
            Err(e) => {
                if policy.retry_if.is_some_and(|f| !f(&e.to_string())) {
                    return Err(Failure { attempts: n, last: e, gave_up: GaveUp::NotRetryable });
                }
                if n >= max {
                    return Err(Failure { attempts: n, last: e, gave_up: GaveUp::Exhausted });
                }
            }
        }
        n += 1;
    }
}
