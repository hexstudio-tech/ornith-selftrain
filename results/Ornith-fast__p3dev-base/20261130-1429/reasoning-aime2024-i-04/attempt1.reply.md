## Setting Up the Problem

Jen picks 4 distinct numbers from $S = \{1, 2, \ldots, 10\}$, and 4 numbers are randomly chosen. Let $k$ be the number of matches between Jen's numbers and the chosen numbers.

The total number of ways to choose 4 numbers from 10 is:
$$\binom{10}{4} = 210$$

## Counting the Outcomes

**Grand prize (all 4 match):** Choose all 4 of Jen's numbers, none of the other 6:
$$\binom{4}{4}\binom{6}{0} = 1$$

**Exactly 3 match:** Choose 3 of Jen's numbers, 1 of the other 6:
$$\binom{4}{3}\binom{6}{1} = 4 \cdot 6 = 24$$

**Exactly 2 match:** Choose 2 of Jen's numbers, 2 of the other 6:
$$\binom{4}{2}\binom{6}{2} = 6 \cdot 15 = 90$$

## Computing the Conditional Probability

**Winning a prize** means at least 2 matches, so the number of favorable outcomes is:
$$1 + 24 + 90 = 115$$

The probability of winning the grand prize *given* she won a prize is:
$$P(\text{grand} \mid \text{prize}) = \frac{\text{(all 4 match)}}{\text{(at least 2 match)}} = \frac{1}{115}$$

## Final Answer

Here $m = 1$ and $n = 115$, which are relatively prime. Therefore:
$$m + n = 1 + 115 = 116$$

ANSWER: 116