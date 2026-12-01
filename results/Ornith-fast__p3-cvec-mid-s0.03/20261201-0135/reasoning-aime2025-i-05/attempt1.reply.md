## Setting Up the Conditions

A number is divisible by $22$ iff it's divisible by both $2$ and $11$.

**Divisibility by 11:** Let $A$ = sum of digits in odd positions (1,3,5,7) and $B$ = sum in even positions (2,4,6,8). Since $A+B = 1+2+\cdots+8 = 36$ and we need $A - B \equiv 0 \pmod{11}$:

$$2A = 36 + (A-B) \implies A = 18 \text{ (only valid solution)}$$

So **both position-groups must sum to 18**.

**Divisibility by 2:** The last digit (position 8, an even position) must be even.

## Finding the Splits

I need all 4-subsets of $\{1,\dots,8\}$ summing to 18:

| Subset | Complement |
|--------|-----------|
| $\{1,2,7,8\}$ | $\{3,4,5,6\}$ |
| $\{1,3,6,8\}$ | $\{2,4,5,7\}$ |
| $\{1,4,5,8\}$ | $\{2,3,6,7\}$ |
| $\{1,4,6,7\}$ | $\{2,3,5,8\}$ |

That's **8 assignments** (each subset can be the odd-position set).

## Counting Arrangements

For each assignment (odd set $A$, even set $B$):

- **Odd positions:** arrange $A$ in $4! = 24$ ways
- **Even positions:** position 8 must be even. Since the even digits $\{2,4,6,8\}$ split **2 and 2** across both groups, $B$ contains exactly 2 even digits:
$$\underbrace{2}_{\text{pos 8}} \times \underbrace{3!}_{\text{rest}} = 12 \text{ ways}$$

**Verification that each split has exactly 2 evens in $B$:**
- $\{3,4,5,6\}$: evens $4,6$ ✓
- $\{2,4,5,7\}$: evens $2,4$ ✓  
- $\{2,3,6,7\}$: evens $2,6$ ✓
- $\{2,3,5,8\}$: evens $2,8$ ✓

Each split gives $24 \times 12 = 288$ integers.

## Total

$$N = 8 \times 288 = 2304$$

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279