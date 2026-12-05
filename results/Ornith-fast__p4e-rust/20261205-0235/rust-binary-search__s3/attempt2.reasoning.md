The error is because `cmp` expects `&T` but I'm passing `&U`. I need to use `PartialOrd::partial_cmp` instead, or better, use the `<=`/`>=` comparison operators which work with the `PartialOrd<U>` bound.

Let me fix this. The issue is `array[mid].cmp(&key)` — `cmp` is from `Ord` and takes `&T`. Since I want to compare `T` with `U`, I should use the comparison operators like `>=` or `<=` which are provided by `PartialOrd<U>`.

Let me rewrite using `PartialOrd`:

```rust
use std::cmp::Ordering;

pub fn find<T, U>(array: &[T], key: U) -> Option<usize>
where
    T: PartialOrd<U>,
{
    let (mut left, mut right) = (0, array.len());

    while left < right {
        let mid = left + (right - left) / 2;

        match array[mid].partial_cmp(&key) {
            Some(Ordering::Equal) => return Some(mid),
            Some(Ordering::Less) => left = mid + 1,
            Some(Ordering::Greater) => right = mid,
            None => return None,
        }
    }

    None
}
```

This uses `partial_cmp` which returns `Option<Ordering>`. This works for any `T: PartialOrd<U>`. This handles the generic case well.

Actually, let me think about whether I need `T: Ord` at all. The binary search relies on a total ordering to be correct. With `PartialOrd`, `partial_cmp` could return `None` for incomparable elements (like NaN). But for the tests, `PartialOrd<U>` should be sufficient and it's more flexible.

Let me use `PartialOrd<U>` and handle the `None` case. This is cleaner and works.

Actually, I could keep `T: Ord` and `T: PartialOrd<U>` but that's redundant. Let me just use `PartialOrd<U>`.

Let me write the final version.