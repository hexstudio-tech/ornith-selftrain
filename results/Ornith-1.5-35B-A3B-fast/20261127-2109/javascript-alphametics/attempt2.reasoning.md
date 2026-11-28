The tests expect `null` when there's no solution, but my code returns `undefined`. Let me fix that by returning `null` instead of `undefined`.

Let me look at the failing tests:
1. `solution must have unique value for each letter`: puzzle `'A == B'`, expects `null`. With `A == B`, the letters are A and B. Wait, A == B means A and B should be equal but they must be unique... Actually the parsing: words = ['A', 'B'], operands = ['A'], result = 'B'. The letters are A, B. Leading letters are A and B. So A can't be 0, B can't be 0. We need A = B but they must be different. So no solution. Should return null.

Wait, but my code doesn't enforce that letters must be different in the assignment... Actually it does via the `used` array. Each letter gets a unique digit. So A and B get different digits, and A !== B always, so sum (A) !== result (B). Returns undefined. Need null.

2. `leading zero solution is invalid`: puzzle `'ACA + DD == BD'`, expects null. Leading letters: A, D, B. None can be 0.

So the only fix needed is returning `null` instead of `undefined`.

Let me update the code.