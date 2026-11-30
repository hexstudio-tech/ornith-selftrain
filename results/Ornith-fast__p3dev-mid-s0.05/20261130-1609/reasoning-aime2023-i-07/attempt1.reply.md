## Setting Up the Problem

I need positive integers $n$ where the remainders $r_2, r_3, r_4, r_5, r_6$ (from dividing by 2, 3, 4, 5, 6) are all distinct.

**Key constraints on ranges:**
- $r_2 \in \{0,1\}$, $r_3 \in \{0,1,2\}$, $r_4 \in \{0,1,2,3\}$, $r_5 \in \{0,1,2,3,4\}$, $r_6 \in \{0,1,2,3,4,5\}$

**Important relations:** Since $n \bmod 2$ divides the others:
- $r_4 \equiv r_2 \pmod 2$, and $r_6 \equiv r_2 \pmod 2$, $r_6 \equiv r_3 \pmod 3$.

The pattern repeats every $\text{lcm}(2,3,4,5,6) = 60$.

## Case A: $r_2 = 0$ (n even)

Then $r_4 \in \{0,2\}$, $r_6 \in \{0,2,4\}$, with $r_6 \equiv r_3 \pmod 3$.

Testing $(r_6, r_3)$ options (all must avoid $r_2 = 0$):
- $(0,0)$: collides with $r_2$ ✗
- $(2,2)$: $r_6 = r_3$ ✗  
- $(4,1)$: valid. Then $r_4 = 2$ (only option avoiding $\{0,1,4\}$), and $r_5 = 3$.

$$r_2=0,\ r_3=1,\ r_4=2,\ r_5=3,\ r_6=4$$

**CRT:** $n \equiv 58 \pmod{60}$.

## Case B: $r_2 = 1$ (n odd)

Then $r_4 \in \{1,3\}$, $r_6 \in \{1,3,5\}$, with $r_6 \equiv r_3 \pmod 3$.

Testing options (all must avoid $r_2 = 1$):
- $(1,1)$: collides with $r_2$ ✗
- $(3,0)$: $r_2=1, r_3=0, r_6=3$; $r_4 \in \{1,3\}$ both collide ✗
- $(5,2)$: valid. $r_2=1, r_3=2, r_6=5$, then $r_4 = 3$. Remaining $r_5 \in \{0,4\}$.

**Option 1:** $r_5 = 0 \Rightarrow (1,2,3,0,5)$ → $n \equiv 35 \pmod{60}$
**Option 2:** $r_5 = 4 \Rightarrow (1,2,3,4,5)$ → $n \equiv 59 \pmod{60}$

## Verification

| $n$ | mod 2 | mod 3 | mod 4 | mod 5 | mod 6 |
|-----|-------|-------|-------|-------|-------|
| 35  | 1 | 2 | 3 | 0 | 5 ✓ |
| 58  | 0 | 1 | 2 | 3 | 4 ✓ |
| 59  | 1 | 2 | 3 | 4 | 5 ✓ |

## Counting Solutions Below 1000

Since $999 = 60 \cdot 16 + 39$:

- **$n \equiv 35$:** $60k + 35 \le 999 \Rightarrow k = 0,\dots,16$ → **17 values**
- **$n \equiv 58$:** $60k + 58 \le 999 \Rightarrow k = 0,\dots,15$ → **16 values**  
- **$n \equiv 59$:** $60k + 59 \le 999 \Rightarrow k = 0,\dots,15$ → **16 values**

**Total:** $17 + 16 + 16 = 49$

ANSWER: 49