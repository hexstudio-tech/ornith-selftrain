## Setting Up the Problem

I need to count permutations of $1,2,3,4,5,6,7,8$ divisible by $22 = 2 \times 11$.

**Divisibility by 2:** The last digit must be even.

**Divisibility by 11:** With odd-position sum $O = d_1+d_3+d_5+d_7$ and even-position sum $E = d_2+d_4+d_6+d_8$, I need $O - E \equiv 0 \pmod{11}$.

## Solving the Divisibility-by-11 Condition

Since $O + E = 1+2+\cdots+8 = 36$, I have $O - E$ even. The range of $O-E$ is $[-16, 16]$, so possible multiples of 11 are $\{-11, 0, 11\}$. Only **$O - E = 0$** is even, forcing:
$$O = E = 18$$

## Finding 4-Subsets Summing to 18

Enumerating 4-element subsets of $\{1,\dots,8\}$ summing to 18:

| Subset | Complement | Evens in complement |
|--------|-----------|---------------------|
| $\{1,2,7,8\}$ | $\{3,4,5,6\}$ | 2 |
| $\{1,3,6,8\}$ | $\{2,4,5,7\}$ | 2 |
| $\{1,4,5,8\}$ | $\{2,3,6,7\}$ | 2 |
| $\{1,4,6,7\}$ | $\{2,3,5,8\}$ | 2 |
| $\{2,3,5,8\}$ | $\{1,4,6,7\}$ | 2 |
| $\{2,3,6,7\}$ | $\{1,4,5,8\}$ | 2 |
| $\{2,4,5,7\}$ | $\{1,3,6,8\}$ | 2 |
| $\{3,4,5,6\}$ | $\{1,2,7,8\}$ | 2 |

There are **8 subsets**, each containing exactly 2 even digits, so each complement also has exactly 2 even digits.

## Counting Arrangements

For each subset assigned to odd positions, with complement in even positions:

- **Odd positions** ($d_1,d_3,d_5,d_7$): $4! = 24$ arrangements
- **Even positions** with $d_8$ even: choose $d_8$ (2 even digits) $\times$ arrange remaining 3 ($3! = 6$) = $12$

$$\text{Permutations per subset} = 24 \times 12 = 288$$

$$N = 8 \times 288 = 2304$$

## Verification

Test number $13247586$ (subset $\{1,2,7,8\}$ odd, $\{3,4,5,6\}$ even, $d_8=6$):
- Ends in 6 ✓ (divisible by 2)
- Alternating sum: $1-3+2-4+7-5+8-6 = 0$ ✓ (divisible by 11)
- $13247586 \div 22 = 602163$ ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279