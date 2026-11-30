## Setting Up

Jen picks 4 numbers from $S = \{1, 2, \ldots, 10\}$. The total number of ways to choose 4 winning numbers is:
$$\binom{10}{4} = 210$$

## Counting Match Cases

The number of ways to get exactly $k$ matches (choosing $k$ of Jen's 4 numbers and $4-k$ from the other 6):

**Exactly 0 matches:**
$$\binom{4}{0}\binom{6}{4} = 1 \cdot 15 = 15$$

**Exactly 1 match:**
$$\binom{4}{1}\binom{6}{3} = 4 \cdot 20 = 80$$

**Exactly 2 matches:**
$$\binom{4}{2}\binom{6}{2} = 6 \cdot 15 = 90$$

**Exactly 3 matches:**
$$\binom{4}{3}\binom{6}{1} = 4 \cdot 6 = 24$$

**Exactly 4 matches:**
$$\binom{4}{4}\binom{6}{0} = 1 \cdot 1 = 1$$

**Verification:** $15 + 80 + 90 + 24 + 1 = 210$ ✓

## Computing the Probability

**Won a prize** (at least 2 matches):
$$90 + 24 + 1 = 115$$

**Grand prize** (all 4 match): $1$

$$P(\text{grand} \mid \text{prize}) = \frac{1}{115}$$

Since $115 = 5 \cdot 23$ and $\gcd(1, 115) = 1$, we have $m = 1$, $n = 115$.

$$m + n = 1 + 115 = 116$$

ANSWER: 116