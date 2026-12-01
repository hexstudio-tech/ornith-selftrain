## Setting Up the Problem

A path of length 16 on an $8\times 8$ grid consists of **8 moves right (R)** and **8 moves up (U)**. 

A *change of direction* occurs whenever two consecutive moves differ. If the path is divided into **blocks** (maximal runs of the same direction), then:

$$\text{number of direction changes} = \text{number of blocks} - 1$$

For **exactly 4 changes**, we need exactly **5 blocks**, which must alternate between R and U.

## Two Possible Patterns

With 5 alternating blocks, the path either starts with R or starts with U:

**Pattern 1: R U R U R** (three R-blocks, two U-blocks)

**Pattern 2: U R U R U** (three U-blocks, two R-blocks)

Each block must contain at least 1 move.

## Counting Pattern 1: R U R U R

I need to split the 8 R's into 3 nonzero blocks and the 8 U's into 2 nonzero blocks.

Using the composition formula (number of ways to write $n$ as an ordered sum of $k$ positive integers is $\binom{n-1}{k-1}$):

- R's into 3 blocks: $\binom{8-1}{3-1} = \binom{7}{2} = 21$
- U's into 2 blocks: $\binom{8-1}{2-1} = \binom{7}{1} = 7$

$$\text{Pattern 1 total} = 21 \times 7 = 147$$

## Counting Pattern 2: U R U R U

By symmetry:

- U's into 3 blocks: $\binom{7}{2} = 21$
- R's into 2 blocks: $\binom{7}{1} = 7$

$$\text{Pattern 2 total} = 21 \times 7 = 147$$

## Total

$$147 + 147 = 294$$

ANSWER: 294