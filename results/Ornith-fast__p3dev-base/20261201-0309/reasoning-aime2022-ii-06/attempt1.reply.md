## Setting Up the Problem

Since the numbers are sorted $x_1 \le x_2 \le \cdots \le x_{100}$, let me split them into negative and non-negative parts. Let:
- $S^+ = \sum_{x_i > 0} x_i$ (total positive mass)  
- $S^- = \sum_{x_i < 0} |x_i|$ (total negative magnitude)

From the two conditions:
$$S^+ - S^- = 0 \quad \text{(sum} = 0) \qquad S^+ + S^- = 1 \quad \text{(sum of abs} = 1)$$

So $S^+ = S^- = \tfrac{1}{2}$.

## Bounding $x_{76}$ (make it large)

If $x_{76} > 0$, then $x_{76} \le x_{77} \le \cdots \le x_{100}$ are all positive — a subset of all positive terms:
$$25\,x_{76} \le x_{76} + x_{77} + \cdots + x_{100} \le S^+ = \tfrac{1}{2}$$
$$\Rightarrow x_{76} \le \frac{1}{50}$$

## Bounding $x_{16}$ (make it small)

If $x_{16} < 0$, then $x_1 \le \cdots \le x_{16} < 0$, so $|x_1| \ge \cdots \ge |x_{16}|$:
$$16\,|x_{16}| \le |x_1| + \cdots + |x_{16}| \le S^- = \tfrac{1}{2}$$
$$\Rightarrow x_{16} \ge -\frac{1}{32}$$

## Combining the Bounds

$$x_{76} - x_{16} \le \frac{1}{50} + \frac{1}{32} = \frac{16}{800} + \frac{25}{800} = \frac{41}{800}$$

**Checking achievability** with the configuration:
$$x_1 = \cdots = x_{16} = -\tfrac{1}{32}, \quad x_{17} = \cdots = x_{75} = 0, \quad x_{76} = \cdots = x_{100} = \tfrac{1}{50}$$

- **Sorted:** $-\tfrac{1}{32} \le 0 \le \tfrac{1}{50}$ ✓  
- **Sum of absolute values:** $16 \cdot \tfrac{1}{32} + 25 \cdot \tfrac{1}{50} = \tfrac{1}{2} + \tfrac{1}{2} = 1$ ✓  
- **Sum:** $16\cdot(-\tfrac{1}{32}) + 25\cdot\tfrac{1}{50} = -\tfrac{1}{2} + \tfrac{1}{2} = 0$ ✓  

Both bounds are achieved simultaneously, so the maximum is exactly:
$$x_{76} - x_{16} = \frac{1}{50} + \frac{1}{32} = \frac{41}{800}$$

## Final Answer

Since $41$ is prime and $800 = 2^5 \cdot 5^2$, we have $\gcd(41, 800) = 1$, so $m = 41$, $n = 800$.

$$m + n = 41 + 800 = 841$$

ANSWER: 841