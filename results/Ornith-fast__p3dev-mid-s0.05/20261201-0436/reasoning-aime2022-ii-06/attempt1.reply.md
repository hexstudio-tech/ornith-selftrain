## Setting Up the Problem

Let me separate the numbers into negatives and positives. If $P$ is the sum of positive terms and $N$ is the sum of negative terms, then:
$$P + N = 0 \quad \text{and} \quad P - N = 1$$

Solving: $P = \tfrac{1}{2}$ and $N = -\tfrac{1}{2}$.

## Bounding $x_{76}$

Since the sequence is non-decreasing, positions $76$ through $100$ give **25 values**, each satisfying $x_i \geq x_{76}$ (all positive). Their sum is at most $\tfrac12$:
$$25\, x_{76} \leq x_{76} + x_{77} + \cdots + x_{100} \leq P = \tfrac{1}{2}$$
$$\boxed{x_{76} \leq \tfrac{1}{50}}$$

## Bounding $x_{16}$

Positions $1$ through $16$ give **16 values**, each satisfying $x_i \leq x_{16}$ (all negative). Their sum is $-\tfrac12$:
$$x_1 + x_2 + \cdots + x_{16} \leq 16\, x_{16} = -\tfrac{1}{2}$$
$$\boxed{x_{16} \geq -\tfrac{1}{32}}$$

## Optimal Construction

Set:
$$x_1 = \cdots = x_{16} = -\tfrac{1}{32}, \qquad x_{17} = \cdots = x_{75} = 0, \qquad x_{76} = \cdots = x_{100} = \tfrac{1}{50}$$

**Verification:**
- **Count:** $16 + 59 + 25 = 100$ ✓
- **Ordering:** $-\tfrac{1}{32} \leq 0 \leq \tfrac{1}{50}$ ✓  
- **Sum:** $16(-\tfrac{1}{32}) + 25(\tfrac{1}{50}) = -\tfrac{1}{2} + \tfrac{1}{2} = 0$ ✓  
- **Absolute sum:** $16(\tfrac{1}{32}) + 25(\tfrac{1}{50}) = \tfrac{1}{2} + \tfrac{1}{2} = 1$ ✓

## Computing the Maximum

$$x_{76} - x_{16} = \tfrac{1}{50} + \tfrac{1}{32}$$

With LCM $(50, 32) = 800$:
$$\tfrac{1}{50} + \tfrac{1}{32} = \tfrac{16}{800} + \tfrac{25}{800} = \tfrac{41}{800}$$

Since $41$ is prime and does not divide $800$, we have $m = 41$, $n = 800$.

$$m + n = 41 + 800 = 841$$

ANSWER: 841