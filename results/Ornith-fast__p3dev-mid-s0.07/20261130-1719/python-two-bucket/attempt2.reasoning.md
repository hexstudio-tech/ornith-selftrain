The issue is clear: I'm over-counting by 1. The problem is that I'm treating the initial `(0,0)` state as "0 moves" and then checking each generated state as `moves + 1`. But the actual first action (filling the starting bucket) should be counted as action 1.

The fix: make the initial fill the first action (moves=1), and check states as they're generated.

The key change: 
- Start with the filled state directly (moves = 1).
- Check the initial state for goal before BFS.
- In BFS, check each new state immediately as `moves + 1`.