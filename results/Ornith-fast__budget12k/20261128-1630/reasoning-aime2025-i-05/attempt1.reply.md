## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$, so I need divisibility by both **2** and **11**.

**Divisibility by 2:** The last digit (position 8) must be even, so it's in $\{2,4,6,8\}$.

**Divisibility by 11:** For digits $d_1d_2\cdots d_8$, I need $S_{\text{odd}} - S_{\text{even}} \equiv 0 \pmod{11}$, where:
$$S_{\text{odd}} = d_1+d_3+d_5+d_7, \quad S_{\text{even}} = d_2+d_4+d_6+d_8$$

Since the digits $1$–$8$ sum to $36$:
$$S_{\text{odd}} + S_{\text{even}} = 36$$

The difference $S_{\text{odd}} - S_{\text{even}}$ ranges from $-16$ to $16$, so it must be $0$ or $\pm 11$. Testing:
- $S_{\text{odd}} - S_{\text{even}} = 0 \Rightarrow S_{\text{odd}} = 18$ ✓
- $S_{\text{odd}} - S_{\text{even}} = \pm 11 \Rightarrow S_{\text{odd}} = 12.5$ or $23.5$ ✗ (not integers)

**So I need $S_{\text{odd}} = S_{\text{even}} = 18$.**

## Finding Valid Digit Partitions

I need 4-subsets of $\{1,\dots,8\}$ summing to $18$:

| Subset | Sum |
|--------|-----|
| $\{1,2,7,8\}$ | 18 |
| $\{1,3,6,8\}$ | 18 |
| $\{1,4,5,8\}$ | 18 |
| $\{2,3,5,8\}$ | 18 |
| $\{1,4,6,7\}$ | 18 |
| $\{2,3,6,7\}$ | 18 |
| $\{2,4,5,7\}$ | 18 |
| $\{3,4,5,6\}$ | 18 |

That's **8 subsets** (each pairs with its complement).

**Key observation:** Each subset sums to $18$ (even) with 4 elements, so it has an even number of odd digits — either $0, 2,$ or $4$. Since $\{2,4,6,8\}$ sums to $20 \neq 18$, no subset is all-even. Thus **each subset contains exactly 2 even digits.**

## Counting Valid Permutations

For each of the 8 choices of the odd-position set, the complement fills the even positions. Counting arrangements with an even last digit:

- **Odd positions** $(1,3,5,7)$: arrange 4 digits in $4! = 24$ ways
- **Even positions** $(2,4,6,8)$: position 8 must be even (2 choices), remaining 3 positions in $3! = 6$ ways, giving $2 \times 6 = 12$ ways

$$\text{Per subset} = 24 \times 12 = 288$$

$$N = 8 \times 288 = 2304$$

**Verification:** Total permutations divisible by 11 = $8 \times 4! \times 4! = 4608$. Since each even-set has exactly 2 even and 2 odd digits, exactly half have an even last digit: $4608 / 2 = 2304$ ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279