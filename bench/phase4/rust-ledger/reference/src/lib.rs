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

#[derive(Clone, Default)]
struct Account {
    limit: i64,
    balance: i64,
    history: Vec<Entry>,
}

#[derive(Clone, Default)]
pub struct Ledger {
    accounts: HashMap<String, Account>,
}

fn money(c: i64) -> String {
    let sign = if c < 0 { "-" } else { "" };
    format!("{sign}{}.{:02}", c.unsigned_abs() / 100, c.unsigned_abs() % 100)
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LedgerError::Exists(n) => write!(f, "account {n} exists"),
            LedgerError::NoAccount(n) => write!(f, "no account {n}"),
            LedgerError::BadAmount => write!(f, "amount must be positive"),
            LedgerError::Insufficient { name, balance, needed } => {
                write!(f, "{name} has {}, needs {}", money(*balance), money(*needed))
            }
            LedgerError::SameAccount => write!(f, "same account"),
        }
    }
}

impl std::error::Error for LedgerError {}

impl Ledger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self, name: &str, overdraft_limit: i64) -> Result<(), LedgerError> {
        if self.accounts.contains_key(name) {
            return Err(LedgerError::Exists(name.to_string()));
        }
        self.accounts.insert(name.to_string(), Account { limit: overdraft_limit, ..Default::default() });
        Ok(())
    }

    fn check(&self, name: &str, cents: i64) -> Result<(), LedgerError> {
        if cents <= 0 {
            return Err(LedgerError::BadAmount);
        }
        if self.accounts.contains_key(name) { Ok(()) } else { Err(LedgerError::NoAccount(name.to_string())) }
    }

    fn change(&mut self, name: &str, delta: i64) {
        let a = self.accounts.get_mut(name).unwrap();
        a.balance += delta;
        a.history.push(Entry { delta, balance: a.balance });
    }

    pub fn deposit(&mut self, name: &str, cents: i64) -> Result<(), LedgerError> {
        self.check(name, cents)?;
        self.change(name, cents);
        Ok(())
    }

    fn can_take(&self, name: &str, cents: i64) -> Result<(), LedgerError> {
        let a = &self.accounts[name];
        if a.balance - cents < -a.limit {
            return Err(LedgerError::Insufficient { name: name.to_string(), balance: a.balance, needed: cents });
        }
        Ok(())
    }

    pub fn withdraw(&mut self, name: &str, cents: i64) -> Result<(), LedgerError> {
        self.check(name, cents)?;
        self.can_take(name, cents)?;
        self.change(name, -cents);
        Ok(())
    }

    pub fn transfer(&mut self, from: &str, to: &str, cents: i64) -> Result<(), LedgerError> {
        self.check(from, cents)?;
        self.check(to, cents)?;
        if from == to {
            return Err(LedgerError::SameAccount);
        }
        self.can_take(from, cents)?;
        self.change(from, -cents);
        self.change(to, cents);
        Ok(())
    }

    pub fn balance(&self, name: &str) -> Option<i64> {
        self.accounts.get(name).map(|a| a.balance)
    }

    pub fn history(&self, name: &str) -> Vec<Entry> {
        self.accounts.get(name).map(|a| a.history.clone()).unwrap_or_default()
    }

    pub fn apply(&mut self, ops: &[Op]) -> Result<(), (usize, LedgerError)> {
        let before = self.clone();
        for (i, op) in ops.iter().enumerate() {
            let r = match op {
                Op::Deposit(n, c) => self.deposit(n, *c),
                Op::Withdraw(n, c) => self.withdraw(n, *c),
                Op::Transfer(a, b, c) => self.transfer(a, b, *c),
            };
            if let Err(e) = r {
                *self = before;
                return Err((i, e));
            }
        }
        Ok(())
    }
}

impl fmt::Display for Ledger {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut names: Vec<&String> = self.accounts.keys().collect();
        names.sort();
        for n in names {
            writeln!(f, "{n}: {}", money(self.accounts[n].balance))?;
        }
        Ok(())
    }
}
