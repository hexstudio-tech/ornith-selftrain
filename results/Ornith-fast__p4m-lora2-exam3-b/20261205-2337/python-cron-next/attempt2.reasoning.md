The error is clear: when there's no `/`, `step` is never defined, but I use it in `range(start, end + 1, step)`. I need to set a default `step = 1` in the else branch.

Let me fix that.