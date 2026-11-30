## Setting Up the Problem

I need to find positive integers $n < 1000$ where the remainders $r_2, r_3, r_4, r_5, r_6$ (from dividing by 2, 3, 4, 5, 6) are all distinct.

**Key relationships:** Since $n = 4q + r_4$, we have $r_2 = r_4 \bmod 2$. Similarly $r_2 = r_6 \bmod 2$ and $r_3 = r_6 \bmod 3$.

## Case $r_2 = 0$ (n even)

- $r_4$ must be even and $\neq 0$, so $r_4 = 2$
- $r_6$ must be even, and $\neq 0, 2$, so $r_6 = 4$  
- $r_3 = r_6 \bmod 3 = 4 \bmod 3 = 1$
- $r_5 \in \{0,1,2,3,4\} \setminus \{0,2,4,1\} = \{3\}$

**Solution:** $n \equiv 2 \pmod 4$, $n \equiv 4 \pmod 6$, $n \equiv 3 \pmod 5$.

Combining: $n \equiv 10 \pmod{12}$, then $n \equiv 3 \pmod 5$ gives $n \equiv \boxed{58} \pmod{60}$.

*Check $n=58$:* $58 \bmod (2,3,4,5,6) = 0,1,2,3,4$ ✓

## Case $r_2 = 1$ (n odd)

- $r_4$ must be odd and $\neq 1$, so $r_4 = 3$
- $r_6$ must be odd, and $\neq 1, 3$, so $r_6 = 5$
- $r_3 = r_6 \bmod 3 = 5 \bmod 3 = 2$
- $r_5 \in \{0,1,2,3,4\} \setminus \{1,3,5,2\} = \{0, 4\}$

**Two subcases:**

Combining $n \equiv 3 \pmod 4$ and $n \equiv 5 \pmod 6$ gives $n \equiv 11 \pmod{12}$ (the mod-3 condition $n \equiv 2$ follows automatically).

- With $r_5 = 0$: $12m + 11 \equiv 0 \pmod 5 \Rightarrow n \equiv \boxed{35} \pmod{60}$
- With $r_5 = 4$: $12m + 11 \equiv 4 \pmod 5 \Rightarrow n \equiv \boxed{59} \pmod{60}$

*Check $n=35$:* $35 \bmod (2,3,4,5,6) = 1,2,3,0,5$ ✓
*Check $n=59$:* $59 \bmod (2,3,4,5,6) = 1,2,3,4,5$ ✓

## Counting Solutions Less Than 1000

The solutions are exactly $n \equiv 35, 58, 59 \pmod{60}$.

**Residue 35:** $n = 35, 95, \ldots, 995$  
$$35 + 60k \le 999 \Rightarrow k \le 16.06 \Rightarrow k = 0,\ldots,16: \mathbf{17} \text{ values}$$

**Residue 58:** $58 + 60k \le 999 \Rightarrow k \le 15.68 \Rightarrow k = 0,\ldots,15: \mathbf{16}$ values

**Residue 59:** $59 + 60k \le 999 \Rightarrow k \le 15.67 \Rightarrow k = 0,\ldots,15: \mathbf{16}$ values

**Total:** $17 + 16 + 16 = 49$

**Verification via blocks:** $999 = 16 \times 60 + 39$. Each full block of 60 contributes 3 solutions ($16 \times 3 = 48$), and the remainder $961$–$999$ covers residues $1$–$39$, containing only residue $35$ (namely $n = 995$), giving $48 + 1 = 49$. ✓

ANSWER: 49