#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Coin {
    Five,
    Ten,
    Twenty,
    Fifty,
    Hundred,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    Paying { slot: usize, paid: u32 },
    OutOfOrder,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vend {
    pub slot: usize,
    pub change: Vec<Coin>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineError {
    NoSuchSlot,
    SoldOut,
    Busy,
    NotSelected,
    OutOfOrder,
    NoChange(Vec<Coin>),
}

pub struct Machine {}

impl Machine {
    pub fn new(slots: Vec<(u32, u32)>, coins: [(Coin, u32); 5]) -> Self {
        todo!("{slots:?} {coins:?}")
    }
}
