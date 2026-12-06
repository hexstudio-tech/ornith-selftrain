The error is clear: I move `round` into `rounds.push(round)` and then try to borrow it again in the loop. I need to reorder so I iterate over `round` before pushing it, or push after the loop.

Let me fix by reordering: iterate first, then push.