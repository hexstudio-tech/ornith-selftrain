use retry::{retry, Failure, GaveUp, Policy};
use std::time::Duration;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn succeeds_after_failures_with_backoff() {
    let mut waits = vec![];
    let mut calls = vec![];
    let r: Result<&str, String> = retry(
        &Policy::new(5, ms(100)),
        |n| {
            calls.push(n);
            if n < 4 { Err(format!("boom {n}")) } else { Ok("done") }
        },
        |d| waits.push(d),
    )
    .map_err(|f| f.last);
    assert_eq!(r, Ok("done"));
    assert_eq!(calls, vec![1, 2, 3, 4]);
    assert_eq!(waits, vec![ms(100), ms(200), ms(400)]);
}

#[test]
fn first_try_does_not_wait() {
    let mut waited = false;
    let r = retry(&Policy::new(3, ms(1)), |_| Ok::<u8, String>(7), |_| waited = true);
    assert_eq!(r, Ok(7));
    assert!(!waited);
}

#[test]
fn exhausted() {
    let mut waits = vec![];
    let r: Result<(), Failure<String>> = retry(&Policy::new(3, ms(10)).factor(3), |n| Err(format!("e{n}")), |d| waits.push(d));
    assert_eq!(r, Err(Failure { attempts: 3, last: "e3".to_string(), gave_up: GaveUp::Exhausted }));
    assert_eq!(waits, vec![ms(10), ms(30)]);
}

#[test]
fn zero_attempts_still_tries_once() {
    let mut n = 0;
    let r: Result<(), _> = retry(&Policy::new(0, ms(5)), |_| { n += 1; Err("no") }, |_| {});
    assert_eq!(n, 1);
    assert_eq!(r.unwrap_err().attempts, 1);
}

#[test]
fn delay_is_capped_without_overflow() {
    let mut waits = vec![];
    let p = Policy::new(80, Duration::from_secs(1)).factor(10).max_delay(Duration::from_secs(30));
    let _ = retry(&p, |_| Err::<(), _>("x"), |d| waits.push(d));
    assert_eq!(waits.len(), 79);
    assert_eq!(&waits[..3], &[Duration::from_secs(1), Duration::from_secs(10), Duration::from_secs(30)]);
    assert!(waits.iter().all(|d| *d <= Duration::from_secs(30)));
    assert_eq!(waits[78], Duration::from_secs(30));
}

#[test]
fn not_retryable_stops_at_once() {
    fn transient(msg: &str) -> bool {
        msg.contains("timeout")
    }
    let mut waits = 0;
    let errors = ["timeout 1", "timeout 2", "forbidden", "timeout 4"];
    let r: Result<(), _> = retry(&Policy::new(10, ms(1)).retry_if(transient), |n| Err(errors[n as usize - 1]), |_| waits += 1);
    assert_eq!(r, Err(Failure { attempts: 3, last: "forbidden", gave_up: GaveUp::NotRetryable }));
    assert_eq!(waits, 2);
}

#[derive(Debug, PartialEq)]
struct Io(u8);
impl std::fmt::Display for Io {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "io error {}", self.0)
    }
}
impl std::error::Error for Io {}

#[test]
fn failure_prints_and_is_an_error() {
    let f: Failure<Io> = retry(&Policy::new(2, ms(1)), |n| Err::<(), _>(Io(n as u8)), |_| {}).unwrap_err();
    assert_eq!(f.to_string(), "failed after 2 attempts: io error 2");
    let e: Box<dyn std::error::Error> = Box::new(f);
    assert_eq!(e.to_string(), "failed after 2 attempts: io error 2");
}
