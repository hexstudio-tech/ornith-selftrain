use std::fmt;

struct Rule<'a, T> {
    name: String,
    priority: i32,
    when: Box<dyn Fn(&T) -> bool + 'a>,
    then: Box<dyn Fn(T) -> T + 'a>,
}

pub struct Engine<'a, T> {
    rules: Vec<Rule<'a, T>>,
}

/// The result of a run that ended by itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome<T> {
    pub state: T,
    pub fired: Vec<String>,
}

/// The result of a run that hit the limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LimitReached<T> {
    pub state: T,
    pub fired: Vec<String>,
}

impl<T> fmt::Display for LimitReached<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "stopped after {} rules", self.fired.len())
    }
}

impl<'a, T> Engine<'a, T> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Engine { rules: Vec::new() }
    }

    pub fn rule<P, A>(mut self, name: &str, priority: i32, when: P, then: A) -> Self
    where
        P: Fn(&T) -> bool + 'a,
        A: Fn(T) -> T + 'a,
    {
        self.rules.push(Rule { name: name.to_string(), priority, when: Box::new(when), then: Box::new(then) });
        self
    }

    pub fn merge(mut self, other: Self) -> Self {
        self.rules.extend(other.rules);
        self
    }

    fn choose(&self, state: &T) -> Option<&Rule<'a, T>> {
        let mut best: Option<&Rule<'a, T>> = None;
        for rule in &self.rules {
            if best.map_or(true, |b| rule.priority > b.priority) && (rule.when)(state) {
                best = Some(rule);
            }
        }
        best
    }

    pub fn step(&self, state: T) -> (T, Option<String>) {
        match self.choose(&state) {
            Some(rule) => ((rule.then)(state), Some(rule.name.clone())),
            None => (state, None),
        }
    }

    pub fn run(&self, mut state: T, limit: usize) -> Result<Outcome<T>, LimitReached<T>> {
        let mut fired = Vec::new();
        while let Some(rule) = self.choose(&state) {
            if fired.len() == limit {
                return Err(LimitReached { state, fired });
            }
            state = (rule.then)(state);
            fired.push(rule.name.clone());
        }
        Ok(Outcome { state, fired })
    }
}
