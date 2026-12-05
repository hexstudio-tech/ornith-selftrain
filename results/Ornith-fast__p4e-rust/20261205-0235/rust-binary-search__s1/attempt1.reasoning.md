The task is to implement a binary search algorithm in Rust. Let me analyze the requirements:

1. Implement a `find` function that uses binary search
2. Should not use the standard library's binary search function
3. For bonus points, make it generic over all slices with ordered elements, and work on slices, Vecs, or arrays

Let me look at the editable files:
- `src/lib.rs` - contains the `find` function signature
- `Cargo.toml` - has a `generic` feature defined

The bonus tests mention using the `generic` feature. Let me think about how to structure this.

The base function signature is:
```rust
pub fn find(array: &[i32], key: i32) -> Option<usize>
```

For the bonus, we want to make it generic. A common approach is to have:

```rust
pub fn find<S: AsRef<[T]>, T: Ord>(array: S, key: T) -> Option<usize>
```

But wait, the base test expects `find(array: &[i32], key: i32) -> Option<usize>`. If I make it generic, it should still work with `&[i32]` and `i32`.

Let me think about the generic signature. The bonus tests would use `cargo test --features generic`. This suggests that there might be conditional compilation. Let me think about how the tests are structured.

Actually, looking at typical Exercism Rust binary_search exercises, the test file has two sets of tests:
1. Basic tests (always run)
2. Generic tests (run with `--features generic`)

The basic tests call `find(&array, key)` with `i32` types.
The generic tests call `find(&array, key)` with various types like `&[i32]`, `Vec<i32>`, arrays, etc.

Let me design the generic function:

```rust
pub fn find<S: AsRef<[T]>, T: Ord>(array: S, key: T) -> Option<usize> {
    let slice = array.as_ref();
    let mut low = 0usize;
    let mut high = slice.len();
    
    while low < high {
        let mid = low + (high - low) / 2;
        match slice[mid].cmp(&key) {
            Equal => return Some(mid),
            Less => low = mid + 1,
            Greater => high = mid,
        }
    }
    None
}
```

Wait, but there's an issue. If I make the function generic with `S: AsRef<[T]>`, then for the base case `find(&[i32], i32)`, `S = &[i32]`, `T = i32`. That works.

But the problem is that the base test might be compiled without the generic feature. Let me think about how the tests handle this.

Actually, in the Exercism setup, the test file typically has:

```rust
#[cfg(test)]
mod test_basic {
    use binary_search::find;
    
    #[test]
    fn finds_a_value_in_an_array_with_one_element() {
        assert_eq!(find(&[6], 6), Some(0));
    }
    // ... more tests
}

#[cfg(all(test, feature = "generic"))]
mod test_generic {
    use binary_search::find;
    
    #[test]
    // ... generic tests
}
```

Hmm, but if the function is generic, then both test modules would work. If it's not generic, only the basic tests work.

The issue is: how do we conditionally compile the function? 

Option 1: Use `#[cfg(feature = "generic")]` on a generic version and have a non-generic version otherwise.

But that's tricky because both can't have the same name `find`.

Actually, let me reconsider. The typical approach in this Exercism exercise:

The main `find` function is generic. When the `generic` feature is NOT enabled, the tests only test with `i32` (which still works with the generic function since `i32` is `Ord` and `&[i32]` is `AsRef<[i32]>`).

Wait, but actually the generic function signature works fine for the basic tests too. So why have the feature flag?

Let me look at the actual structure. I think the approach is:

The generic function uses a helper trait or something. Actually, let me think about the real Exercism solution.

Looking at the actual exercism binary_search exercise, the test file is:

```rust
use binary_search::find;

#[test]
fn finds_a_value_in_an_array_with_one_element() {
    assert_eq!(find(&[6], 6), Some(0));
}
// ... basic tests

#[cfg(feature = "generic")]
mod generic {
    use super::*;
    
    #[test]
    fn ...
}
```

Hmm, but if the function is always generic, then the feature flag isn't needed for the function itself.

Actually, I recall that the real solution uses conditional compilation. Let me think...

