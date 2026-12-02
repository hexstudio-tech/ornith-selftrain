## Setting Up the Conditions

A number is divisible by $22 = 2 \times 11$, so I need divisibility by **2** and **11**.

**Divisibility by 11:** Let $S_{odd}$ = sum of digits in positions 1,3,5,7 and $S_{even}$ = sum of digits in positions 2,4,6,8. Since $S_{odd} + S_{even} = 36$, I need:
$$S_{odd} - S_{even} \equiv 0 \pmod{11}$$

Since $S_{odd} - S_{even} = 2S_{odd} - 36$ ranges over $[-16, 16]$, the only multiple of 11 achievable requires $2S_{odd} - 36 = 0$, giving $S_{odd} = 18$ (the cases $\pm 11$ give non-integer $S_{odd}$).

So **each group of four positions must sum to 18.**

**Divisibility by 2:** The last digit (position 8, an even position) must be even.

## Finding Valid Partitions

I need 4-subsets of $\{1,\dots,8\}$ summing to 18. Checking systematically:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\}$$
$$\{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 subsets**, forming **4 complementary partitions**:
$$\{1,2,7,8\}/\{3,4,5,6\},\quad \{1,3,6,8\}/\{2,4,5,7\}$$
$$\{1,4,5,8\}/\{2,3,6,7\},\quad \{1,4,6,7\}/\{2,3,5,8\}$$

**Key observation:** Each subset contains exactly **2 even digits** (from $\{2,4,6,8\}$) and 2 odd digits. (Checking: no 3-even or 3-odd subset can sum to 18.)

## Counting Arrangements

For each subset chosen as the **odd-group** (8 choices), the complement fills the **even positions**:

- **Odd positions** (1,3,5,7): arrange 4 digits freely → $4! = 24$ ways
- **Even positions** (2,4,6,8): position 8 must be even. With 2 even digits available:
  - Position 8: 2 choices (an even digit)
  - Remaining 3 even positions: $3! = 6$ ways
  - Total: $2 \times 6 = 12$ ways

Each subset gives $24 \times 12 = 288$ valid numbers.

$$N = 8 \times 288 = 2304$$

**Verification:** Each of the 4 partitions allows either group in odd positions: $4 \times 2 \times 24 \times 12 = 2304$ ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279