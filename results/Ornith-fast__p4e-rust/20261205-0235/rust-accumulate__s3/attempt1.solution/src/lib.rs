/// Accumulate: applies `function` to each element of `input` and returns a
/// new collection containing the results, preserving order.
///
/// We deliberately avoid the standard library's `.map()`/`.collect()`
/// combinators and build the output with a basic loop instead.
pub fn map<T, U>(input: Vec<T>, function: impl Fn(T) -> U) -> Vec<U> {
    let mut result = Vec::with_capacity(input.len());
    for element in input {
        result.push(function(element));
    }
    result
}
