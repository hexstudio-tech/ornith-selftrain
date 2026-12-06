use vending_machine::{Coin::*, Machine, MachineError as E, State, Vend};

fn machine(fives: u32) -> Machine {
    Machine::new(vec![(65, 2), (100, 0), (30, 5)], [(Five, fives), (Ten, 2), (Twenty, 1), (Fifty, 0), (Hundred, 0)])
}

#[test]
fn buying_with_change() {
    let mut m = machine(1);
    m.select(0).unwrap();
    assert_eq!(m.state(), State::Paying { slot: 0, paid: 0 });
    assert_eq!(m.insert(Fifty), Ok(None));
    assert_eq!(m.state(), State::Paying { slot: 0, paid: 50 });
    assert_eq!(m.insert(Fifty), Ok(Some(Vend { slot: 0, change: vec![Twenty, Ten, Five] })));
    assert_eq!(m.state(), State::Idle);
    assert_eq!(m.stock(0), Some(1));
    assert_eq!((m.coins(Fifty), m.coins(Twenty), m.coins(Ten), m.coins(Five)), (2, 0, 1, 0));
}

#[test]
fn exact_payment() {
    let mut m = machine(0);
    m.select(2).unwrap();
    m.insert(Twenty).unwrap();
    assert_eq!(m.insert(Ten), Ok(Some(Vend { slot: 2, change: vec![] })));
    assert_eq!(m.stock(2), Some(4));
}

#[test]
fn fewest_coins_even_when_greedy_fails() {
    let mut m = Machine::new(vec![(40, 1)], [(Five, 0), (Ten, 0), (Twenty, 3), (Fifty, 1), (Hundred, 0)]);
    m.select(0).unwrap();
    assert_eq!(m.insert(Hundred), Ok(Some(Vend { slot: 0, change: vec![Twenty, Twenty, Twenty] })));
    assert_eq!((m.coins(Twenty), m.coins(Fifty), m.coins(Hundred)), (0, 1, 1));
}

#[test]
fn inserted_coins_can_be_used_for_change() {
    let mut m = Machine::new(vec![(20, 1)], [(Five, 0), (Ten, 0), (Twenty, 0), (Fifty, 0), (Hundred, 0)]);
    m.select(0).unwrap();
    m.insert(Five).unwrap();
    m.insert(Five).unwrap();
    assert_eq!(m.insert(Twenty), Ok(Some(Vend { slot: 0, change: vec![Five, Five] })));
    assert_eq!((m.coins(Five), m.coins(Twenty)), (0, 1));
}

#[test]
fn no_change_returns_everything() {
    let mut m = machine(0);
    m.select(0).unwrap();
    m.insert(Fifty).unwrap();
    assert_eq!(m.insert(Twenty), Err(E::NoChange(vec![Fifty, Twenty])));
    assert_eq!(m.state(), State::Idle);
    assert_eq!(m.stock(0), Some(2));
    assert_eq!((m.coins(Fifty), m.coins(Twenty), m.coins(Ten)), (0, 1, 2));
}

#[test]
fn wrong_state_errors_and_cancel() {
    let mut m = machine(0);
    assert_eq!(m.select(9), Err(E::NoSuchSlot));
    assert_eq!(m.select(1), Err(E::SoldOut));
    assert_eq!(m.insert(Ten), Err(E::NotSelected));
    assert_eq!(m.cancel(), vec![]);
    m.select(2).unwrap();
    assert_eq!(m.select(0), Err(E::Busy));
    m.insert(Ten).unwrap();
    m.insert(Five).unwrap();
    assert_eq!(m.cancel(), vec![Ten, Five]);
    assert_eq!(m.state(), State::Idle);
    assert_eq!((m.coins(Ten), m.coins(Five)), (2, 0));
}

#[test]
fn selling_out() {
    let mut m = machine(10);
    for _ in 0..2 {
        m.select(0).unwrap();
        m.insert(Hundred).unwrap_or(None);
    }
    assert_eq!(m.stock(0), Some(0));
    assert_eq!(m.select(0), Err(E::SoldOut));
}

#[test]
fn service_mode() {
    let mut m = machine(0);
    m.select(2).unwrap();
    m.insert(Ten).unwrap();
    m.service(true);
    assert_eq!(m.state(), State::OutOfOrder);
    assert_eq!(m.coins(Ten), 3);
    assert_eq!(m.select(2), Err(E::OutOfOrder));
    assert_eq!(m.insert(Ten), Err(E::OutOfOrder));
    assert_eq!(m.cancel(), vec![]);
    m.service(false);
    assert_eq!(m.state(), State::Idle);
    m.select(2).unwrap();
    assert_eq!(m.cancel(), vec![]);
}
