/// What should the type of function be?
pub fn map<T, U, F>(input: Vec<T>, function: F) -> Vec<U>
where
    F: FnMut(T) -> U,
{
    let mut result: Vec<U> = Vec::with_capacity(input.len());
    for item in input {
        result.push(function(item));
    }
    result
}