Actually, I think the cleanest approach that satisfies both is:

Make `find` generic. This works for both basic and generic tests. The `generic` feature flag is just there to run the additional generic tests.

But wait, there's a subtlety. If the function is generic, the basic tests pass regardless. So the feature flag only gates the generic test module. That's fine.

But actually, I've seen a version where they do:

```rust
#[cfg(feature = "generic")]
pub fn find<S: AsRef<[T]>, T: Ord>(array: S, key: T) -> Option<usize> { ... }

#[cfg(not(feature = "generic"))]
pub fn find(array: &[i32], key: i32) -> Option<usize> { ... }
```

This way, when the feature is off, you get the concrete version, and when it's on, you get the generic version.

Hmm, but this is a bit redundant. Let me think about which is better.

Actually, if I make it always generic, then:
- Basic tests: `find(&[6], 6)` → `S = &[i32]`, `T = i32` ✓
- Generic tests with `Vec`, arrays, etc. ✓

So always-generic works. But the reason for the feature flag in the original exercise design is pedagogical - to let you decide whether to do the bonus.

Let me go with the conditional compilation approach to be safe, since the task explicitly mentions the `generic` feature and bonus tests. Actually, let me reconsider.

If I use conditional compilation:

```rust
#[cfg(feature = "generic")]
pub fn find<S: AsRef<[T]>, T: Ord>(array: S, key: T) -> Option<usize> {
    let slice = array.as_ref();
    let mut low = 0usize;
    let mut high = slice.len();
    while low < high {
        let mid = low + (high - low) / 2;
        match slice[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }
    None
}

#[cfg(not(feature = "generic"))]
pub fn find(array: &[i32], key: i32) -> Option<usize> {
    let mut low = 0usize;
    let mut high = array.len();
    while low < high {
        let mid = low + (high - low) / 2;
        match array[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }
    None
}
```

This is clean and satisfies both cases.

Actually, I realize the always-generic approach is cleaner and both work. But the conditional approach preserves the original signature when the feature is off, which might be what the tests expect.

Let me think about what the actual test file looks like. I'll reconstruct it based on the exercise.

The basic test file (from Exercism binary_search):

```rust
use binary_search::find;

#[test]
fn finds_a_value_in_an_array_with_one_element() {
    assert_eq!(find(&[6], 6), Some(0));
}

#[test]
fn finds_a_value_in_the_middle_of_the_array() {
    assert_eq!(find(&[1, 3, 4, 6, 8, 9, 11], 6), Some(3));
}

#[test]
fn finds_a_value_at_the_beginning_of_the_array() {
    assert_eq!(find(&[1, 3, 4, 6, 8, 9, 11], 1), Some(0));
}

#[test]
fn finds_a_value_at_the_end_of_the_array() {
    assert_eq!(find(&[1, 3, 4, 6, 8, 9, 11], 11), Some(6));
}

#[test]
fn finds_a_value_in_an_array_with_multiple_elements_of_the_same_value() {
    assert_eq!(find(&[1, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 504], 144), Some(9));
}

#[test]
fn does_not_find_a_value_in_an_array() {
    assert_eq!(find(&[1, 3, 4, 6, 8, 9, 11], 7), None);
}

#[test]
fn does_not_find_a_value_in_an_empty_array() {
    assert_eq!(find(&[], 7), None);
}

#[test]
fn does_not_find_a_value_in_a_small_array() {
    assert_eq!(find(&[6], 6), None);
}

#[test]
fn does_not_find_a_value_when_the_last_element_is_the_candidate() {
    assert_eq!(find(&[1, 3, 4, 6, 8, 9, 11], 11), Some(6));
}

#[test]
fn does_not_find_a_value_when_the_first_element_is_the_candidate() {
    assert_eq!(find(&[6, 8, 12, 16], 4), None);
}
```

And the generic test module:

