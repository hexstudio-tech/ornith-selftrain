The error is simple: `Decimal` doesn't implement `Debug`. I need to derive `Debug` for the `Decimal` struct. Let me add `#[derive(Debug)]` to the struct.

Let me update the file.