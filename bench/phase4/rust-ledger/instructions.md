# Ledger

Implement `Ledger`, a set of named accounts holding amounts in cents (`i64`).

- `.open(name, overdraft_limit) -> Result<(), LedgerError>`: a new account with balance 0 that may go down to
  `-overdraft_limit` (a limit is `>= 0`); `LedgerError::Exists(name)` if the name is taken.
- `.deposit(name, cents)`, `.withdraw(name, cents)` and `.transfer(from, to, cents)` all return
  `Result<(), LedgerError>`. Amounts must be positive (`LedgerError::BadAmount`); unknown accounts give
  `LedgerError::NoAccount(name)` (for a transfer, `from` is checked before `to`); going below the limit gives
  `LedgerError::Insufficient { name, balance, needed }` where `needed` is the requested amount; a transfer to the same
  account is `LedgerError::SameAccount`. Checks happen in this order: amount, accounts, same account, funds. On error
  nothing changes.
- `.balance(name) -> Option<i64>`.
- `.apply(ops: &[Op]) -> Result<(), (usize, LedgerError)>`: runs the operations (`Op::Deposit(name, cents)`,
  `Op::Withdraw(..)`, `Op::Transfer(from, to, cents)`, with `String` names) **all or nothing**: on the first failing
  operation the ledger is left exactly as before `apply` and the error comes with that operation's index.
- `.history(name) -> Vec<Entry>`: every successful change of that account, oldest first, as `Entry { delta, balance }`
  (`delta` is `+cents` or `-cents`, `balance` the balance after it). Operations undone by a failed `apply` are not in it.
- `{}` on a `Ledger` lists the accounts sorted by name, one per line: `alice: 12.50`, `bob: -3.05` (two decimals, a minus
  sign for negative balances, `0.00` for zero), each line ending with `\n`.
- `LedgerError` is a standard error; it prints as `account x exists`, `no account x`, `amount must be positive`,
  `x has 1.00, needs 5.00` (amounts written as in `{}`, e.g. `-0.05`) and `same account`.
