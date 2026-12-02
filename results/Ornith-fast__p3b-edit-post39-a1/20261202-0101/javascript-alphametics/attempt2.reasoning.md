The tests expect `null` when there's no solution, but my code returns `undefined`. I need to change `return undefined` to `return null` in the appropriate places.

Let me look at the failing tests:
1. `A == B` should return `null` (unique value for each letter - A and B can't both be the same digit, so no solution)
2. `ACA + DD == BD` should return `null` (leading zero solution is invalid)

The issue is that my function returns `undefined` in several places but the tests expect `null`.

Let me change all `return undefined` to `return null`.

Let me review the code:
- `if (parts.length !== 2) return undefined;` → `return null`
- `if (addends.length < 1 || result.length < 1) return undefined;` → `return null`
- `if (letters.length > 10) return undefined;` → `return null`
- Inside backtrack: `return undefined` in multiple places
- `return backtrack(0, 0, 0);` — this returns whatever backtrack returns, which will now be null.

Let me update all of these.