## Setting Up the Problem

I need to find the probability that Jen wins the grand prize, **given** that she won a prize.

**Total ways to choose 4 numbers from 10:**
$$\binom{10}{4} = 210$$

## Counting Winning Combinations

Using the hypergeometric approach, I count the ways based on the number of matches with Jen's 4 numbers (and non-matches from the remaining 6).

**Exactly 4 matches (grand prize):**
$$\binom{4}{4}\binom{6}{0} = 1 \cdot 1 = 1$$

**Exactly 3 matches:**
$$\binom{4}{3}\binom{6}{1} = 4 \cdot 6 = 24$$

**Exactly 2 matches (prize):**
$$\binom{4}{2}\binom{6}{2} = 6 \cdot 15 = 90$$

## Computing the Conditional Probability

**Total ways to win a prize** (at least 2 matches):
$$1 + 24 + 90 = 115$$

**Probability of grand prize given she won:**
$$P(\text{grand} \mid \text{prize}) = \frac{1}{115}$$

## Final Answer

Since $\gcd(1, 115) = 1$:
- $m = 1$
- $n = 115$

$$m + n = 1 + 115 = 116$$

ANSWER: 116