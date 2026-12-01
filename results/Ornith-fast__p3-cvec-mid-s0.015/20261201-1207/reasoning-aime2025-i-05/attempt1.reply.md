## Setting Up the Divisibility Conditions

A number is divisible by $22$ if and only if it is divisible by both $2$ and $11$.

**Divisibility by 2:** The last digit $d_8$ must be even.

**Divisibility by 11:** The alternating sum must be divisible by 11:
$$(d_1 + d_3 + d_5 + d_7) - (d_2 + d_4 + d_6 + d_8) = O - E \equiv 0 \pmod{11}$$

where $O$ = sum of odd-position digits, $E$ = sum of even-position digits.

Since $O + E = 1+2+\cdots+8 = 36$, I have $O - E = 2O - 36$. The range of $O$ (four distinct digits) is $[10, 26]$, so $O - E \in [-16, 16]$.

The multiples of 11 in this range are $-11, 0, 11$:
- $O - E = 0 \Rightarrow O = 18$ ✓
- $O - E = \pm 11 \Rightarrow 2O = 36 \pm 11$ (not integers) ✗

**So we need $O = E = 18$.**

## Finding Valid Partitions

I need all 4-element subsets of $\{1,\dots,8\}$ summing to 18:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\},$$
$$\{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 subsets** (each pairs with its complement).

**Key observation — each subset has exactly 2 even digits:** Checking the parity, the possible even-counts $j$ must satisfy $j=2$:
- $j=4$: only $\{2,4,6,8\}$ sums to $20 \neq 18$
- $j=0$: odds sum to $16 \neq 18$  
- $j=3$: even-triples are $12,14,16,18$; adding one odd never gives $18$
- $j=1$: odd-triples are $9,11,13,15$; adding one even never gives $18$

So **every** valid subset contains exactly 2 evens and 2 odds.

## Counting Arrangements

For each of the 8 choices of odd-position set (complement = even-position set):

- Arrange the 4 odd-position digits: $4! = 24$ ways
- Arrange the even-position digits with $d_8$ even: choose an even digit for position 8 ($2$ ways), arrange the remaining 3 in positions $2,4,6$ ($3! = 6$ ways): $2 \times 6 = 12$ ways

$$\text{Per partition choice} = 24 \times 12 = 288$$

$$N = 8 \times 288 = 2304$$

**Verification (symmetry check):** Total arrangements with $O=E=18$ is $8 \cdot 24 \cdot 24 = 4608$. Since each even-position digit appears in position 8 equally often, exactly half have $d_8$ even:
$$4608 \times \tfrac{1}{2} = 2304 ✓$$

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279