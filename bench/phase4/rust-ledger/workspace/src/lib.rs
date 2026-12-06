use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    Exists(String),
    NoAccount(String),
    BadAmount,
    Insufficient { name: String, balance: i64, needed: i64 },
    SameAccount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    Deposit(String, i64),
    Withdraw(String, i64),
    Transfer(String, String, i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub delta: i64,
    pub balance: i64,
}

#[derive(Default)]
pub struct Ledger {
    accounts: HashMap<String, ()>,
}

impl Ledger {
    pub fn new() -> Self {
        todo!()
    }
}
