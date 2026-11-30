## Setting Up the Problem

I need to maximize $x_{76} - x_{16}$ subject to:
- $x_1 \le x_2 \le \cdots \le x_{100}$
- $\sum |x_i| = 1$  
- $\sum x_i = 0$

**Key observation:** Since the sum is 0 and the sum of absolute values is 1, the positive parts and negative parts each sum to $\frac{1}{2}$:
$$\sum_{x_i > 0} x_i = \frac{1}{2}, \qquad \sum_{x_i < 0} x_i = -\frac{1}{2}$$

## Upper Bound for $x_{76}$

Since $x_{76} \le x_{77} \le \cdots \le x_{100}$, these 25 terms are all $\ge x_{76}$:
$$25\, x_{76} \le \sum_{i=76}^{100} x_i \le \sum_{x_i > 0} x_i = \frac{1}{2}$$
$$\Rightarrow x_{76} \le \frac{1}{50}$$

## Lower Bound for $x_{16}$

Since $x_1 \le x_2 \le \cdots \le x_{16}$, these 16 terms are all $\le x_{16}$:
$$16\, x_{16} \ge \sum_{i=1}^{16} x_i \ge \sum_{x_i < 0} x_i = -\frac{1}{2}$$
$$\Rightarrow x_{16} \ge -\frac{1}{32}$$

## Constructing the Optimal Tuple

Set:
- $x_1 = \cdots = x_{16} = -\dfrac{1}{32}$  (16 terms, sum $= -\tfrac{1}{2}$)
- $x_{17} = \cdots = x_{75} = 0$  (59 terms, sum $= 0$)
- $x_{76} = \cdots = x_{100} = \dfrac{1}{50}$  (25 terms, sum $= \tfrac{1}{2}$)

**Verification:**
- **Sorted:** $-\tfrac{1}{32} \le 0 \le \tfrac{1}{50}$ ✓
- **Sum:** $-\tfrac{1}{2} + 0 + \tfrac{1}{2} = 0$ ✓  
- **Absolute sum:** $\tfrac{1}{2} + 0 + \tfrac{1}{2} = 1$ ✓

## Computing the Answer

$$x_{76} - x_{16} = \frac{1}{50} + \frac{1}{32}$$

With common denominator $800$:
$$\frac{1}{50} = \frac{16}{800}, \qquad \frac{1}{32} = \frac{25}{800}$$
$$x_{76} - x_{16} = \frac{41}{800}$$

Since $41$ is prime and doesn't divide $800 = 2^5 \cdot 5^2$, we have $\gcd(41, 800) = 1$.

$$m + n = 41 + 800 = 841$$

ANSWER: 841