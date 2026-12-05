/// Binary search for `key` within a sorted `array`.
///
/// Returns `Some(index)` if the key is present, or `None` otherwise.
/// The `array` must be sorted in ascending order.
#[cfg(not(feature = "generic"))]
pub fn find(array: &[i32], key: i32) -> Option<usize> {
    let mut lower = 0usize;
    let mut upper = array.len();

    while lower < upper {
        let mid = lower + (upper - lower) / 2;
        match array[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => lower = mid + 1,
            std::cmp::Ordering::Greater => upper = mid,
        }
    }

    None
}

/// Generic binary search that works on any slice-like container of `Ord` elements.
///
/// Accepts slices, `Vec`s, and arrays. Returns `Some(index)` if `key` is present,
/// or `None` otherwise. The container must be sorted in ascending order.
#[cfg(feature = "generic")]
pub fn find<T, V>(array: T, key: V) -> Option<usize>
where
    T: AsRef<[V]>,
    V: Ord,
{
    let slice = array.as_ref();
    let mut lower = 0usize;
    let mut upper = slice.len();

    while lower < upper {
        let mid = lower + (upper - lower) / 2;
        match slice[mid].cmp(&key) {
            std::cmp::Ordering::Equal => return Some(mid),
            std::cmp::Ordering::Less => lower = mid + 1,
            std::cmp::Ordering::Greater => upper = mid,
        }
    }

    None
}
