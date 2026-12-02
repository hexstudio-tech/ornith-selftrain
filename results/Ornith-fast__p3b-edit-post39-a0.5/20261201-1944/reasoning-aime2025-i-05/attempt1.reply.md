## Setting Up the Divisibility Conditions

Since $22 = 2 \times 11$, I need divisibility by **both 2 and 11**.

Let the number be $d_1d_2\cdots d_8$. The digits sum to $1+2+\cdots+8 = 36$.

Define:
- $S_{\text{odd}} = d_1 + d_3 + d_5 + d_7$  
- $S_{\text{even}} = d_2 + d_4 + d_6 + d_8$

**Divisibility by 11:** Need $S_{\text{odd}} - S_{\text{even}} \equiv 0 \pmod{11}$.

Since $S_{\text{odd}} + S_{\text{even}} = 36$, we get $S_{\text{odd}} - S_{\text{even}} = 2S_{\text{odd}} - 36$. This ranges from $-16$ to $16$, so it must equal $-11, 0,$ or $11$:
- $2S_{\text{odd}} - 36 = \pm 11$ gives non-integer $S_{\text{odd}}$
- $2S_{\text{odd}} - 36 = 0 \implies S_{\text{odd}} = S_{\text{even}} = 18$ ✓

**Divisibility by 2:** The last digit $d_8$ must be even.

## Finding Valid Partitions

I need 4-subsets of $\{1,\dots,8\}$ summing to 18. Listing them (each pairs with its complement):

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\}$$
$$\{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

**Key observation:** Each subset contains **exactly 2 even and 2 odd digits**. (Checking: $\{1,3,5,7\}$ sums to 16, not 18; $\{2,4,6,8\}$ sums to 20, not 18 — so no subset has 0, 1, 3, or 4 even digits.)

## Counting Arrangements

For each of the **8 subsets** assigned to odd positions (positions 1,3,5,7), the complement goes to even positions (positions 2,4,6,8):

- **Odd positions:** arrange 4 digits freely: $4! = 24$ ways
- **Even positions:** position 8 must be even. The even-position set has 2 even digits:
$$\underbrace{2}_{\text{choice for } d_8} \times \underbrace{3!}_{\text{arrange rest}} = 12 \text{ ways}$$

**Per assignment:** $24 \times 12 = 288$

**Total:**
$$N = 8 \times 288 = 2304$$

**Sanity check:** Divisibility by 11 alone gives $8 \times 24 \times 24 = 4608$; exactly half have an even last digit (since each even-position set has 2 of 4 evens), giving $4608/2 = 2304$. ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279