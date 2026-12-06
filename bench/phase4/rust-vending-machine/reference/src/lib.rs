use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Coin {
    Five,
    Ten,
    Twenty,
    Fifty,
    Hundred,
}

impl Coin {
    fn cents(self) -> u32 {
        match self {
            Coin::Five => 5,
            Coin::Ten => 10,
            Coin::Twenty => 20,
            Coin::Fifty => 50,
            Coin::Hundred => 100,
        }
    }
}

const ALL: [Coin; 5] = [Coin::Hundred, Coin::Fifty, Coin::Twenty, Coin::Ten, Coin::Five];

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

pub struct Machine {
    slots: Vec<(u32, u32)>,
    box_: BTreeMap<Coin, u32>,
    state: State,
    inserted: Vec<Coin>,
}

/// Fewest coins for `amount` from `have` (counts in ALL order); None if impossible. Small amounts: exhaustive DP.
fn change(amount: u32, have: &BTreeMap<Coin, u32>) -> Option<Vec<Coin>> {
    let n = (amount / 5) as usize;
    let mut best: Vec<Option<Vec<Coin>>> = vec![None; n + 1];
    best[0] = Some(vec![]);
    for c in ALL {
        let (v, k) = ((c.cents() / 5) as usize, have.get(&c).copied().unwrap_or(0));
        for _ in 0..k {
            for a in (v..=n).rev() {
                if let Some(prev) = best[a - v].clone() {
                    if best[a].as_ref().is_none_or(|b| prev.len() + 1 < b.len()) {
                        let mut p = prev;
                        p.push(c);
                        best[a] = Some(p);
                    }
                }
            }
        }
    }
    best[n].take().map(|mut v| {
        v.sort_by(|a, b| b.cmp(a));
        v
    })
}

impl Machine {
    pub fn new(slots: Vec<(u32, u32)>, coins: [(Coin, u32); 5]) -> Self {
        let mut box_ = BTreeMap::new();
        for (c, k) in coins {
            *box_.entry(c).or_insert(0) += k;
        }
        Machine { slots, box_, state: State::Idle, inserted: vec![] }
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn coins(&self, c: Coin) -> u32 {
        self.box_.get(&c).copied().unwrap_or(0)
    }

    pub fn stock(&self, slot: usize) -> Option<u32> {
        self.slots.get(slot).map(|s| s.1)
    }

    pub fn select(&mut self, slot: usize) -> Result<(), MachineError> {
        match self.state {
            State::OutOfOrder => return Err(MachineError::OutOfOrder),
            State::Paying { .. } => return Err(MachineError::Busy),
            State::Idle => {}
        }
        match self.slots.get(slot) {
            None => Err(MachineError::NoSuchSlot),
            Some((_, 0)) => Err(MachineError::SoldOut),
            Some(_) => {
                self.state = State::Paying { slot, paid: 0 };
                Ok(())
            }
        }
    }

    fn take_back(&mut self) -> Vec<Coin> {
        for c in &self.inserted {
            *self.box_.get_mut(c).unwrap() -= 1;
        }
        std::mem::take(&mut self.inserted)
    }

    pub fn insert(&mut self, coin: Coin) -> Result<Option<Vend>, MachineError> {
        let (slot, paid) = match self.state {
            State::OutOfOrder => return Err(MachineError::OutOfOrder),
            State::Idle => return Err(MachineError::NotSelected),
            State::Paying { slot, paid } => (slot, paid + coin.cents()),
        };
        *self.box_.entry(coin).or_insert(0) += 1;
        self.inserted.push(coin);
        let price = self.slots[slot].0;
        if paid < price {
            self.state = State::Paying { slot, paid };
            return Ok(None);
        }
        self.state = State::Idle;
        match change(paid - price, &self.box_) {
            Some(ch) => {
                for c in &ch {
                    *self.box_.get_mut(c).unwrap() -= 1;
                }
                self.slots[slot].1 -= 1;
                self.inserted.clear();
                Ok(Some(Vend { slot, change: ch }))
            }
            None => Err(MachineError::NoChange(self.take_back())),
        }
    }

    pub fn cancel(&mut self) -> Vec<Coin> {
        if !matches!(self.state, State::Paying { .. }) {
            return vec![];
        }
        self.state = State::Idle;
        self.take_back()
    }

    pub fn service(&mut self, on: bool) {
        self.inserted.clear();
        self.state = if on { State::OutOfOrder } else { State::Idle };
    }
}
