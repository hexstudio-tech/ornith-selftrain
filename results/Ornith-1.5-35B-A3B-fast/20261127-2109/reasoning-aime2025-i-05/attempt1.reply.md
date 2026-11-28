## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$ if and only if it's divisible by **both 2 and 11**.

**Divisibility by 2:** The last digit must be even, so it's in $\{2,4,6,8\}$.

**Divisibility by 11:** Let $S_{\text{odd}}$ = sum of digits in positions 1,3,5,7 and $S_{\text{even}}$ = sum of digits in positions 2,4,6,8. We need:
$$S_{\text{odd}} - S_{\text{even}} \equiv 0 \pmod{11}$$

Since $S_{\text{odd}} + S_{\text{even}} = 1+2+\cdots+8 = 36$, we have $S_{\text{odd}} - S_{\text{even}} = 2S_{\text{odd}} - 36$.

**Finding $S_{\text{odd}}$:** Since $S_{\text{odd}}$ ranges from $10$ to $26$, the value $2S_{\text{odd}}-36$ ranges from $-16$ to $16$. The only multiple of 11 giving an integer solution is:
$$2S_{\text{odd}} - 36 = 0 \implies S_{\text{odd}} = 18$$

## Counting Valid Digit Sets

I need all 4-subsets of $\{1,\dots,8\}$ summing to 18:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\},\ \{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

**Key observation:** Since 18 is even and 18 = (sum of 4 digits), each set has an **even number of odd digits**. Checking: no set is all-even (sum $=20$) or all-odd (sum $=16$), so **each set has exactly 2 evens and 2 odds.** Therefore each complement also has exactly 2 evens.

## Counting Arrangements

For each of the **8 choices** of odd-position set $S$:

- **Odd positions** (1,3,5,7): arrange the 4 digits → $4! = 24$ ways
- **Even positions** (2,4,6,8): the complement has 2 even digits. Position 8 must be even:
  - Position 8: $2$ choices (an even digit)
  - Positions 2,4,6: arrange remaining 3 digits → $3! = 6$ ways
  - Total: $2 \times 6 = 12$ ways

**Verification via symmetry:** Total permutations divisible by 11 $= 8 \times 24 \times 24 = 4608$. Since each even-position set has exactly 2 evens out of 4 digits, exactly half have an even last digit: $4608 \times \tfrac{1}{2} = 2304$. ✓

## Final Computation

$$N = 8 \times 24 \times 12 = 2304$$

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279