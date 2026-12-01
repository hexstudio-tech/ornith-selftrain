## Setting Up the Problem

I need to find positive integers $n < 1000$ where the remainders $n \bmod 2, n \bmod 3, n \bmod 4, n \bmod 5, n \bmod 6$ are all distinct.

Since $\text{lcm}(2,3,4,5,6) = 60$, the pattern repeats every 60 integers. I'll check $n = 1$ to $60$.

**Checking each candidate** (writing remainders as $[r_2, r_3, r_4, r_5, r_6]$):

| $n$ | $r_2$ | $r_3$ | $r_4$ | $r_5$ | $r_6$ | Distinct? |
|-----|-------|-------|-------|-------|-------|-----------|
| 35 | 1 | 2 | 3 | 0 | 5 | **✓** |
| 58 | 0 | 1 | 2 | 3 | 4 | **✓** |
| 59 | 1 | 2 | 3 | 4 | 5 | **✓** |

All other values fail (duplicate remainders). For example:
- $n=11$: $[1,2,3,1,5]$ → $r_2=r_5$ ✗
- $n=22$: $[0,1,2,2,4]$ → $r_4=r_5$ ✗  
- $n=34$: $[0,1,2,4,4]$ → $r_5=r_6$ ✗

**Verification of the three solutions:**
- $35 = 2\cdot17+1,\ 3\cdot11+2,\ 4\cdot8+3,\ 5\cdot7+0,\ 6\cdot5+5$ → $\{1,2,3,0,5}$ ✓
- $58 = 2\cdot29+0,\ 3\cdot19+1,\ 4\cdot14+2,\ 5\cdot11+3,\ 6\cdot9+4$ → $\{0,1,2,3,4}$ ✓
- $59 = 2\cdot29+1,\ 3\cdot19+2,\ 4\cdot14+3,\ 5\cdot11+4,\ 6\cdot9+5$ → $\{1,2,3,4,5}$ ✓

## Counting

There are **3 solutions per period of 60**.

**Full periods:** $1000 = 60 \cdot 16 + 39$, so periods covering $1$–$960$:
$$16 \times 3 = 48 \text{ solutions}$$

**Remaining range** $961$–$999$ (residues $1$–$39$): only residue $35$ qualifies, giving $n = 960 + 35 = 995$:
$$1 \text{ solution}$$

**Total:** $48 + 1 = 49$.

ANSWER: 49