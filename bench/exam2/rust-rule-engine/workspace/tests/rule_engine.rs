use rule_engine::{Engine, LimitReached, Outcome};
use std::cell::Cell;

fn collatz<'a>() -> Engine<'a, u64> {
    Engine::new()
        .rule("half", 0, |n| n % 2 == 0, |n| n / 2)
        .rule("grow", 0, |n| n % 2 == 1 && *n > 1, |n| 3 * n + 1)
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn no_rules() {
    assert_eq!(Engine::new().step(5), (5, None));
    assert_eq!(Engine::new().run(5, 0), Ok(Outcome { state: 5, fired: vec![] }));
}

#[test]
fn runs_until_nothing_applies_and_can_be_reused() {
    let e = collatz();
    assert_eq!(e.run(3, 100).unwrap().fired, names(&["grow", "half", "grow", "half", "half", "half", "half"]));
    assert_eq!(e.run(4, 100), Ok(Outcome { state: 1, fired: names(&["half", "half"]) }));
}

#[test]
fn priority_then_order() {
    let e = Engine::new()
        .rule("low", -1, |_: &i32| true, |n| n + 1)
        .rule("first", 5, |n| *n < 10, |n| n + 10)
        .rule("second", 5, |_| true, |n| n + 100);
    assert_eq!(e.step(0), (10, Some("first".to_string())));
    assert_eq!(e.step(10), (110, Some("second".to_string())));
}

#[test]
fn limit_is_an_error_only_if_a_rule_still_applies() {
    let e = collatz();
    assert_eq!(e.run(8, 3), Ok(Outcome { state: 1, fired: names(&["half", "half", "half"]) }));
    assert_eq!(e.run(8, 2), Err(LimitReached { state: 2, fired: names(&["half", "half"]) }));
    assert_eq!(e.run(8, 0), Err(LimitReached { state: 8, fired: vec![] }));
}

#[test]
fn closures_borrow_local_variables() {
    let calls = Cell::new(0);
    let words = vec!["uno".to_string(), "due".to_string()];
    let e = Engine::new().rule(
        "push",
        0,
        |v: &Vec<&str>| v.len() < words.len(),
        |mut v| {
            calls.set(calls.get() + 1);
            v.push(words[v.len()].as_str());
            v
        },
    );
    assert_eq!(e.run(Vec::new(), 9).unwrap().state, vec!["uno", "due"]);
    assert_eq!(calls.get(), 2);
}

struct Opaque(u8); // no Clone, no Debug, no PartialEq

#[test]
fn state_without_any_trait() {
    let e = Engine::new().rule("dec", 0, |o: &Opaque| o.0 > 0, |o| Opaque(o.0 - 1));
    match e.run(Opaque(3), 2) {
        Err(stop) => {
            assert_eq!(stop.state.0, 1);
            assert_eq!(stop.to_string(), "stopped after 2 rules");
        }
        Ok(_) => panic!("the limit was not respected"),
    }
    let (state, fired) = e.step(Opaque(0));
    assert_eq!((state.0, fired), (0, None));
}

#[test]
fn merge_keeps_the_order() {
    let a = Engine::new().rule("a", 1, |n: &i32| *n == 0, |n| n + 1);
    let b = Engine::new().rule("b", 1, |n: &i32| *n < 2, |n| n + 1).rule("c", 2, |n| *n == 2, |n| n + 1);
    assert_eq!(a.merge(b).run(0, 10), Ok(Outcome { state: 3, fired: names(&["a", "b", "c"]) }));
}

#[test]
fn captured_values_are_moved_in() {
    fn add<'a>(label: String, by: i32) -> Engine<'a, (i32, String)> {
        Engine::new().rule("add", 0, move |s: &(i32, String)| s.0 < by * 2, move |s| (s.0 + by, s.1 + &label))
    }
    assert_eq!(add("x".into(), 3).run((0, String::new()), 10).unwrap().state, (6, "xx".to_string()));
}
