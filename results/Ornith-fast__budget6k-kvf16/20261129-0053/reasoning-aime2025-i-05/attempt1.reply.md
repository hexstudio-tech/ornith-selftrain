## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$, so I need both:
- **Divisible by 2:** the last digit is even
- **Divisible by 11:** the alternating digit sum is divisible by 11

Let $A$ = sum of digits in odd positions (1, 3, 5, 7) and $B$ = sum of digits in even positions (2, 4, 6, 8). Since the digits $1$ through $8$ sum to $36$:
$$A + B = 36$$

The alternating sum is $A - B$, and I need:
$$A - B \equiv 0 \pmod{11}$$

Since $A - B = 2A - 36$ and $A$ ranges from $10$ to $26$, testing multiples of 11:
$$2A - 36 = 0 \implies A = 18$$

(Other values like $A = 29$ or $A = 7$ fall outside the range.) So **both groups must sum to 18.**

## Counting Valid Partitions

I need 4-element subsets of $\{1,\dots,8\}$ summing to 18. Checking systematically:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{2,3,5,8\}$$
$$\{1,4,6,7\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

This gives **8 subsets** (4 complementary pairs). Each determines a unique partition.

**Key observation:** Every such subset contains exactly **2 even digits**. Since the sum is even, the subset has an even number of even digits. It can't be 0 (odd digits $\{1,3,5,7\}$ sum to 16) or 4 (even digits $\{2,4,6,8\}$ sum to 20), so it must be 2.

## Counting Arrangements

For each partition into odd-position group $O$ and even-position group $E$:

- **Odd positions** (1, 3, 5, 7): arrange 4 digits in $4! = 24$ ways
- **Even positions** (2, 4, 6, 8): the last digit must be even. Choose an even digit for position 8 (2 ways), then arrange the rest ($3! = 6$ ways): $2 \times 6 = 12$ ways

Each partition gives:
$$24 \times 12 = 288 \text{ arrangements}$$

Therefore:
$$N = 8 \times 288 = 2304$$

**Verification:** Take $13247586$. Odd positions sum: $1+2+7+8 = 18$; even positions sum: $3+4+5+6 = 18$; last digit 6 is even. So it's divisible by 22. ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279