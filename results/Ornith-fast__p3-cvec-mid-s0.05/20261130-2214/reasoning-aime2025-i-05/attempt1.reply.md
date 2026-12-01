## Setting Up the Divisibility Conditions

For divisibility by 22, I need divisibility by **2** and **11**.

**Divisibility by 2:** The last digit (position 8) must be even.

**Divisibility by 11:** With positions 1–8, let $S_{odd}$ = sum of digits in positions 1,3,5,7 and $S_{even}$ = sum in positions 2,4,6,8. I need:
$$S_{odd} - S_{even} \equiv 0 \pmod{11}$$

Since $S_{odd} + S_{even} = 1+2+\cdots+8 = 36$:
$$2S_{odd} - 36 \equiv 0 \pmod{11} \implies 2S_{odd} \equiv 3 \pmod{11}$$

The inverse of 2 mod 11 is 6, so $S_{odd} \equiv 18 \equiv 7 \pmod{11}$.

Since $10 \le S_{odd} \le 26$, the only valid value is $S_{odd} = S_{even} = 18$.

## Finding Partitions

I list all 4-element subsets of $\{1,\dots,8\}$ summing to 18:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\}$$
$$\{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 partitions** (each with complement $E$).

## Counting Arrangements

For each partition, place the odd-set into odd positions and even-set into even positions, with **position 8 even**.

Checking each partition's even-set $E$ (even digits are 2,4,6,8):

| $O$ | $E$ | evens in $E$ |
|-----|-----|--------------|
| {1,2,7,8} | {3,4,5,6} | 4,6 (2) |
| {1,3,6,8} | {2,4,5,7} | 2,4 (2) |
| {1,4,5,8} | {2,3,6,7} | 2,6 (2) |
| {1,4,6,7} | {2,3,5,8} | 2,8 (2) |
| {2,3,5,8} | {1,4,6,7} | 4,6 (2) |
| {2,3,6,7} | {1,4,5,8} | 4,8 (2) |
| {2,4,5,7} | {1,3,6,8} | 6,8 (2) |
| {3,4,5,6} | {1,2,7,8} | 2,8 (2) |

**Every partition has exactly 2 even digits in $E$.**

For each partition:
- Odd positions: $4! = 24$ ways
- Even positions (position 8 even): $2 \times 3! = 12$ ways

$$N = 8 \times 24 \times 12 = 8 \times 288 = 2304$$

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279