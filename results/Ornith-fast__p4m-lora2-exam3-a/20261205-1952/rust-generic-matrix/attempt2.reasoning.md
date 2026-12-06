The errors are:
1. `MatrixError` doesn't implement `Debug` - need to add `#[derive(Debug)]`.
2. `T` doesn't implement `Display` in the `Display` impl - need to add `Display` bound.

Let me fix these.

For the `Display` impl, I need `T: fmt::Debug + fmt::Display`. Actually, since I'm using `format!("{}", ...)`, I need `T: Display`. Let me add that bound.

Let me update the code.