## Setting Up the Problem

I need to find positive integers $n < 1000$ where the remainders when divided by $2, 3, 4, 5, 6$ are all distinct.

Let me denote these remainders as $r_2, r_3, r_4, r_5, r_6$.

**Key observations** (since $2\mid 4$, $2\mid 6$, $3\mid 6$):
- $r_2 = r_4 \bmod 2 = r_6 \bmod 2$
- $r_3 = r_6 \bmod 3$

Since $r_2 \in \{0,1\}$, I split into two cases.

## Case A: $r_2 = 0$ (n even)

- $r_4$ is even and $\neq 0$, so $r_4 = 2$
- $r_6$ is even and $\neq 0, 2$, so $r_6 = 4$  
- $r_3 = r_6 \bmod 3 = 4 \bmod 3 = 1$
- $r_5$ must avoid $\{0,2,4,1\}$, so $r_5 = 3$

All remainders are forced: $r_2=0,\ r_3=1,\ r_4=2,\ r_5=3,\ r_6=4$.

Solving the system:
$$n \equiv 2 \pmod 4,\quad n \equiv 4 \pmod 6,\quad n \equiv 3 \pmod 5$$

Combining gives $n \equiv 10 \pmod{12}$; adding $n\equiv 3 \pmod 5$ yields $n \equiv \mathbf{58} \pmod{60}$.

**Check** $n=58$: remainders are $0,1,2,3,4$ ✓

## Case B: $r_2 = 1$ (n odd)

- $r_4$ is odd and $\neq 1$, so $r_4 = 3$
- $r_6$ is odd and $\neq 1, 3$, so $r_6 = 5$
- $r_3 = r_6 \bmod 3 = 5 \bmod 3 = 2$
- $r_5$ must avoid $\{1,3,5,2\}$, so $r_5 = 0$

All forced: $r_2=1,\ r_3=2,\ r_4=3,\ r_5=0,\ r_6=5$.

Solving:
$$n \equiv 3 \pmod 4,\quad n \equiv 5 \pmod 6,\quad n \equiv 0 \pmod 5$$

Combining gives $n \equiv 11 \pmod{12}$; adding $n \equiv 0 \pmod 5$ yields $n \equiv \mathbf{35} \pmod{60}$.

**Check** $n=35$: remainders are $1,2,3,0,5$ ✓

## Counting Solutions Less Than 1000

The pattern repeats every $60$, with only residues $35$ and $58$ working.

**Residue $35$:** $\;n = 35, 95, 155, \ldots, 995$
$$35 + 60k < 1000 \implies k = 0,1,\ldots,16 \implies \mathbf{17 \text{ values}}$$

**Residue $58$:** $\;n = 58, 118, 178, \ldots, 958$
$$58 + 60k < 1000 \implies k = 0,1,\ldots,15 \implies \mathbf{16 \text{ values}}$$

## Total

$$17 + 16 = 33$$

ANSWER: 33