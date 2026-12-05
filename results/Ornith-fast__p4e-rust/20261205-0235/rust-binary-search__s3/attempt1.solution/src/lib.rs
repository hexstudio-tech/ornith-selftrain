use std::cmp::Ordering;

/// Finds the index of `key` in a sorted `array` using binary search.
///
/// Works on any slice of `Ord`-able elements (slices, arrays, `Vec`s) and
/// compares against a key of a compatible comparable type.
/// Returns `Some(index)` if found, otherwise `None`.
pub fn find<T, U>(array: &[T], key: U) -> Option<usize>
where
    T: Ord,
    T: PartialOrd<U>,
{
    let (mut left, mut right) = (0, array.len());

    while left < right {
        // Compute the middle index without risking integer overflow.
        let mid = left + (right - left) / 2;

        match array[mid].cmp(&key) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => left = mid + 1,
            Ordering::Greater => right = mid,
        }
    }

    None
}
