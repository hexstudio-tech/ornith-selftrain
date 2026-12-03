# Rule engine

Implement `Engine<'a, T>`, which rewrites a state of any type `T` with a list of rules. `T` has no trait bounds: it may
not be `Clone`, `Copy`, `Debug` or `'static`.

- `Engine::new()` has no rules.
- `.rule(name, priority, when, then)` adds a rule and returns the engine, so calls can be chained. `when` is a
  `Fn(&T) -> bool`, `then` is a `Fn(T) -> T`. Both may borrow local variables that live at least as long as `'a`.
- `.merge(other)` adds all the rules of another engine after its own, and returns the engine.
- `.step(state)` fires **one** rule: among the rules whose `when` is true, the one with the highest priority; with equal
  priorities, the one added first. It returns the new state and `Some(name)`, or the same state and `None` if no rule
  applies.
- `.run(state, limit)` repeats the step until no rule applies, and returns `Ok(Outcome)` with the final state and the
  names of the rules fired, in order. If `limit` rules have been fired and another one still applies, it returns
  `Err(LimitReached)` with the state and the names so far. The same engine can be run many times.

`Outcome` and `LimitReached` must be comparable with `==` and printable with `{:?}` when `T` is.
`LimitReached` also prints with `{}` for **every** `T`, as `stopped after N rules`, where N is the number of rules fired.
