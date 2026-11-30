## Setting Up the Problem

Since the sequence is nondecreasing, there's a threshold where terms go from negative to positive. Let me split the sum of absolute values and the sum into positive and negative parts.

Let $P$ = sum of positive terms and $N$ = sum of absolute values of negative terms. Then:
$$P + N = 1 \quad \text{(sum of absolute values)}, \qquad P - N = 0 \quad \text{(sum equals 0)}$$

This gives $P = N = \tfrac{1}{2}$.

## Bounding $x_{76}$

Suppose $x_{76} > 0$. Since the sequence is nondecreasing, $x_{76}, x_{77}, \ldots, x_{100}$ are all positive, so their sum is at most the total positive mass:
$$\sum_{i=76}^{100} x_i \le P = \frac{1}{2}$$

There are $100 - 76 + 1 = 25$ terms, and $x_{76}$ is the smallest, so:
$$25\, x_{76} \le \sum_{i=76}^{100} x_i \le \frac{1}{2} \implies x_{76} \le \frac{1}{50}$$

## Bounding $x_{16}$

Suppose $x_{16} \le 0$. Since the sequence is nondecreasing, $x_1, \ldots, x_{16}$ are all $\le 0$, so their sum is at least the total negative mass:
$$\sum_{i=1}^{16} x_i \ge \sum_{\text{negative}} x_i = -\frac{1}{2}$$

Here $x_{16}$ is the largest, so:
$$16\, x_{16} \ge \sum_{i=1}^{16} x_i \ge -\frac{1}{2} \implies x_{16} \ge -\frac{1}{32}$$

## Combining the Bounds

$$x_{76} - x_{16} \le \frac{1}{50} + \frac{1}{32} = \frac{32}{1600} + \frac{50}{1600} = \frac{82}{1600} = \frac{41}{800}$$

## Verifying the Bound is Achievable

Consider:
$$x_1 = \cdots = x_{16} = -\frac{1}{32}, \quad x_{17} = \cdots = x_{75} = 0, \quad x_{76} = \cdots = x_{100} = \frac{1}{50}$$

**Check ordering:** $-\tfrac{1}{32} \le 0 \le \tfrac{1}{50}$ ✓

**Check sum:** $16\left(-\tfrac{1}{32}\right) + 0 + 25\left(\tfrac{1}{50}\right) = -\tfrac{1}{2} + \tfrac{1}{2} = 0$ ✓

**Check absolute values:** $16\left(\tfrac{1}{32}\right) + 0 + 25\left(\tfrac{1}{50}\right) = \tfrac{1}{2} + \tfrac{1}{2} = 1$ ✓

This gives:
$$x_{76} - x_{16} = \frac{1}{50} - \left(-\frac{1}{32}\right) = \frac{41}{800}$$

## Final Answer

The maximum is $\dfrac{41}{800}$, where $\gcd(41, 800) = 1$. Thus:
$$m + n = 41 + 800 = 841$$

ANSWER: 841