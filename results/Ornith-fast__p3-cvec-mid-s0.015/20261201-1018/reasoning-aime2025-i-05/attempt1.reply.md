## Setting Up the Divisibility Conditions

A number is divisible by $22$ if and only if it is divisible by both $2$ and $11$.

**Divisibility by 2:** The last digit must be even (from $\{2,4,6,8\}$).

**Divisibility by 11:** Let $O$ = sum of digits in odd positions (from the right: positions 1,3,5,7) and $E$ = sum in even positions (positions 2,4,6,8). Then $O - E \equiv 0 \pmod{11}$.

Since the digits $1$–$8$ sum to $36$:
$$O + E = 36, \qquad O - E \equiv 0 \pmod{11}$$

**Finding valid $(O,E)$:** Since $O+E=36$ is even, $O-E$ must be **even**. The only multiple of $11$ that is even (and achievable, since $10 \le O,E \le 26$) is $0$:
$$O = E = 18$$

(The cases $O-E = \pm 11$ give $O = 23.5$, impossible.)

## Counting the Partitions

I need the 4-digit sets (odd positions) summing to $18$. Checking by largest element:

- **Largest = 8:** $\{8,1,2,7\},\ \{8,1,3,6\},\ \{8,1,4,5\},\ \{8,2,3,5\}$
- **Largest = 7:** $\{7,1,4,6\},\ \{7,2,3,6\},\ \{7,2,4,5\}$
- **Largest = 6:** $\{6,3,4,5\}$

That's **8 subsets** (forming 4 complementary pairs).

**Key observation:** For a sum of $18$ (even), the number of odd digits must be even, so each set has $m \in \{0,2,4\}$ even digits. Checking:
- $m=4$: $\{2,4,6,8\}$ sums to $20 \neq 18$ ✗
- $m=0$: $\{1,3,5,7\}$ sums to $16 \neq 18$ ✗

So **every** valid set has exactly $m = 2$ even digits.

## Counting Arrangements

For each partition (odd set $S$ with 2 evens, even set $T$):

- **Last digit** (position 1, must be even): choose from the $2$ even digits in $S$ → $2$ ways
- **Positions 3,5,7** (remaining digits of $S$): $3! = 6$ ways  
- **Positions 2,4,6,8** (digits of $T$): $4! = 24$ ways

Each partition gives:
$$2 \times 6 \times 24 = 288 \text{ numbers}$$

**Total:**
$$N = 8 \times 288 = 2304$$

**Verification:** Total divisible by 11 is $8 \times 4! \times 4! = 4608$; exactly half have an even last digit (since each odd-set has 2 of 4 evens), giving $2304$. ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279