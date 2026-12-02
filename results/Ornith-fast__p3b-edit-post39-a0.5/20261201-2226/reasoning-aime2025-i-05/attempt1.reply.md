## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$ if and only if it is divisible by **both 2 and 11**.

**Divisibility by 2:** The last digit must be even, so $d_8 \in \{2,4,6,8\}$.

**Divisibility by 11:** With $S_{\text{odd}} = d_1+d_3+d_5+d_7$ and $S_{\text{even}} = d_2+d_4+d_6+d_8$:
$$S_{\text{odd}} - S_{\text{even}} \equiv 0 \pmod{11}$$

Since $S_{\text{odd}} + S_{\text{even}} = 1+2+\cdots+8 = 36$, we need $S_{\text{odd}} - S_{\text{even}} = 11k$. Then $S_{\text{odd}} = \frac{36+11k}{2}$, requiring $k$ even:
- $k=0$: $S_{\text{odd}} = S_{\text{even}} = 18$ ✓
- $k=\pm 2$: gives sums $29$ or $7$, but 4 distinct digits can't sum to $7$ (min is $10$).

So **both position-groups must sum to 18**.

## Finding the Valid Partitions

I need 4-element subsets of $\{1,\dots,8\}$ summing to 18:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\},$$
$$\{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

**Key observation:** Each subset has *exactly 2 even digits*. (Checking: 3 evens+1 odd needs an odd sum $=18-\text{odd}$, but 3 evens sum to an even number — impossible; similar for other counts.)

## Counting Valid Arrangements

Let $E$ be the set of digits in even positions (positions 2, 4, 6, 8). There are **8 choices** for $E$ (each summing to 18). For each:

- **Position 8:** choose an even digit from $E$ → **2 ways**
- **Positions 2, 4, 6:** arrange the other 3 digits of $E$ → $3! = 6$ ways  
- **Positions 1, 3, 5, 7:** arrange the 4 digits of the complement → $4! = 24$ ways

$$N = 8 \times \underbrace{(2 \times 3! \times 4!)}_{288} = 8 \times 288 = 2304$$

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279