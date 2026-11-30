## Setting Up the Problem

I need to find positive integers $n < 1000$ where the remainders $r_2, r_3, r_4, r_5, r_6$ (from dividing by 2, 3, 4, 5, 6) are all distinct.

**Key constraints** (since 2, 3 divide 4, 6):
- $r_2 = r_4 \bmod 2 = r_6 \bmod 2$ (all share parity of $n$)
- $r_3 = r_6 \bmod 3$

Since the pattern repeats every $\text{lcm}(2,3,4,5,6) = 60$, I'll find all solutions modulo 60.

## Case 1: $n$ even ($r_2 = 0$)

- $r_4$ is even and $\neq 0$, so $r_4 = 2$
- $r_6$ is even, $\neq 0, 2$, so $r_6 = 4$  
- $r_3 \in \{0,1,2\}$, must avoid $\{0,2,4\}$, so $r_3 = 1$ ✓ (checks: $4 \bmod 3 = 1$ ✓)
- $r_5 \in \{0,1,2,3,4\}$, must avoid $\{0,1,2,4\}$, so $r_5 = 3$

This forces $(r_2,r_3,r_4,r_5,r_6) = (0,1,2,3,4)$. Solving via CRT:
$$n \equiv 2 \pmod 4,\quad n \equiv 4 \pmod 6,\quad n \equiv 3 \pmod 5 \implies n \equiv 58 \pmod{60}$$

**Check** $n = 58$: remainders $0,1,2,3,4$ ✓

## Case 2: $n$ odd ($r_2 = 1$)

- $r_4$ is odd and $\neq 1$, so $r_4 = 3$
- $r_6$ is odd, $\neq 1, 3$, so $r_6 = 5$
- $r_3 \in \{0,1,2\}$, must avoid $\{1,3,5\}$, giving $r_3 \in \{0,2\}$
- Constraint $r_3 = 5 \bmod 3 = 2$, so $r_3 = 2$
- $r_5 \in \{0,1,2,3,4\}$, must avoid $\{1,2,3,5\}$, so $r_5 \in \{0, 4\}$

**Subcase $r_5 = 0$:** Solving $n \equiv 3 \pmod 4$, $n \equiv 5 \pmod 6$, $n \equiv 0 \pmod 5$:
$$n \equiv 35 \pmod{60}$$
*Check* $n=35$: remainders $1,2,3,0,5$ ✓

**Subcase $r_5 = 4$:** Solving with $n \equiv 4 \pmod 5$:
$$n \equiv 59 \pmod{60}$$
*Check* $n=59$: remainders $1,2,3,4,5$ ✓

## Counting Solutions Below 1000

There are exactly **3 solutions per period of 60**: residues $35, 58, 59$.

**Residue 35:** values $35, 95, \ldots, 995$
$$\frac{995 - 35}{60} + 1 = 17 \text{ values}$$

**Residue 58:** values $58, 118, \ldots, 958$
$$\frac{958 - 58}{60} + 1 = 16 \text{ values}$$

**Residue 59:** values $59, 119, \ldots, 959$
$$\frac{959 - 59}{60} + 1 = 16 \text{ values}$$

**Total:** $17 + 16 + 16 = 49$

**Verification:** In $0$ to $959$ (16 full periods): $16 \times 3 = 48$ solutions. In $960$ to $999$ (residues $0$–$39$), only residue $35$ appears, giving $n = 995$: $48 + 1 = 49$. ✓

ANSWER: 49