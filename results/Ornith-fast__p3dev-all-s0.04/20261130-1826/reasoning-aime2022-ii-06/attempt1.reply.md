## Setting Up the Problem

I need to maximize $x_{76} - x_{16}$ where $x_1 \leq x_2 \leq \cdots \leq x_{100}$ with:
$$\sum_{i=1}^{100} x_i = 0, \qquad \sum_{i=1}^{100} |x_i| = 1$$

**Splitting into negatives and positives.** Let $k$ be the number of negative terms. Since the sum is 0 and sum of absolute values is 1:
$$\sum_{\text{negatives}} = -\tfrac{1}{2}, \qquad \sum_{\text{positives}} = \tfrac{1}{2}$$

## Upper Bounds

**Bounding $x_{16}$ (make it as negative as possible).**

The negatives are $x_1 \leq \cdots \leq x_k \leq 0$. Splitting the sum:
$$-\tfrac{1}{2} = \sum_{i=1}^{16} x_i + \sum_{i=17}^{k} x_i$$

Since $x_i \leq x_{16}$ for $i \leq 16$, and $x_i \leq 0$ for $i \geq 17$:
$$-\tfrac{1}{2} \leq 16\,x_{16} + 0 \implies x_{16} \geq -\tfrac{1}{32}$$

**Bounding $x_{76}$ (make it as large as possible).**

The positives are $x_{k+1} \leq \cdots \leq x_{100}$. Splitting the sum:
$$\tfrac{1}{2} = \sum_{i=k+1}^{75} x_i + \sum_{i=76}^{100} x_i$$

Since $x_i \geq 0$ for $i \leq 75$, and $x_i \leq x_{76}$ for $i \geq 76$:
$$\tfrac{1}{2} \geq 0 + 25\,x_{76} \implies x_{76} \leq \tfrac{1}{50}$$

## Combining

$$x_{76} - x_{16} \leq \tfrac{1}{50} - \left(-\tfrac{1}{32}\right) = \tfrac{1}{50} + \tfrac{1}{32}$$

Using common denominator 800:
$$\frac{16}{800} + \frac{25}{800} = \frac{41}{800}$$

## Verifying Feasibility

Construct:
$$x_1 = \cdots = x_{16} = -\tfrac{1}{32}, \quad x_{17} = \cdots = x_{75} = 0, \quad x_{76} = \cdots = x_{100} = \tfrac{1}{50}$$

**Check sum:**
$$16\left(-\tfrac{1}{32}\right) + 0 + 25\left(\tfrac{1}{50}\right) = -\tfrac{1}{2} + \tfrac{1}{2} = 0 ✓$$

**Check absolute sum:**
$$16\left(\tfrac{1}{32}\right) + 0 + 25\left(\tfrac{1}{50}\right) = \tfrac{1}{2} + \tfrac{1}{2} = 1 ✓$$

**Check ordering:** $-\tfrac{1}{32} \leq 0 \leq \tfrac{1}{50}$ ✓

## Final Answer

$$x_{76} - x_{16} = \frac{41}{800}, \quad \gcd(41, 800) = 1$$

With $m = 41$, $n = 800$:

ANSWER: 841