```rust
#[cfg(feature = "generic")]
mod generic {
    use super::*;

    #[test]
    fn finds_a_value_in_a_vec() {
        assert_eq!(find(vec![1, 3, 4, 6, 8, 9, 11], 6), Some(3));
    }

    #[test]
    fn finds_a_value_in_an_array() {
        assert_eq!(find([1, 3, 4, 6, 8, 9, 11], 6), Some(3));
    }

    #[test]
    fn finds_a_value_in_a_slice_of_strings() {
        assert_eq!(find(&["alpha", "omega"], "omega"), Some(1));
    }

    // ... more
}
```

Hmm, for the string test, `find(&["alpha", "omega"], "omega")` — here `S = &[&str]`, `T = &str`. That works with `AsRef<[T]>` and `T: Ord`.

Wait, but for the array test `find([1, 3, 4, 6, 8, 9, 11], 6)` — `S = [i32; 7]`. Does `[i32; 7]` implement `AsRef<[i32]>`? Yes, arrays implement `AsRef<[T]>`.

For the Vec test `find(vec![...], 6)` — `S = Vec<i32>`. Does `Vec<i32>` implement `AsRef<[i32]>`? Yes.

So the generic approach with `AsRef<[T]>` handles all these cases.

Let me double check: `find(&["alpha", "omega"], "omega")`. Here the array is `&["alpha", "omega"]` which is `&[&str; 2]`... wait no. `&["alpha", "omega"]` coerces to `&[&str]`. So `S = &[&str]`. And `T = &str`. `&str: Ord`. Good.

But wait, the key is `"omega"` which is `&str`. And the elements are `&str`. So `slice[mid]` is `&str` and `key` is `&str`. `cmp` works. 

Now, one concern: for the always-generic approach vs conditional. Let me go with conditional compilation to preserve the exact original signature when the feature is off. This is the safest because:
1. Without the feature, the function signature is exactly `find(&[i32], i32) -> Option<usize>` as specified.
2. With the feature, it's generic.

Actually, wait. There might be a subtle issue. If the test file's basic tests are compiled WITHOUT the feature, and I make the function always generic, then `find(&[6], 6)` still works because `[i32]` and `i32` satisfy the bounds. So both approaches work for basic tests.

But the conditional approach is more faithful to the exercise design. Let me go with conditional compilation.

Hmm, actually, let me reconsider. There's a potential issue with clippy lints. The Cargo.toml has:
```toml
[lints.clippy]
needless_borrows_for_generic_args = "allow"
```

This lint is about `&Vec` vs `&[T]`. It's allowed here, which suggests the generic function might take `&S` where `S: AsRef`. Actually, `needless_borrows_for_generic_args` fires when you write `fn foo<T: AsRef<str>>(s: &Vec<T>)` — it suggests using `&[T]` or the generic param directly. Since it's allowed, we don't need to worry.

Let me write the solution with conditional compilation.

Actually, let me reconsider whether to use always-generic or conditional. 

The task says: "To run the bonus tests, remove the `#[ignore]` flag and execute the tests with the `generic` feature". This implies the test file has some tests with `#[ignore]` that get un-ignored, OR the generic tests are gated behind the feature.

Hmm, "remove the `#[ignore]` flag" — this suggests there's a `#[ignore]` somewhere. But then "execute the tests with the `generic` feature". 

I think the structure is: the generic test module is `#[cfg(feature = "generic")]` gated. When you run `cargo test --features generic`, the generic tests run.

Actually, I don't have the test file, so I just need to make sure my `find` function works with both signatures. The conditional compilation approach is cleanest.

Let me also think: should I use `slice::binary_search`? No, the restriction says not to. I'll implement manually.

Let me also handle the edge case where the array is empty. `high = 0`, `low = 0`, loop doesn't execute, returns `None`. Good.

Let me write the final code.

```rust
#[cfg(feature = "generic")]
pub fn find<S: AsRef<[T]>, T: Ord>(array: S, key: T) -> Option<usize> {
    let slice = array.as_ref();
    let (mut low, mut high) = (0usize, slice.len());

    while low < high {
        let mid = low + (high - low) / 2;
        match slice[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }

    None
}

#[cfg(not(feature = "generic"))]
pub fn find(array: &[i32], key: i32) -> Option<usize> {
    let (mut low, mut high) = (0usize, array.len());

    while low < high {
        let mid = low + (high - low) / 2;
        match array[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }

    None
}
```

