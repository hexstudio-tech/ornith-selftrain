pub struct Engine<'a, T> {
    _todo: std::marker::PhantomData<&'a T>,
}

/// The result of a run that ended by itself.
pub struct Outcome<T> {
    pub state: T,
    pub fired: Vec<String>,
}

/// The result of a run that hit the limit.
pub struct LimitReached<T> {
    pub state: T,
    pub fired: Vec<String>,
}

// Add here the constructor and the methods `rule`, `merge`, `step` and `run`.
