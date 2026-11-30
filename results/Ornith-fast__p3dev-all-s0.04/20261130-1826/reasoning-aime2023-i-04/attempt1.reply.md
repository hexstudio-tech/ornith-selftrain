## Setting Up

First, I'll find the prime factorization of $13!$.

**Exponent of 2:** $\lfloor 13/2\rfloor + \lfloor 13/4\rfloor + \lfloor 13/8\rfloor = 6+3+1 = 10$

**Exponent of 3:** $\lfloor 13/3\rfloor + \lfloor 13/9\rfloor = 4+1 = 5$

**Exponent of 5:** $\lfloor 13/5\rfloor = 2$

**Exponents of 7, 11, 13:** each $= 1$

$$13! = 2^{10}\cdot 3^5\cdot 5^2\cdot 7^1\cdot 11^1\cdot 13^1$$

## Conditions for Perfect Square

Writing $m = 2^a 3^b 5^c 7^d 11^e 13^f$, I need all exponents of $\frac{13!}{m}$ to be **even and non-negative**.

| Prime | Exponent in $13!/m$ | Parity needed | Valid values |
|-------|---------------------|---------------|--------------|
| 2 | $10-a$ | even | $\{0,2,4,6,8,10\}$ |
| 3 | $5-b$ | even | $\{1,3,5\}$ |
| 5 | $2-c$ | even | $\{0,2\}$ |
| 7 | $1-d$ | even | $\{1\}$ |
| 11 | $1-e$ | even | $\{1\}$ |
| 13 | $1-f$ | even | $\{1\}$ |

## Computing the Sum

The sum factors as a product of per-prime geometric sums:

$$\text{Sum} = \Big(\textstyle\sum 2^a\Big)\Big(\textstyle\sum 3^b\Big)\Big(\textstyle\sum 5^c\Big)\cdot 7\cdot 11\cdot 13$$

**Prime 2:** $1+4+16+64+256+1024 = 1365 = 3\cdot 5\cdot 7\cdot 13$

**Prime 3:** $3+27+243 = 273 = 3\cdot 7\cdot 13$

**Prime 5:** $1+25 = 26 = 2\cdot 13$

**Others:** $7,\ 11,\ 13$

## Collecting Prime Factors

$$
\begin{aligned}
2^1 &\quad (\text{from } 26)\\
3^2 &\quad (\text{from } 1365,\ 273)\\
5^1 &\quad (\text{from } 1365)\\
7^3 &\quad (\text{from } 1365,\ 273,\ 7)\\
11^1 &\quad (\text{from } 11)\\
13^4 &\quad (\text{from } 1365,\ 273,\ 26,\ 13)
\end{aligned}
$$

**Verification:** $2\cdot 9\cdot 5\cdot 343\cdot 11\cdot 28561 = 9{,}698{,}458{,}770$ ✓

## Answer

$$2^1\cdot 3^2\cdot 5^1\cdot 7^3\cdot 11^1\cdot 13^4$$

$$a+b+c+d+e+f = 1+2+1+3+1+4 = 12$$

ANSWER: 12