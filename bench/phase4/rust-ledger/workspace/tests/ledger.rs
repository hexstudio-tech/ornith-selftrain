use ledger::{Entry, Ledger, LedgerError as E, Op};

fn setup() -> Ledger {
    let mut l = Ledger::new();
    l.open("alice", 0).unwrap();
    l.open("bob", 500).unwrap();
    l.deposit("alice", 1000).unwrap();
    l
}

#[test]
fn open_and_basic_operations() {
    let mut l = setup();
    assert_eq!(l.open("alice", 0), Err(E::Exists("alice".into())));
    assert_eq!(l.balance("alice"), Some(1000));
    assert_eq!(l.balance("carol"), None);
    l.withdraw("alice", 250).unwrap();
    l.transfer("alice", "bob", 300).unwrap();
    assert_eq!((l.balance("alice"), l.balance("bob")), (Some(450), Some(300)));
}

#[test]
fn errors_change_nothing() {
    let mut l = setup();
    assert_eq!(l.deposit("alice", 0), Err(E::BadAmount));
    assert_eq!(l.withdraw("alice", -5), Err(E::BadAmount));
    assert_eq!(l.deposit("zed", 5), Err(E::NoAccount("zed".into())));
    assert_eq!(l.transfer("x", "y", 5), Err(E::NoAccount("x".into())));
    assert_eq!(l.transfer("alice", "y", 5), Err(E::NoAccount("y".into())));
    assert_eq!(l.transfer("alice", "alice", 5), Err(E::SameAccount));
    assert_eq!(l.withdraw("alice", 1001), Err(E::Insufficient { name: "alice".into(), balance: 1000, needed: 1001 }));
    assert_eq!(l.transfer("bob", "alice", 501), Err(E::Insufficient { name: "bob".into(), balance: 0, needed: 501 }));
    assert_eq!((l.balance("alice"), l.balance("bob")), (Some(1000), Some(0)));
    assert_eq!(l.history("alice"), vec![Entry { delta: 1000, balance: 1000 }]);
}

#[test]
fn overdraft_limit() {
    let mut l = setup();
    l.transfer("bob", "alice", 500).unwrap();
    assert_eq!(l.balance("bob"), Some(-500));
    assert!(l.withdraw("bob", 1).is_err());
}

#[test]
fn apply_is_all_or_nothing() {
    let mut l = setup();
    let ok = [Op::Transfer("alice".into(), "bob".into(), 400), Op::Withdraw("bob".into(), 900)];
    assert_eq!(l.apply(&ok), Ok(()));
    assert_eq!((l.balance("alice"), l.balance("bob")), (Some(600), Some(-500)));
    let bad = [Op::Deposit("bob".into(), 100), Op::Withdraw("alice".into(), 50), Op::Withdraw("alice".into(), 551)];
    assert_eq!(l.apply(&bad), Err((2, E::Insufficient { name: "alice".into(), balance: 550, needed: 551 })));
    assert_eq!((l.balance("alice"), l.balance("bob")), (Some(600), Some(-500)));
    assert_eq!(l.history("bob"), vec![Entry { delta: 400, balance: 400 }, Entry { delta: -900, balance: -500 }]);
    assert_eq!(l.apply(&[Op::Deposit("nobody".into(), 1)]), Err((0, E::NoAccount("nobody".into()))));
    assert_eq!(l.apply(&[]), Ok(()));
}

#[test]
fn history() {
    let mut l = setup();
    l.transfer("alice", "bob", 300).unwrap();
    l.withdraw("bob", 700).unwrap();
    assert_eq!(
        l.history("alice"),
        vec![Entry { delta: 1000, balance: 1000 }, Entry { delta: -300, balance: 700 }]
    );
    assert_eq!(l.history("bob"), vec![Entry { delta: 300, balance: 300 }, Entry { delta: -700, balance: -400 }]);
    assert_eq!(l.history("nobody"), vec![]);
}

#[test]
fn display() {
    let mut l = setup();
    l.open("carol", 0).unwrap();
    l.withdraw("alice", 1).unwrap();
    l.transfer("bob", "alice", 305).unwrap();
    assert_eq!(l.to_string(), "alice: 13.04\nbob: -3.05\ncarol: 0.00\n");
    assert_eq!(Ledger::new().to_string(), "");
    l.transfer("carol", "alice", 0).unwrap_err();
}

#[test]
fn error_messages() {
    assert_eq!(E::Exists("a".into()).to_string(), "account a exists");
    assert_eq!(E::NoAccount("b".into()).to_string(), "no account b");
    assert_eq!(E::BadAmount.to_string(), "amount must be positive");
    assert_eq!(E::Insufficient { name: "x".into(), balance: 100, needed: 500 }.to_string(), "x has 1.00, needs 5.00");
    assert_eq!(E::Insufficient { name: "y".into(), balance: -5, needed: 1 }.to_string(), "y has -0.05, needs 0.01");
    let e: Box<dyn std::error::Error> = Box::new(E::SameAccount);
    assert_eq!(e.to_string(), "same account");
}
