## Setting Up the Problem

A path on the grid is a sequence of moves: **R** (right) and **U** (up). To go from the lower-left to the upper-right of an 8×8 grid, we need **8 R's and 8 U's** (total length 16).

**Key idea:** Group the path into *runs* — maximal blocks of identical moves. If a path has $k$ runs, it changes direction exactly $k-1$ times.

**Changing direction exactly 4 times ⟺ 5 runs.**

## Analyzing the Two Cases

**Case 1: Pattern R U R U R**
$$R^{a_1}\,U^{b_1}\,R^{a_2}\,U^{b_2}\,R^{a_3}$$
- R's: $a_1 + a_2 + a_3 = 8$, each $\geq 1$
- U's: $b_1 + b_2 = 8$, each $\geq 1$

$$\binom{7}{2} \times \binom{7}{1} = 21 \times 7 = 147$$

**Case 2: Pattern U R U R U**
$$U^{a_1}\,R^{b_1}\,U^{a_2}\,R^{b_2}\,U^{a_3}$$
- U's: $a_1 + a_2 + a_3 = 8$
- R's: $b_1 + b_2 = 8$

$$\binom{7}{2} \times \binom{7}{1} = 21 \times 7 = 147$$

## Verification

Check a sample path: $RR\,UUUU\,RRR\,UUUU\,RRR$
- R count: $2+3+3 = 8$ ✓
- U count: $4+4 = 8$ ✓  
- Direction changes: RR→U, U→R, R→U, U→R = **4 changes** ✓

## Total

$$147 + 147 = 294$$

ANSWER: 294