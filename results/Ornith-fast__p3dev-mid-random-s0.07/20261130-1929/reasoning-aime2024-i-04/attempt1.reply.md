## Setting Up the Problem

Jen picks 4 numbers from $S = \{1, 2, \ldots, 10\}$, and 4 numbers are randomly drawn. I need to find the probability of winning the grand prize (all 4 match) **given** she won a prize (at least 2 match).

**Total ways to choose 4 numbers:** 
$$\binom{10}{4} = 210$$

## Counting by Number of Matches

The number of ways to match exactly $k$ of Jen's numbers is $\binom{4}{k}\binom{6}{4-k}$:

| Matches $k$ | Count |
|:---:|:---:|
| 0 | $\binom{4}{0}\binom{6}{4} = 1 \cdot 15 = 15$ |
| 1 | $\binom{4}{1}\binom{6}{3} = 4 \cdot 20 = 80$ |
| 2 | $\binom{4}{2}\binom{6}{2} = 6 \cdot 15 = 90$ |
| 3 | $\binom{4}{3}\binom{6}{1} = 4 \cdot 6 = 24$ |
| 4 | $\binom{4}{4}\binom{6}{0} = 1 \cdot 1 = 1$ |

**Check:** $15 + 80 + 90 + 24 + 1 = 210$ ✓

## Computing the Conditional Probability

**Winning a prize** (at least 2 match):
$$90 + 24 + 1 = 115$$

**Winning the grand prize** (all 4 match):
$$1$$

Therefore:
$$P(\text{grand} \mid \text{prize}) = \frac{1}{115}$$

Since $\gcd(1, 115) = 1$, we have $m = 1$ and $n = 115$.

$$m + n = 1 + 115 = 116$$

ANSWER: 116