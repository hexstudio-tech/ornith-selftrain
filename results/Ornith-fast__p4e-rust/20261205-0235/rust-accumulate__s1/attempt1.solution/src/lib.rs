/// Apply `function` to each element of `input`, returning a new `Vec` with the results.
///
/// Implemented manually (no `Iterator::map` / `collect`) to comply with the
/// task restriction against using the standard library's transform helpers.
pub fn map<I, F, T>(input: I, mut function: F) -> Vec<T>
where
    I: IntoIterator,
    F: FnMut(I::Item) -> T,
{
    let mut result = Vec::new();
    for item in input {
        result.push(function(item));
    }
    result
}
