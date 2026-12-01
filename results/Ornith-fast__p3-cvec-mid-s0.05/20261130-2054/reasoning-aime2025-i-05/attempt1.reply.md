## Setting Up the Problem

A number is divisible by 22 if and only if it's divisible by **2** and **11**.

Let the digits be $d_1 d_2 d_3 d_4 d_5 d_6 d_7 d_8$.

**Divisibility by 2:** The last digit $d_8$ must be even.

**Divisibility by 11:** The alternating sum must be divisible by 11:
$$(d_1+d_3+d_5+d_7) - (d_2+d_4+d_6+d_8)$$

## Finding the Digit Partition

Let $S_{\text{odd}}$ = sum of odd positions, $S_{\text{even}}$ = sum of even positions. Since all digits sum to 36:
$$S_{\text{odd}} + S_{\text{even}} = 36$$

We need $S_{\text{odd}} - S_{\text{even}} \equiv 0 \pmod{11}$:
$$2S_{\text{odd}} - 36 \equiv 0 \pmod{11}$$

Since $36 \equiv 3$ and $2^{-1} \equiv 6 \pmod{11}$:
$$S_{\text{odd}} \equiv 6 \cdot 3 = 18 \equiv 7 \pmod{11}$$

With $10 \le S_{\text{odd}} \le 26$, the only solution is $S_{\text{odd}} = S_{\text{even}} = 18$.

## Listing All 4-Subsets Summing to 18

| Subset | Complement |
|--------|-----------|
| {1,2,7,8} | {3,4,5,6} |
| {1,3,6,8} | {2,4,5,7} |
| {1,4,5,8} | {2,3,6,7} |
| {2,3,5,8} | {1,4,6,7} |

This gives **4 complementary pairs**, hence **8 partitions**.

## Counting Arrangements

For each partition, place $O$ in odd positions and $E$ in even positions, with $d_8$ even:
$$\text{Count} = (\text{even digits in } E) \times 3! \times 4!$$

Checking each partition (each $E$ has exactly **2** even digits):

| Partition | $E$ | Even in $E$ | Count |
|-----------|-----|-------------|-------|
| {1,2,7,8}\{3,4,5,6} | {3,4,5,6} | 4,6 | $2\cdot6\cdot24 = 288$ |
| {3,4,5,6}\{1,2,7,8} | {1,2,7,8} | 2,8 | 288 |
| {1,3,6,8}\{2,4,5,7} | {2,4,5,7} | 2,4 | 288 |
| {2,4,5,7}\{1,3,6,8} | {1,3,6,8} | 6,8 | 288 |
| {1,4,5,8}\{2,3,6,7} | {2,3,6,7} | 2,6 | 288 |
| {2,3,6,7}\{1,4,5,8} | {1,4,5,8} | 4,8 | 288 |
| {2,3,5,8}\{1,4,6,7} | {1,4,6,7} | 4,6 | 288 |
| {1,4,6,7}\{2,3,5,8} | {2,3,5,8} | 2,8 | 288 |

$$N = 8 \times 288 = 2304$$

**Verification:** $13257486 = 22 \times 602613$ ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279