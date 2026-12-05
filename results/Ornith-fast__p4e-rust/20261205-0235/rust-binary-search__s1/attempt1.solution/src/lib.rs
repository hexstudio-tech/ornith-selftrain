/// Searches for `key` in a sorted `array` using binary search.
///
/// Returns the index of `key` if found, otherwise `None`.
/// Works on any slice-like container (`&[T]`, `Vec<T>`, `[T; N]`, ...) whose
/// elements implement `Ord`.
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
