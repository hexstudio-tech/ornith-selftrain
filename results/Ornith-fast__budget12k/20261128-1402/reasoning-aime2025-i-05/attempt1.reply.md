## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$, so I need **divisibility by 2** and **divisibility by 11**.

**Divisibility by 11:** For digits $d_1d_2\cdots d_8$, since $10 \equiv -1 \pmod{11}$:
$$\text{Value} \equiv (d_2+d_4+d_6+d_8) - (d_1+d_3+d_5+d_7) \pmod{11}$$

Let $S_{\text{odd}} = d_1+d_3+d_5+d_7$ and $S_{\text{even}} = d_2+d_4+d_6+d_8$. Since the digits sum to $36$:
$$S_{\text{even}} - S_{\text{odd}} = 36 - 2S_{\text{odd}} \equiv 0 \pmod{11}$$

This gives $2S_{\text{odd}} \equiv 36 \equiv 3 \pmod{11}$, so $S_{\text{odd}} \equiv 7 \pmod{11}$.

Since $S_{\text{odd}}$ ranges over $[10, 26]$, the only solution is $S_{\text{odd}} = 18$ (and $S_{\text{even}} = 18$).

## Finding the Digit Partitions

I need 4-element subsets of $\{1,\dots,8\}$ summing to $18$. Checking each:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\}$$
$$\{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 subsets**, and each complement also sums to 18. 

**Key observation:** Since a subset of 4 elements summing to 18 (even) must contain an even number of odd digits, and $\{2,4,6,8\}$ sums to 20, $\{1,3,5,7\}$ sums to 16 (neither works), **every valid subset has exactly 2 even and 2 odd digits.**

## Counting Valid Arrangements

I choose which subset occupies the odd positions (1,3,5,7) — **8 choices** — with the complement in even positions (2,4,6,8).

For each choice:
- **Odd positions:** arrange 4 digits freely: $4! = 24$ ways
- **Even positions:** the last digit $d_8$ must be even. The even-position set has exactly **2 even digits**, so:
  - choose $d_8$: $2$ ways  
  - arrange remaining 3 digits in positions 2,4,6: $3! = 6$ ways  
  - total: $2 \times 6 = 12$ ways

**Per assignment:** $24 \times 12 = 288$

**Total:**
$$N = 8 \times 288 = 2304$$

## Sanity Check

Without the even-last-digit rule: $8 \times 4! \times 4! = 4608$ numbers divisible by 11. Since each even-position set has 2 even digits out of 4, exactly half have an even last digit: $4608 \times \tfrac{1}{2} = 2304.$ ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279