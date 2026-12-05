use std::cmp::Ordering;

/// Finds the index of `key` in a sorted `array` using binary search.
///
/// Works on any slice of `Ord`-able elements (slices, arrays, `Vec`s) and
/// compares against a key of a comparable type.
/// Returns `Some(index)` if found, otherwise `None`.
pub fn find<T, U>(array: &[T], key: U) -> Option<usize>
where
    T: PartialOrd<U>,
{
    let (mut left, mut right) = (0, array.len());

    while left < right {
        // Compute the middle index without risking integer overflow.
        let mid = left + (right - left) / 2;

        match array[mid].partial_cmp(&key) {
            Some(Ordering::Equal) => return Some(mid),
            Some(Ordering::Less) => left = mid + 1,
            Some(Ordering::Greater) => right = mid,
            // Incomparable element (e.g. NaN); treat as not found.
            None => return None,
        }
    }

    None
}
