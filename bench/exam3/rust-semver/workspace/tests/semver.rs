use semver::{ParseError, Req, Version};

fn ver(s: &str) -> Version {
    s.parse().unwrap()
}

fn req(s: &str) -> Req {
    s.parse().unwrap()
}

#[test]
fn reading_and_printing() {
    let x = ver("1.20.3-rc.1");
    assert_eq!((x.major, x.minor, x.patch), (1, 20, 3));
    assert_eq!(x.pre, ["rc", "1"]);
    assert_eq!(x.to_string(), "1.20.3-rc.1");
    assert_eq!(ver("0.0.0").to_string(), "0.0.0");
    assert_eq!(ver("1.0.0-x-y.0.a1").pre, ["x-y", "0", "a1"]);
    assert_eq!(ver("18446744073709551615.0.0").major, u64::MAX);
}

#[test]
fn bad_versions() {
    for s in ["1.2", "1.2.3.4", "01.2.3", "1.02.3", "1.2.3-", "1.2.3-a..b", "1.2.3-01", "1.2.3+build", " 1.2.3",
        "1.2.3-é", "a.b.c", "1..3", "18446744073709551616.0.0", ""]
    {
        assert_eq!(s.parse::<Version>(), Err(ParseError::Version(s.to_string())), "{s}");
    }
}

#[test]
fn ordering() {
    let sorted = ["1.0.0-alpha", "1.0.0-alpha.1", "1.0.0-alpha.beta", "1.0.0-beta", "1.0.0-beta.2", "1.0.0-beta.11",
        "1.0.0-rc.1", "1.0.0", "1.0.1", "1.2.0", "1.10.0", "2.0.0-0", "2.0.0"];
    let mut shuffled: Vec<Version> = sorted.iter().rev().map(|s| ver(s)).collect();
    shuffled.swap(2, 9);
    shuffled.sort();
    assert_eq!(shuffled.iter().map(|x| x.to_string()).collect::<Vec<_>>(), sorted);
    assert!(ver("1.0.0-2") < ver("1.0.0-10"));
    assert!(ver("1.0.0-10") < ver("1.0.0-1a"));
    assert!(ver("1.0.0-B") < ver("1.0.0-a"));
    assert_eq!(ver("1.0.0-a"), ver("1.0.0-a"));
}

#[test]
fn simple_operators() {
    let r = req(">=1.2.0, <1.5.0");
    assert!(r.matches(&ver("1.2.0")) && r.matches(&ver("1.4.9")));
    assert!(!r.matches(&ver("1.5.0")) && !r.matches(&ver("1.1.9")));
    assert!(req("=1.2.3").matches(&ver("1.2.3")) && !req("=1.2.3").matches(&ver("1.2.4")));
    assert!(req(">1.2.3").matches(&ver("1.2.4")) && !req(">1.2.3").matches(&ver("1.2.3")));
    assert!(req("<=1.2.3").matches(&ver("1.2.3")) && !req("<=1.2.3").matches(&ver("1.2.4")));
    assert!(req("  >1.0.0 ,<2.0.0  ").matches(&ver("1.5.0")));
}

#[test]
fn tilde_and_caret() {
    let t = req("~1.2.3");
    assert!(t.matches(&ver("1.2.9")) && !t.matches(&ver("1.3.0")) && !t.matches(&ver("1.2.2")));
    for (r, yes, no) in [("^1.2.3", "1.9.0", "2.0.0"), ("1.2.3", "1.9.0", "2.0.0"), ("^0.2.3", "0.2.9", "0.3.0"),
        ("^0.0.3", "0.0.3", "0.0.4"), ("^0.0.0", "0.0.0", "0.0.1")]
    {
        assert!(req(r).matches(&ver(yes)), "{r} {yes}");
        assert!(!req(r).matches(&ver(no)), "{r} {no}");
    }
    assert!(!req("^1.2.3").matches(&ver("1.2.2")));
}

#[test]
fn pre_releases_need_to_be_asked_for() {
    assert!(!req(">=1.0.0").matches(&ver("2.0.0-rc.1")));
    assert!(!req("^1.2.3").matches(&ver("2.0.0-alpha")));
    assert!(!req("^1.2.3").matches(&ver("1.4.0-beta")));
    assert!(req(">=1.4.0-alpha").matches(&ver("1.4.0-beta")));
    assert!(!req(">=1.4.0-alpha").matches(&ver("1.4.1-beta")));
    assert!(req(">=1.4.0-alpha").matches(&ver("1.4.1")));
    assert!(req("^1.4.0-alpha").matches(&ver("1.4.0")));
    assert!(!req(">=1.4.0-beta").matches(&ver("1.4.0-alpha")));
    assert!(req("=1.4.0-rc.1, >1.0.0").matches(&ver("1.4.0-rc.1")));
}

#[test]
fn best_match() {
    let all: Vec<Version> = ["1.0.0", "1.4.2", "1.10.0", "2.0.0", "1.11.0-rc.1"].iter().map(|s| ver(s)).collect();
    assert_eq!(req("^1.0.0").best(&all).map(|x| x.to_string()).as_deref(), Some("1.10.0"));
    assert_eq!(req("~1.4.0").best(&all).map(|x| x.to_string()).as_deref(), Some("1.4.2"));
    assert_eq!(req(">=1.11.0-rc.0").best(&all).map(|x| x.to_string()).as_deref(), Some("2.0.0"));
    assert_eq!(req(">=1.11.0-rc.0, <2.0.0").best(&all).map(|x| x.to_string()).as_deref(), Some("1.11.0-rc.1"));
    assert_eq!(req("^3.0.0").best(&all), None);
}

#[test]
fn bad_requirements() {
    for s in ["", ">1.0", "1.0.0,", ">= 1.0.0", "=>1.0.0", "1.0.0 2.0.0", "<1.0.0,,>0.1.0", "~>1.0.0"] {
        assert_eq!(s.parse::<Req>().err(), Some(ParseError::Req(s.to_string())), "{s}");
    }
}

#[test]
fn errors_print() {
    assert_eq!(ParseError::Version("1.02.3".into()).to_string(), "invalid version: 1.02.3");
    assert_eq!(ParseError::Req(">1.0".into()).to_string(), "invalid requirement: >1.0");
}