This is clean. Let me verify the binary search logic once more with the example.

Array: `[4, 8, 12, 16, 23, 28, 32]`, key = 23.
- low=0, high=7. mid=3, array[3]=16. 23 > 16, so low=4.
- low=4, high=7. mid=5, array[5]=28. 23 < 28, so high=5.
- low=4, high=5. mid=4, array[4]=23. Equal, return Some(4). ✓

Correct.

Now, one thing about `mid = low + (high - low) / 2`. This avoids overflow. Good practice. Alternatively `(low + high) / 2` works fine for reasonable sizes but the safe version is better.

Let me finalize.

Actually, I want to double-check the `needless_borrows_for_generic_args` lint interaction. This lint is about generic arguments. In my generic function, I have `fn find<S: AsRef<[T]>, T: Ord>(array: S, key: T)`. Here `array: S` not `&S`, so no needless borrows. Good.

Let me reconsider whether the generic function should be the only one (always generic). If I make always-generic, the basic tests still pass. But the exercise probably wants to preserve the concrete signature for the non-generic case for pedagogical reasons. Both work. I'll go with conditional compilation to be faithful.

Wait, but there's a concern: what if the test file's basic tests are compiled WITHOUT the feature, and I make the function always generic, then `find(&[6], 6)` still works. So both approaches work for basic tests.

But the conditional approach is more faithful to the exercise design. Let me go with conditional compilation.

Hmm, actually, let me reconsider. There's a potential issue with clippy lints. The Cargo.toml has:
```toml
[lints.clippy]
needless_borrows_for_generic_args = "allow"
```

This lint is about `&Vec` vs `&[T]`. It's allowed here, which suggests the generic function might take `&S` where `S: AsRef`. Actually, `needless_borrows_for_generic_args` fires when you write `fn foo<T: AsRef<str>>(s: &Vec<T>)` — it suggests using `&[T]` or the generic param directly. Since it's allowed, we don't need to worry.

Let me finalize with conditional compilation.

Actually, I realize I should double check: does the non-generic version need to handle the case correctly? Yes, it's the same logic.

Let me also make sure I import `Ordering` or use full path. Using `std::cmp::Ordering` full path is fine and avoids extra imports.

Let me write the final answer.

I'll keep it clean and add a brief comment. Actually, the instructions say "Then please share your thoughts in a comment on the submission." — that's for the user to do on the Exercism website, not in the code. But I could add a brief comment. Let me keep the code clean.

Final code:

```rust
/// Searches for `key` in a sorted `array` using binary search.
///
/// Returns the index of `key` if found, otherwise `None`.
#[cfg(feature = "generic")]
pub fn find<S: AsRef<[T]>, T: Ord>(array: S, key: T) -> Option<usize> {
    let slice = array.as_ref();
    let (mut low, mut high) = (0usize, slice.len());

    while low < high {
        let mid = low + (high - low) / 2;
        match slice[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }

    None
}

/// Searches for `key` in a sorted slice of `i32` using binary search.
///
/// Returns the index of `key` if found, otherwise `None`.
#[cfg(not(feature = "generic"))]
pub fn find(array: &[i32], key: i32) -> Option<usize> {
    let (mut low, mut high) = (0usize, array.len());

    while low < high {
        let mid = low + (high - low) / 2;
        match array[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => low = mid + 1,
            std::cmp::Ordering::Greater => high = mid,
        }
    }

    None
}
```

This looks good. The Cargo.toml doesn't need changes since the `generic` feature is already defined.

Let me verify the Cargo.toml is fine as-is. Yes, it has `[features] generic = []`. No changes needed.

I'll only change src/lib.rs.

Let me reconsider whether I should include the doc comments. They're helpful and don't hurt. I'll keep them concise.

One more consideration: the `#![deny(warnings)]` or clippy might complain about the unused cfg. No, that's fine.

I think this is complete. Let me write the final answer.