## Setting Up the Problem

A path of length 16 from the lower-left to upper-right corner of an $8\times 8$ grid consists of **8 steps right (R)** and **8 steps up (U)**.

**Key observation:** A "direction change" occurs exactly when two consecutive steps differ (R↔U). If I break the path into maximal runs of the same direction, then:
$$\text{number of direction changes} = (\text{number of runs}) - 1$$

For **exactly 4 direction changes**, I need exactly **5 runs**.

## Counting the Paths

Since runs must alternate R, U, R, U, ..., with 5 runs there are two cases:

**Case 1: R, U, R, U, R** — three R-runs and two U-runs

Distribute 8 R's into 3 positive parts, and 8 U's into 2 positive parts:
- Compositions of 8 into 3 positive parts: $\binom{8-1}{3-1} = \binom{7}{2} = 21$
- Compositions of 8 into 2 positive parts: $\binom{8-1}{2-1} = \binom{7}{1} = 7$

$$21 \times 7 = 147$$

**Case 2: U, R, U, R, U** — three U-runs and two R-runs

By symmetry this also gives:
$$21 \times 7 = 147$$

## Total

$$147 + 147 = 294$$

ANSWER: 294