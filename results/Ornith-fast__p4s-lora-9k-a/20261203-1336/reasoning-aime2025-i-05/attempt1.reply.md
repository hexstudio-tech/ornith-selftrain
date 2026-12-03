## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$ if and only if it's divisible by **both 2 and 11**.

**Divisibility by 2:** The last digit must be even, so it's in $\{2,4,6,8\}$.

**Divisibility by 11:** Let $E$ = digits in even positions (from the right) and $O$ = digits in odd positions (from the right). Then:
$$S_E - S_O \equiv 0 \pmod{11}, \qquad S_E + S_O = 1+2+\cdots+8 = 36$$

Since $S_E - S_O = 2S_E - 36$, I need $2S_E \equiv 36 \equiv 3 \pmod{11}$. Multiplying by $6$ (inverse of 2):
$$S_E \equiv 18 \equiv 7 \pmod{11}$$

The sum of 4 distinct digits ranges from $10$ to $26$, so $S_E = 18$ (giving $S_O = 18$).

## Counting Partitions

I need 4-element subsets of $\{1,\dots,8\}$ summing to $18$. Enumerating:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\},\ \{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

These form **4 complementary pairs** (partitions). 

**Key observation:** Each subset summing to 18 contains *exactly 2 even digits*. (Since the odd digits sum to 16 and even digits to 20, a 4-subset summing to 18 must have 2 even and 2 odd digits.)

## Counting Valid Arrangements

For each partition $\{X, Y\}$, I assign one set to even positions $E$ (which contains the last digit) and the other to odd positions $O$:

- **Assign $E = X$:** choose an even last digit ($e_X$ ways), arrange remaining 3 in $3!$ ways, arrange $Y$ in $4!$ ways: $\quad e_X \cdot 3! \cdot 4! = 144\,e_X$
- **Assign $E = Y$:** similarly $\quad 144\,e_Y$

Total per partition:
$$144(e_X + e_Y) = 144 \times 4 = 576$$

since $e_X + e_Y = 4$ (all four even digits are used).

## Final Count

$$N = 4 \text{ partitions} \times 576 = 2304$$

**Verification:** Total divisible by 11 is $8 \times 4! \times 4! = 4608$. Since each valid set has exactly 2 even digits out of 4, exactly half have an even last digit: $4608/2 = 2304$. ✓

## Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279