The errors are:
1. Format string issues with `{` and `}` - need to escape them as `{{` and `}}`.
2. Need to import the operator traits from `std::ops`.

Let me fix both.

For the format strings:
- `write!(f, "{")?;` → `write!(f, "{{")?;`
- `write!(f, "}")` → `write!(f, "}}")`

And add `use std::ops::{BitOr, BitOrAssign, BitAnd, BitAndAssign, Sub, SubAssign, BitXor, BitXorAssign};` at the top.

Let me rewrite the file.