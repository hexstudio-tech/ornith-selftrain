# Task plan

Some tasks need others to be done first. Implement two functions over the same input: `tasks`, a list of names (a name
listed twice counts once), and `needs`, a list of pairs `(a, b)` meaning "`a` needs `b`" (a pair listed twice counts once).

- `plan(tasks, needs) -> Result<Vec<String>, PlanError>`: every task once, each one after all the tasks it needs. When
  more tasks could come next, the one with the smallest name (in byte order) comes first.
- `batches(tasks, needs) -> Result<Vec<Vec<String>>, PlanError>`: the tasks grouped in rounds. The first round has every
  task that needs nothing; each next round has every task whose needs are all in earlier rounds. Each round is sorted.

Errors, checked in this order:

1. `PlanError::UnknownTask(name)`: a name used in `needs` is not in `tasks`. The pairs are checked in order, the first
   name of a pair before the second;
2. `PlanError::Cycle(names)`: some tasks can never be done, because they need each other (a task that needs itself
   included) or need such tasks. `names` lists all of them, sorted.

`PlanError` is a standard error, comparable with `==`, printing as `unknown task: deploy` or `cycle among: a, b, c`.
