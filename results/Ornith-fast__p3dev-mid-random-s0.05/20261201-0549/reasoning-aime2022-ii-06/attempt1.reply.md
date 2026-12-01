## Setting Up the Problem

Since the sequence is non-decreasing with $x_1 \le x_2 \le \cdots \le x_{100}$, and the sum is zero while the sum of absolute values is 1, the positive terms sum to $\tfrac{1}{2}$ and the negative terms sum to $-\tfrac{1}{2}$.

To **maximize** $x_{76} - x_{16}$, I need $x_{76}$ as large as possible and $x_{16}$ as negative as possible. These involve separate parts (positive vs. negative), so I can optimize them independently.

## Bounding $x_{76}$

For $x_{76}$ to be large, it must be positive. Since the sequence is non-decreasing:
$$x_{76} \le x_{77} \le \cdots \le x_{100}$$
These are $100 - 76 + 1 = 25$ terms, each at least $x_{76}$. Since positive terms sum to $\tfrac12$:
$$\tfrac{1}{2} \ge x_{76} + x_{77} + \cdots + x_{100} \ge 25\, x_{76} \implies x_{76} \le \frac{1}{50}$$

## Bounding $x_{16}$

For $x_{16}$ to be very negative, we need at least 16 negative terms. Since:
$$x_1 \le x_2 \le \cdots \le x_{16}$$
These are 16 terms, each at most $x_{16}$. Since negative terms sum to $-\tfrac12$ (and any extra negative terms make the partial sum larger):
$$-\tfrac{1}{2} \le x_1 + x_2 + \cdots + x_{16} \le 16\, x_{16} \implies x_{16} \ge -\frac{1}{32}$$

## Achieving Both Bounds Simultaneously

Consider the configuration:
$$x_1 = \cdots = x_{16} = -\frac{1}{32}, \quad x_{17} = \cdots = x_{75} = 0, \quad x_{76} = \cdots = x_{100} = \frac{1}{50}$$

**Check ordering:** $-\tfrac{1}{32} \le 0 \le \tfrac{1}{50}$ ✓

**Check sum:** 
$$16\left(-\tfrac{1}{32}\right) + 0 + 25\left(\tfrac{1}{50}\right) = -\tfrac{1}{2} + \tfrac{1}{2} = 0 ✓$$

**Check $L^1$ norm:** 
$$16\left(\tfrac{1}{32}\right) + 0 + 25\left(\tfrac{1}{50}\right) = \tfrac{1}{2} + \tfrac{1}{2} = 1 ✓$$

Both bounds are achieved simultaneously, so:
$$x_{76} - x_{16} = \frac{1}{50} - \left(-\frac{1}{32}\right) = \frac{1}{50} + \frac{1}{32}$$

## Computing the Answer

Using common denominator $800$:
$$\frac{1}{50} + \frac{1}{32} = \frac{16}{800} + \frac{25}{800} = \frac{41}{800}$$

Since $41$ is prime and doesn't divide $800 = 2^5 \cdot 5^2$, we have $\gcd(41, 800) = 1$.

Therefore $m = 41$, $n = 800$, and $m + n = 841$.

ANSWER: 841