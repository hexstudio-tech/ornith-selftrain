## Setting Up the Problem

Let me denote the remainders:
- $r_2 = n \bmod 2 \in \{0,1\}$
- $r_3 = n \bmod 3 \in \{0,1,2\}$  
- $r_4 = n \bmod 4 \in \{0,1,2,3\}$
- $r_5 = n \bmod 5 \in \{0,1,2,3,4\}$
- $r_6 = n \bmod 6 \in \{0,1,2,3,4,5\}$

**Key relationships** (from divisibility):
- $r_2 = r_4 \bmod 2 = r_6 \bmod 2$
- $r_3 = r_6 \bmod 3$

## Case Analysis

**Case A: $r_2 = 0$** (n even)

Then $r_4$ even, $r_6$ even.
- $r_4 \in \{0,2\}$, but $0$ is taken → $r_4 = 2$
- $r_6 \in \{0,2,4\}$, avoiding $0,2$ → $r_6 = 4$
- $r_3 = 4 \bmod 3 = 1$
- $r_5$: remaining value from $\{0,1,2,3,4\}$ → $r_5 = 3$

**Remainders:** $(0,1,2,3,4)$ ✓

**Case B: $r_2 = 1$** (n odd)

Then $r_4$ odd, $r_6$ odd.
- $r_4 \in \{1,3\}$, avoiding $1$ → $r_4 = 3$
- $r_6 \in \{1,3,5\}$, avoiding $1,3$ → $r_6 = 5$
- $r_3 = 5 \bmod 3 = 2$
- $r_5$: remaining value → $r_5 = 0$

**Remainders:** $(1,2,3,0,5)$ ✓

## Solving with CRT

**Case A:** $n \equiv 2 \pmod 4$, $n \equiv 4 \pmod 6$, $n \equiv 3 \pmod 5$

Combining mod 4 and mod 6: $n \equiv 10 \pmod{12}$  
Adding mod 5: $12m+10 \equiv 3 \pmod 5 \Rightarrow m \equiv 4 \pmod 5$

$$n \equiv 58 \pmod{60}$$

**Case B:** $n \equiv 3 \pmod 4$, $n \equiv 5 \pmod 6$, $n \equiv 0 \pmod 5$

Combining: $n \equiv 11 \pmod{12}$  
Adding mod 5: $12m+11 \equiv 0 \pmod 5 \Rightarrow m \equiv 2 \pmod 5$

$$n \equiv 35 \pmod{60}$$

**Verification** ($n=58$): $0,1,2,3,4$ ✓  ($n=35$): $1,2,3,0,5$ ✓

## Counting

**Family $n \equiv 35 \pmod{60}$:**
$$35 + 60k \le 999 \Rightarrow k \le 16.06 \Rightarrow k = 0,\dots,16 \Rightarrow \mathbf{17} \text{ values}$$

**Family $n \equiv 58 \pmod{60}$:**
$$58 + 60k \le 999 \Rightarrow k \le 15.68 \Rightarrow k = 0,\dots,15 \Rightarrow \mathbf{16} \text{ values}$$

**Total:** $17 + 16 = 33$

ANSWER: 33