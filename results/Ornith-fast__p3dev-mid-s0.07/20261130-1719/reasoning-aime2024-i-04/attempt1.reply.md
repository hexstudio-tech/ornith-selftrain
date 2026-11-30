## Setting Up

The total number of ways to choose 4 numbers from 10 is:
$$\binom{10}{4} = 210$$

## Counting Match Cases

For exactly $k$ matching numbers, the count is $\binom{4}{k}\binom{6}{4-k}$:

**0 matches:**
$$\binom{4}{0}\binom{6}{4} = 1 \cdot 15 = 15$$

**1 match:**
$$\binom{4}{1}\binom{6}{3} = 4 \cdot 20 = 80$$

**2 matches:**
$$\binom{4}{2}\binom{6}{2} = 6 \cdot 15 = 90$$

**3 matches:**
$$\binom{4}{3}\binom{6}{1} = 4 \cdot 6 = 24$$

**4 matches (grand prize):**
$$\binom{4}{4}\binom{6}{0} = 1$$

**Check:** $15 + 80 + 90 + 24 + 1 = 210$ ✓

## Computing the Conditional Probability

**Grand prize (all 4 match):** 1 way

**Winning a prize (at least 2 matches):**
$$90 + 24 + 1 = 115$$

$$P(\text{grand} \mid \text{prize}) = \frac{1}{115}$$

Since $\gcd(1, 115) = 1$:
$$m + n = 1 + 115 = 116$$

ANSWER: 116