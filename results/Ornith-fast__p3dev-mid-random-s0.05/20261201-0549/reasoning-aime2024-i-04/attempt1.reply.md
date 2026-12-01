## Setting Up the Problem

Jen picks 4 numbers from $S = \{1, 2, \ldots, 10\}$, and 4 numbers are randomly chosen. I need to count matches between her numbers and the chosen numbers.

The total number of ways to choose 4 numbers from 10 is:
$$\binom{10}{4} = 210$$

**Counting the winning outcomes** (matching at least 2 of Jen's numbers):

To match exactly $k$ numbers, I choose $k$ of Jen's 4 numbers and $4-k$ of the other 6 numbers:

$$\binom{4}{k}\binom{6}{4-k}$$

**Exactly 2 matches:**
$$\binom{4}{2}\binom{6}{2} = 6 \times 15 = 90$$

**Exactly 3 matches:**
$$\binom{4}{3}\binom{6}{1} = 4 \times 6 = 24$$

**Exactly 4 matches (grand prize):**
$$\binom{4}{4}\binom{6}{0} = 1 \times 1 = 1$$

## Computing the Conditional Probability

The number of ways to **win a prize** (match at least 2):
$$90 + 24 + 1 = 115$$

The probability of winning the grand prize **given** she won a prize:
$$P(\text{grand prize} \mid \text{prize}) = \frac{\text{ways to win grand prize}}{\text{ways to win a prize}} = \frac{1}{115}$$

## Final Answer

Here $m = 1$ and $n = 115$, which are relatively prime since $\gcd(1, 115) = 1$.

$$m + n = 1 + 115 = 116$$

ANSWER: 116