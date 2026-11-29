## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$, so it must satisfy both:
- **Divisibility by 2:** the last digit is even
- **Divisibility by 11:** alternating digit sum is divisible by 11

**Divisibility by 11:** Let $A$ = sum of odd-position digits ($d_1,d_3,d_5,d_7$) and $B$ = sum of even-position digits ($d_2,d_4,d_6,d_8$). Since the total is $1+2+\cdots+8 = 36$:
$$A + B = 36, \qquad A - B \equiv 0 \pmod{11}$$

Testing multiples of 11: $A-B \in \{-22,-11,0,11,22\}$ gives $A = 7, 12.5, 18, 23.5, 29$. Only **$A = 18$** is achievable (with $B = 18$).

## Finding Valid Digit Splits

I need 4-subsets of $\{1,\dots,8\}$ summing to 18. Listing them:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\}$$
$$\{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 subsets** (forming 4 complementary pairs).

**Key observation:** Each subset contains exactly **2 even and 2 odd** digits. (E.g., $\{2,3,5,8\}$ has evens $\{2,8\}$.)

## Counting the Arrangements

For each choice of odd-position set $O$ (8 ways):
- **Arrange $O$ in odd positions:** $4! = 24$ ways
- **The complement $E$ fills even positions**, with $d_8$ even. Since $E$ has exactly 2 even digits:
$$\underbrace{2}_{d_8 \text{ choice}} \times \underbrace{3!}_{\text{rest}} = 12 \text{ ways}$$

Total:
$$N = 8 \times 24 \times 12 = 2304$$

**Verification (symmetry check):** Total arrangements with $A=18$ is $8 \times 4! \times 4! = 4608$. Since each even-set has exactly 2 even out of 4 digits, exactly half have an even last digit: $4608 \times \tfrac12 = 2304$. ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279