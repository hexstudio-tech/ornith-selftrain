# Vending machine

Implement `Machine`, a vending machine as a state machine. Coins are `Coin::Five`, `Coin::Ten`, `Coin::Twenty`,
`Coin::Fifty`, `Coin::Hundred` (5 to 100 cents); products sit in numbered slots with a price and a stock.

- `Machine::new(slots: Vec<(u32 price, u32 stock)>, coins: [(Coin, u32); 5])`: the products and the coins already inside
  (used for change).
- States (`.state() -> State`): `State::Idle`, `State::Paying { slot, paid }`, `State::OutOfOrder`.
- `.select(slot) -> Result<(), MachineError>`: only when idle. `MachineError::NoSuchSlot`, `MachineError::SoldOut` (stock
  0). Starts paying with `paid: 0`.
- `.insert(coin) -> Result<Option<Vend>, MachineError>`: only while paying. The coin goes into the machine. When `paid`
  reaches the price, the product comes out: stock goes down, the change is given with the fewest coins possible from the
  coins in the machine (the inserted ones included), and the machine is idle again; the result is
  `Some(Vend { slot, change: Vec<Coin> })` with the change from the largest coin down. If exact change is impossible, all
  coins of this purchase are returned instead: `Err(MachineError::NoChange(coins))` with the inserted coins in the order
  they were inserted, the stock does not change and the machine is idle.
- `.cancel() -> Vec<Coin>`: while paying, returns the inserted coins (in order) and goes idle; otherwise returns nothing.
- `.service(on: bool)`: `true` puts the machine out of order (an ongoing purchase is cancelled and its coins are lost to the
  machine's coin box); `false` makes it idle again. Out of order, `select` and `insert` give
  `MachineError::OutOfOrder`. In the wrong state, `select` and `insert` give `MachineError::Busy` and
  `MachineError::NotSelected`.
- `.coins(coin) -> u32` how many of that coin are inside; `.stock(slot) -> Option<u32>`.
