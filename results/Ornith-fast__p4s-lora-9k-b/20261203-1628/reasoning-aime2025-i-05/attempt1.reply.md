## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$ if and only if it is divisible by **both 2 and 11**.

**Divisibility by 2:** The last digit (position 8) must be even.

**Divisibility by 11:** With digits $d_1d_2\cdots d_8$, I need
$$(d_1+d_3+d_5+d_7) - (d_2+d_4+d_6+d_8) \equiv 0 \pmod{11}.$$

Let $O$ = sum of odd-position digits, $E$ = sum of even-position digits. Since $O + E = 1+2+\cdots+8 = 36$:
$$O - E = 2O - 36 \equiv 0 \pmod{11} \implies 2O \equiv 36 \equiv 3 \pmod{11}.$$
Multiplying by $6$ (inverse of 2 mod 11): $O \equiv 18 \equiv 7 \pmod{11}$.

Since $O$ ranges over $[10, 26]$ (sum of 4 distinct digits), the only valid value is $O = 18$.

## Counting the Digit Partitions

I need 4-subsets of $\{1,\dots,8\}$ summing to 18. Enumerating:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\},\ \{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 subsets**. Each has exactly **2 even digits** (since an even total of 18 forces an even number of odd digits, and $\{2,4,6,8\}$ sums to 20, $\{1,3,5,7\}$ sums to 16, so 0 or 4 odd digits are impossible).

## Counting Valid Arrangements

**Choose the odd-position set** $O$: 8 choices (the even-position set $E$ is then determined).

For each choice, arrange the digits:
- **Odd positions** (1,3,5,7): $4! = 24$ ways
- **Even positions** (2,4,6,8) with position 8 even: position 8 has **2 choices** (an even digit from $E$), then positions 2,4,6 get the remaining 3 digits in $3! = 6$ ways → $2 \times 6 = 12$ ways

**Total per partition:** $24 \times 12 = 288$

$$N = 8 \times 288 = 2304$$

**Verification:** Total permutations with $O=18$ is $8 \times 4! \times 4! = 4608$. Since $E$ always contains exactly 2 even digits out of 4, exactly half place an even digit in position 8: $4608 \times \tfrac{1}{2} = 2304$. ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279