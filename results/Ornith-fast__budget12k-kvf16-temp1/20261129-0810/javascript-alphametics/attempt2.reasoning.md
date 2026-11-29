The tests expect the function to return `null` (not `undefined`) when there's no solution. Let me fix the return to return `null` instead of `undefined`.

Looking at the failing tests:
1. `A == B` - expects null (no solution since A and B must be different digits but A == B means they're equal)
2. `ACA + DD == BD` - expects null (leading zero issue)

Wait, let me think about the second test. `ACA + DD == BD`. Let me think if there's actually a solution.

Actually the test says it should be null, meaning no valid solution. Let me think... Actually my code should handle this correctly if I just return null. Let me check why my code returns undefined.

The issue is simply that when `solution` is null, I return `solution || undefined` which gives `undefined`. I need to return `null` instead.

Let me change `return solution || undefined;` to `return solution;` since `solution` is initialized to `null`.