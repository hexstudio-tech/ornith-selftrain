## Setting Up the Problem

I need to find positive integers $n < 1000$ where the remainders $r_2, r_3, r_4, r_5, r_6$ (when dividing by 2, 3, 4, 5, 6) are all distinct.

Since the LCM of 2, 3, 4, 5, 6 is **60**, the remainders repeat every 60 values, so I'll find all valid residues mod 60.

## Key Constraints

**Analyzing $r_4$ and $r_2$:** Since $r_2 = r_4 \bmod 2$, and they must be distinct:
- $r_4 = 0 \Rightarrow r_2 = 0$ ✗, $\quad r_4 = 1 \Rightarrow r_2 = 1$ ✗
- So $r_4 \in \{2, 3\}$

**Analyzing $r_6$ and $r_2$:** Since $r_2 = r_6 \bmod 2$, and they must be distinct, $r_6 \in \{2,3,4,5\}$.

## Case A: $r_4 = 2$

Then $r_2 = 0$. Since $r_6$ is even, $\neq 0$, and $\neq 2$, we get $r_6 = 4$.
- $r_3 \equiv 4 \equiv 1 \pmod 3 \Rightarrow r_3 = 1$
- $r_5$ must avoid $\{0,1,2,4\}$, so $r_5 = 3$

**Solution:** $(r_2,r_3,r_4,r_5,r_6) = (0,1,2,3,4)$, giving $n \equiv 58 \pmod{60}$. ✓

## Case B: $r_4 = 3$

Then $r_2 = 1$. Since $r_6$ is odd, $\neq 1$, and $\neq 3$, we get $r_6 = 5$.
- $r_3 \equiv 5 \equiv 2 \pmod 3 \Rightarrow r_3 = 2$
- $r_5$ must avoid $\{1,2,3,5\}$, so $r_5 \in \{0, 4\}$

**Sub-case $r_5 = 0$:** $(1,2,3,0,5)$, giving $n \equiv 35 \pmod{60}$. ✓
**Sub-case $r_5 = 4$:** $(1,2,3,4,5)$, giving $n \equiv 59 \pmod{60}$. ✓

## Verification

| $n$ | $r_2$ | $r_3$ | $r_4$ | $r_5$ | $r_6$ | Distinct? |
|-----|-------|-------|-------|-------|-------|-----------|
| 35 | 1 | 2 | 3 | 0 | 5 | ✓ |
| 58 | 0 | 1 | 2 | 3 | 4 | ✓ |
| 59 | 1 | 2 | 3 | 4 | 5 | ✓ |

So exactly **three residues** work mod 60: **35, 58, 59**.

## Counting Solutions in $1 \le n \le 999$

Since $999 = 60 \times 16 + 39$:

- **Residue 35:** $n = 35, 95, \ldots, 995$ → $k$ from 0 to 16 → **17 values**
- **Residue 58:** $n = 58, 118, \ldots, 958$ → $k$ from 0 to 15 → **16 values**  
- **Residue 59:** $n = 59, 119, \ldots, 959$ → $k$ from 0 to 15 → **16 values**

$$17 + 16 + 16 = 49$$

**Check:** The first 16 periods ($n = 1$ to $960$) give $16 \times 3 = 48$ solutions. In $961$–$999$ (residues 1–39), only $995 \equiv 35$ qualifies, adding 1 more.

$$48 + 1 = 49$$

ANSWER: 49