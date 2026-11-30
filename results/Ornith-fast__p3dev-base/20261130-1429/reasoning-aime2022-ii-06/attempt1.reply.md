## Setting Up the Problem

Let me denote $P$ = sum of positive terms and $N$ = sum of absolute values of negative terms. From the two conditions:
$$P - N = 0 \quad \text{and} \quad P + N = 1$$

This forces $P = N = \tfrac{1}{2}$.

**Key observation:** Since $x_{16} < 0$ is needed for a large difference, I'll bound $x_{76}$ and $-x_{16}$ separately.

## Upper Bound for $x_{76}$

Since the sequence is increasing, $x_{76} \le x_{77} \le \cdots \le x_{100}$. This gives **25 terms** all at least $x_{76}$. Their sum is at most $P = \tfrac12$:
$$25\,x_{76} \le \sum_{i=76}^{100} x_i \le P = \tfrac{1}{2} \implies x_{76} \le \frac{1}{50}$$

## Upper Bound for $-x_{16}$

If $x_{16} < 0$, then $x_1 \le x_2 \le \cdots \le x_{16} < 0$, so $|x_1| \ge \cdots \ge |x_{16}|$. This gives **16 terms** each with absolute value at least $|x_{16}|$. Their sum is at most $N = \tfrac12$:
$$16\,|x_{16}| \le \sum_{i=1}^{16} |x_i| \le N = \tfrac{1}{2} \implies |x_{16}| \le \frac{1}{32}$$

## Combining the Bounds

$$x_{76} - x_{16} = x_{76} + |x_{16}| \le \frac{1}{50} + \frac{1}{32}$$

Computing with LCD $= 800$:
$$\frac{1}{50} + \frac{1}{32} = \frac{16}{800} + \frac{25}{800} = \frac{41}{800}$$

## Achieving the Bound

Consider the configuration:
$$x_1 = \cdots = x_{16} = -\frac{1}{32}, \quad x_{17} = \cdots = x_{75} = 0, \quad x_{76} = \cdots = x_{100} = \frac{1}{50}$$

**Verification:**
- **Ordering:** $-\tfrac{1}{32} \le 0 \le \tfrac{1}{50}$ ✓
- **Sum:** $16\left(-\tfrac{1}{32}\right) + 25\left(\tfrac{1}{50}\right) = -\tfrac{1}{2} + \tfrac{1}{2} = 0$ ✓  
- **Absolute sum:** $16\cdot\tfrac{1}{32} + 25\cdot\tfrac{1}{50} = \tfrac{1}{2} + \tfrac{1}{2} = 1$ ✓

This gives:
$$x_{76} - x_{16} = \frac{1}{50} - \left(-\frac{1}{32}\right) = \frac{41}{800}$$

## Final Answer

Since $\frac{41}{800}$ is the maximum and $\gcd(41, 800) = 1$ (41 is prime), we have $m = 41$, $n = 800$.

$$m + n = 41 + 800 = 841$$

ANSWER: 841