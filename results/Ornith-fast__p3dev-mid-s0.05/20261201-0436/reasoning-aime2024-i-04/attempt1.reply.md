## Setting Up the Problem

This is a hypergeometric distribution problem. Jen picks 4 numbers, and 4 are drawn from the 10.

**Total ways to choose 4 numbers:**
$$\binom{10}{4} = 210$$

## Counting by Number of Matches

The probability of matching exactly $k$ numbers is:
$$P(k) = \frac{\binom{4}{k}\binom{6}{4-k}}{\binom{10}{4}}$$

| $k$ | $\binom{4}{k}\binom{6}{4-k}$ | Count |
|-----|------------------------------|-------|
| 0 | $1 \cdot 15$ | 15 |
| 1 | $4 \cdot 20$ | 80 |
| 2 | $6 \cdot 15$ | **90** |
| 3 | $4 \cdot 6$ | **24** |
| 4 | $1 \cdot 1$ | **1** |

**Check:** $15 + 80 + 90 + 24 + 1 = 210$ ✓

## Computing the Conditional Probability

**Winning a prize** requires at least 2 matches:
$$90 + 24 + 1 = 115$$

**Winning the grand prize** requires all 4 to match:
$$1$$

$$P(\text{grand prize} \mid \text{prize}) = \frac{1}{115}$$

Since $\gcd(1, 115) = 1$, we have $m = 1$ and $n = 115$.

$$m + n = 1 + 115 = 116$$

ANSWER: 116