## Setting Up the Problem

A path on the 8×8 grid consists of **8 R steps** (right) and **8 U steps** (up), for a total of 16 steps.

A **direction change** occurs whenever consecutive steps differ. If a path has $m$ "runs" (maximal blocks of identical steps), it has $m - 1$ direction changes.

**Exactly 4 direction changes ⟺ exactly 5 runs.**

## Two Cases

Since the runs alternate, I consider both starting letters.

**Case 1: R U R U R**

Let run lengths be $a, b, c, d, e \geq 1$:
- R steps: $a + c + e = 8$
- U steps: $b + d = 8$

**Case 2: U R U R U**

By symmetry (swap roles of R and U):
- U steps: $a + c + e = 8$
- R steps: $b + d = 8$

## Counting

**Solutions to $a + c + e = 8$** (three positive parts):
$$\binom{8-1}{3-1} = \binom{7}{2} = 21$$

**Solutions to $b + d = 8$** (two positive parts):
$$\binom{8-1}{2-1} = \binom{7}{1} = 7$$

Each case gives:
$$21 \times 7 = 147$$

## Total

$$147 + 147 = 294$$

ANSWER: 294