/// Accumulate: applies `function` to each element of `input` and returns a
/// new collection containing the results, preserving order.
///
/// We deliberately avoid the standard library's `.map()`/`.collect()`
/// combinators and build the output with a basic loop instead.
///
/// The callback is `FnMut` so callers may mutate captured state while
/// iterating (e.g. a running counter).
pub fn map<T, U>(input: Vec<T>, function: impl FnMut(T) -> U) -> Vec<U> {
    let mut result = Vec::with_capacity(input.len());
    let mut function = function;
    for element in input {
        result.push(function(element));
    }
    result
}
