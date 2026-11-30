## Setting Up the Problem

I need remainders $r_2, r_3, r_4, r_5, r_6$ (from division by 2, 3, 4, 5, 6) to be **distinct**, where:
- $r_2 \in \{0,1\}$, $r_3 \in \{0,1,2\}$, $r_4 \in \{0,1,2,3\}$, $r_5 \in \{0,1,2,3,4\}$, $r_6 \in \{0,1,2,3,4,5\}$

**Key relationships:** $r_4 \equiv r_2 \pmod 2$, $r_6 \equiv r_2 \pmod 2$, and $r_6 \equiv r_3 \pmod 3$.

## Case 1: $r_2 = 0$

- $r_4$ even and $\neq 0 \Rightarrow r_4 = 2$
- $r_6$ even, distinct from $\{0,2\} \Rightarrow r_6 = 4$
- $r_3 \equiv 4 \equiv 1 \pmod 3 \Rightarrow r_3 = 1$
- $r_5$ distinct from $\{0,1,2,4\} \Rightarrow r_5 = 3$

**CRT:** $n \equiv 58 \pmod{60}$

## Case 2: $r_2 = 1$

- $r_4$ odd, $\neq 1 \Rightarrow r_4 = 3$
- $r_6$ odd, distinct from $\{1,3\} \Rightarrow r_6 = 5$
- $r_3 \equiv 5 \equiv 2 \pmod 3 \Rightarrow r_3 = 2$
- $r_5 \in \{0, 4\}$ (distinct from $\{1,2,3,5\}$)

**CRT:**
- $r_5 = 0 \Rightarrow n \equiv 35 \pmod{60}$
- $r_5 = 4 \Rightarrow n \equiv 59 \pmod{60}$

## Verification (sample checks)

| $n$ | /2 | /3 | /4 | /5 | /6 |
|-----|----|----|----|----|----|
| 58  | 0  | 1  | 2  | 3  | 4  ✓ |
| 35  | 1  | 2  | 3  | 0  | 5  ✓ |
| 59  | 1  | 2  | 3  | 4  | 5  ✓ |

## Counting (values < 1000)

**Family 1** ($\equiv 58$): $58, 118, \ldots, 958$
$$\frac{958-58}{60}+1 = 16$$

**Family 2** ($\equiv 35$): $35, 95, \ldots, 995$
$$\frac{995-35}{60}+1 = 17$$

**Family 3** ($\equiv 59$): $59, 119, \ldots, 959$
$$\frac{959-59}{60}+1 = 16$$

**Total:** $16 + 17 + 16 = 49$

ANSWER: 49