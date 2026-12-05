use event_bus::{Bus, Flow};
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn recorder(log: &Log, name: &'static str, flow: Flow) -> impl FnMut(&i32) -> Flow + 'static {
    let log = log.clone();
    move |e| {
        log.borrow_mut().push(format!("{name}{e}"));
        flow
    }
}

fn take(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.borrow_mut())
}

#[test]
fn subscription_order() {
    let log = Log::default();
    let mut bus = Bus::new();
    assert!(bus.is_empty());
    bus.subscribe(recorder(&log, "a", Flow::Continue));
    bus.subscribe(recorder(&log, "b", Flow::Continue));
    assert_eq!(bus.publish(&1), 2);
    assert_eq!(bus.publish(&2), 2);
    assert_eq!(take(&log), ["a1", "b1", "a2", "b2"]);
    assert_eq!(bus.len(), 2);
}

#[test]
fn priorities_then_subscription_order() {
    let log = Log::default();
    let mut bus = Bus::new();
    bus.subscribe(recorder(&log, "zero1-", Flow::Continue));
    bus.subscribe_with(-5, recorder(&log, "low-", Flow::Continue));
    bus.subscribe_with(10, recorder(&log, "high-", Flow::Continue));
    bus.subscribe_with(0, recorder(&log, "zero2-", Flow::Continue));
    bus.subscribe_with(10, recorder(&log, "high2-", Flow::Continue));
    bus.publish(&7);
    assert_eq!(take(&log), ["high-7", "high2-7", "zero1-7", "zero2-7", "low-7"]);
}

#[test]
fn stop_skips_the_rest_for_this_event_only() {
    let log = Log::default();
    let mut bus = Bus::new();
    bus.subscribe(recorder(&log, "a", Flow::Continue));
    bus.subscribe(recorder(&log, "stop", Flow::Stop));
    bus.subscribe(recorder(&log, "c", Flow::Continue));
    assert_eq!(bus.publish(&1), 2);
    assert_eq!(bus.publish(&2), 2);
    assert_eq!(take(&log), ["a1", "stop1", "a2", "stop2"]);
    assert_eq!(bus.len(), 3);
}

#[test]
fn unsubscribe_from_inside_and_outside() {
    let log = Log::default();
    let mut bus = Bus::new();
    let a = bus.subscribe(recorder(&log, "a", Flow::Continue));
    bus.subscribe(recorder(&log, "u", Flow::Unsubscribe));
    bus.subscribe(recorder(&log, "c", Flow::Continue));
    assert_eq!(bus.publish(&1), 3);
    assert_eq!(bus.len(), 2);
    assert!(bus.unsubscribe(a));
    assert!(!bus.unsubscribe(a));
    assert_eq!(bus.publish(&2), 1);
    assert_eq!(take(&log), ["a1", "u1", "c1", "c2"]);
}

#[test]
fn ids_are_never_reused() {
    let mut bus: Bus<i32> = Bus::new();
    let a = bus.subscribe(|_| Flow::Continue);
    assert!(bus.unsubscribe(a));
    let b = bus.subscribe(|_| Flow::Continue);
    assert_ne!(a, b);
    assert!(!bus.unsubscribe(a));
    assert_eq!(bus.len(), 1);
    let copy = b;
    assert!(bus.unsubscribe(copy));
    assert!(bus.is_empty());
}

#[test]
fn once_handlers() {
    let log = Log::default();
    let mut bus = Bus::new();
    bus.subscribe_once(recorder(&log, "once", Flow::Stop));
    bus.subscribe(recorder(&log, "b", Flow::Continue));
    assert_eq!(bus.publish(&1), 1);
    assert_eq!(bus.publish(&2), 1);
    assert_eq!(take(&log), ["once1", "b2"]);
    let id = bus.subscribe_once(recorder(&log, "never", Flow::Continue));
    assert!(bus.unsubscribe(id));
    assert_eq!(bus.publish(&3), 1);
    assert_eq!(take(&log), ["b3"]);
}

#[test]
fn handlers_keep_their_own_state() {
    let total = Rc::new(RefCell::new(0));
    let mut bus = Bus::new();
    let t = total.clone();
    let mut count = 0;
    bus.subscribe(move |e: &String| {
        count += 1;
        *t.borrow_mut() += e.len() * count;
        if count == 3 { Flow::Unsubscribe } else { Flow::Continue }
    });
    for word in ["ab", "cde", "f", "ghij"] {
        bus.publish(&word.to_string());
    }
    assert_eq!(*total.borrow(), 2 + 6 + 3);
    assert!(bus.is_empty());
    assert_eq!(bus.publish(&String::new()), 0);
}
