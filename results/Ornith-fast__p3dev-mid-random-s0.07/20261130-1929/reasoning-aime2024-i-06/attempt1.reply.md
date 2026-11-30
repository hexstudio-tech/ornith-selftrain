## Setting Up the Problem

A path of length 16 from the lower-left to upper-right corner on an $8\times 8$ grid consists of **8 moves right (R)** and **8 moves up (U)**.

The path can be described as a sequence of R's and U's. A **direction change** occurs whenever the move switches from R to U (or U to R).

**Key insight:** If the path is broken into "runs" of consecutive identical moves, then:
$$\text{number of direction changes} = \text{number of runs} - 1$$

Changing direction exactly **4 times** means the path has exactly **5 runs**.

## Counting the Runs

Since runs alternate between R and U, 5 runs must be either:
- **R U R U R** → 3 R-runs and 2 U-runs
- **U R U R U** → 2 R-runs and 3 U-runs

Each run must contain at least 1 move. Using the **stars and bars** method, the number of ways to split $n$ identical moves into $k$ positive runs is $\binom{n-1}{k-1}$.

**Case 1: R U R U R** (3 R-runs, 2 U-runs)
$$\binom{8-1}{3-1}\cdot\binom{8-1}{2-1} = \binom{7}{2}\cdot\binom{7}{1} = 21 \cdot 7 = 147$$

**Case 2: U R U R U** (2 R-runs, 3 U-runs)
$$\binom{8-1}{2-1}\cdot\binom{8-1}{3-1} = \binom{7}{1}\cdot\binom{7}{2} = 7 \cdot 21 = 147$$

## Total

$$147 + 147 = 294$$

ANSWER: 294