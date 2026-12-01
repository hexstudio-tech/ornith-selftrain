We need to find positive integers $n < 1000$ such that the remainders when $n$ is divided by 2, 3, 4, 5, 6 are all distinct.

Let me denote:
- $r_2 = n \mod 2$ (0 or 1)
- $r_3 = n \mod 3$ (0, 1, 2)
- $r_4 = n \mod 4$ (0, 1, 2, 3)
- $r_5 = n \mod 5$ (0, 1, 2, 3, 4)
- $r_6 = n \mod 6$ (0, 1, 2, 3, 4, 5)

These five remainders must be distinct.

Constraints:
- $r_2 \in \{0, 1\}$
- $r_3 \in \{0, 1, 2\}$
- $r_4 \in \{0, 1, 2, 3\}$
- $r_5 \in \{0, 1, 2, 3, 4\}$
- $r_6 \in \{0, 1, 2, 3, 4, 5\}$

We need all five distinct.

Note relationships:
- $r_2 = r_4 \mod 2$ (since $r_4 = n \mod 4$, and $n \mod 2 = r_4 \mod 2$)
- $r_6 = n \mod 6$, with $r_6 \mod 2 = r_2$ and $r_6 \mod 3 = r_3$.

Let me think systematically.

Since $r_2 \in \{0,1\}$, $r_3 \in \{0,1,2\}$, $r_4 \in \{0,1,2,3\}$, $r_5 \in \{0,1,2,3,4\}$, $r_6 \in \{0,1,2,3,4,5\}$.

All five distinct.

Let me use CRT. The modulus is lcm(2,3,4,5,6) = 60. So the pattern repeats every 60.

Let me just enumerate $n$ from 1 to 60 and find those satisfying the condition, then count how many per period, then multiply.

Actually let me just compute for each $n$ from 1 to 60.

For each $n$, compute remainders.

Let me make a table.

n, n%2, n%3, n%4, n%5, n%6, distinct?

n=1: 1,1,1,1,1 — no
n=2: 0,2,2,2,2 — no
n=3: 1,0,3,3,3 — no
n=4: 0,1,0,4,4 — r2=0,r3=1,r4=0 — duplicate 0 — no
n=5: 1,2,1,0,5 — r2=1,r3=2,r4=1 dup — no
n=6: 0,0,2,1,0 — dup — no
n=7: 1,1,3,2,1 — dup — no
n=8: 0,2,0,3,2 — dup — no
n=9: 1,0,1,4,3 — dup — no
n=10: 0,1,2,0,4 — dup (0) — no
n=11: 1,2,3,1,5 — r2=1,r3=2,r4=3,r5=1 dup — no
n=12: 0,0,0,2,0 — no
n=13: 1,1,1,3,1 — no
n=14: 0,2,2,4,2 — no
n=15: 1,0,3,0,3 — no
n=16: 0,1,0,1,4 — no
n=17: 1,2,1,2,5 — no
n=18: 0,0,2,3,0 — no
n=19: 1,1,3,4,1 — no
n=20: 0,2,0,0,2 — no
n=21: 1,0,1,1,3 — no
n=22: 0,1,2,2,4 — no
n=23: 1,2,3,3,5 — r4=3,r5=3 dup — no
n=24: 0,0,0,4,0 — no
n=25: 1,1,1,0,1 — no
n=26: 0,2,2,1,2 — no
n=27: 1,0,3,2,3 — r3=0,r4=2,r6=3, r2=1, r5=2 — wait let me recompute.

n=27: 
27%2 = 1
27%3 = 0
27%4 = 3
27%5 = 2
27%6 = 3
r4=3, r6=3 dup — no

n=28:
28%2=0
28%3=1
28%4=0 — dup — no

n=29:
29%2=1
29%3=2
29%4=1 — dup — no

n=30:
0,0,2,0,0 — no

n=31:
1,1,3,1,1 — no

n=32:
0,2,0,2,2 — no

n=33:
1,0,1,3,3 — no

n=34:
0,1,2,4,4 — r5=4,r6=4 dup — no

n=35:
1,2,3,0,5 — r2=1,r3=2,r4=3,r5=0,r6=5 — all distinct! YES

n=36:
0,0,0,1,0 — no

n=37:
1,1,1,2,1 — no

n=38:
0,2,2,3,2 — no

n=39:
1,0,3,4,3 — r3=0,r4=3,r5=4,r6=3 — r4=3,r6=3 dup — no

n=40:
0,1,0,0,4 — no

n=41:
1,2,1,1,5 — no

n=42:
0,0,2,2,0 — no

n=43:
1,1,3,3,1 — no

n=44:
0,2,0,4,2 — no

n=45:
1,0,1,0,3 — no

n=46:
0,1,2,1,4 — r2=0,r3=1,r4=2,r5=1 dup — no

n=47:
1,2,3,2,5 — r3=2,r5=2 dup — no

n=48:
0,0,0,3,0 — no

n=49:
1,1,1,4,1 — no

n=50:
0,2,2,0,2 — no

n=51:
1,0,3,1,3 — no

n=52:
0,1,0,2,4 — r2=0,r3=1,r4=0 dup — no

n=53:
1,2,1,3,5 — r2=1,r3=2,r4=1 dup — no

n=54:
0,0,2,4,0 — no

n=55:
1,1,3,0,1 — no

n=56:
0,2,0,1,2 — r2=0,r3=2,r4=0 dup — no

n=57:
1,0,1,2,3 — r2=1,r3=0,r4=1 dup — no

n=58:
0,1,2,3,4 — r2=0,r3=1,r4=2,r5=3,r6=4 — all distinct! YES

n=59:
1,2,3,4,5 — all distinct! YES

n=60:
0,0,0,0,0 — no

So within 1-60, solutions are: 35, 58, 59.

Wait, let me double-check these.

n=35:
35%2 = 1
35%3 = 2 (33+2)
35%4 = 3 (32+3)
35%5 = 0
35%6 = 5 (30+5)
Remainders: 1,2,3,0,5 — distinct. ✓

n=58:
58%2 = 0
58%3 = 1 (57+1)
58%4 = 2 (56+2)
58%5 = 3 (55+3)
58%6 = 4 (54+4)
Remainders: 0,1,2,3,4 — distinct. ✓

n=59:
59%2 = 1
59%3 = 2 (57+2)
59%4 = 3 (57+3)
59%5 = 4 (55+4)
59%6 = 5 (54+5)
Remainders: 1,2,3,4,5 — distinct. ✓

So 3 solutions per period of 60.

Now count positive integers < 1000.

1000 = 60 * 16 + 40. 60*16 = 960. So n from 1 to 999.

Periods: 1-60, 61-120, ..., 

Number of full periods: floor(999/60) = 16 (since 16*60 = 960), remainder 39 (961 to 999).

Wait, 960 + 39 = 999. So n from 1 to 999.

In each full period of 60 consecutive integers, there are 3 solutions.

For periods covering 1-960: that's 16 periods, each with 3 solutions = 48.

Then n from 961 to 999, which corresponds to residues 1 to 39 (since 960 is divisible by 60, 961 ≡ 1 mod 60).

Residues 1 to 39: solutions are 35, 58, 59. Only 35 is in range 1-39.

So 1 solution in the remainder.

Total: 48 + 1 = 49.

Wait, let me verify the residues mapping. n=961 has same remainders as n=1. n=995 = 960+35 has same as 35. n=999 = 960+39 has same as 39.

So in 961-999, the solution is 995 (residue 35).

Total = 48 + 1 = 49.

Hmm wait, let me recount the periods.

Period 1: 1-60 (3 solutions: 35, 58, 59)
Period 2: 61-120 (3)
...
Period 16: 901-960 (3)

That's 16 periods × 3 = 48.

Then 961-999 (residues 1-39): only residue 35 → 1 solution (n=995).

Total = 49.

Let me double check there are exactly 3 solutions per period and I didn't miss any.

Let me re-examine all n from 1 to 60 more carefully, checking distinctness.

Actually, let me reconsider. I'll recompute each carefully.

n=1: r2=1, r3=1, r4=1, r5=1, r6=1. Not distinct.
n=2: 0,2,2,2,2. Not.
n=3: 1,0,3,3,3. Not.
n=4: 0,1,0,4,4. Not.
n=5: 1,2,1,0,5. r2=1,r4=1 dup. Not.
n=6: 0,0,2,1,0. Not.
n=7: 1,1,3,2,1. Not.
n=8: 0,2,0,3,2. r2=0,r4=0 dup. Not.
n=9: 1,0,1,4,3. r2=1,r4=1 dup. Not.
n=10: 0,1,2,0,4. r2=0,r5=0 dup. Not.
n=11: 1,2,3,1,5. r2=1,r5=1 dup. Not.
n=12: 0,0,0,2,0. Not.
n=13: 1,1,1,3,1. Not.
n=14: 0,2,2,4,2. Not.
n=15: 1,0,3,0,3. Not.
n=16: 0,1,0,1,4. Not.
n=17: 1,2,1,2,5. Not.
n=18: 0,0,2,3,0. Not.
n=19: 1,1,3,4,1. Not.
n=20: 0,2,0,0,2. Not.
n=21: 1,0,1,1,3. Not.
n=22: 0,1,2,2,4. r4=2,r5=2 dup. Not.
n=23: 1,2,3,3,5. r4=3,r5=3 dup. Not.
n=24: 0,0,0,4,0. Not.
n=25: 1,1,1,0,1. Not.
n=26: 0,2,2,1,2. r3=2,r6=2 dup. Not.
n=27: 1,0,3,2,3. r4=3,r6=3 dup. Not.
n=28: 0,1,0,3,4. r2=0,r4=0 dup. Not.
n=29: 1,2,1,4,5. r2=1,r4=1 dup. Not.
n=30: 0,0,2,1,0. Not.
n=31: 1,1,3,1,1. Not.
n=32: 0,2,0,2,2. Not.
n=33: 1,0,1,3,3. Not.
n=34: 0,1,2,4,4. r5=4,r6=4 dup. Not.
n=35: 1,2,3,0,5. Distinct! ✓
n=36: 0,0,2,1,0. Not.
n=37: 1,1,1,2,1. Not.
n=38: 0,2,2,3,2. Not.
n=39: 1,0,3,4,3. r4=3,r6=3 dup. Not.
n=40: 0,1,0,0,4. Not.
n=41: 1,2,1,1,5. Not.
n=42: 0,0,2,2,0. Not.
n=43: 1,1,3,3,1. Not.
n=44: 0,2,0,4,2. r3=2,r6=2 dup. Not.
n=45: 1,0,1,0,3. Not.
n=46: 0,1,2,1,4. r3=1,r5=1 dup. Not.
n=47: 1,2,3,2,5. r3=2,r5=2 dup. Not.
n=48: 0,0,0,3,0. Not.
n=49: 1,1,1,4,1. Not.
n=50: 0,2,2,0,2. Not.
n=51: 1,0,3,1,3. Not.
n=52: 0,1,0,2,4. r2=0,r4=0 dup. Not.
n=53: 1,2,1,3,5. r2=1,r4=1 dup. Not.
n=54: 0,0,2,4,0. Not.
n=55: 1,1,3,0,1. Not.
n=56: 0,2,0,1,2. r2=0,r4=0 dup. Not.
n=57: 1,0,1,2,3. r2=1,r4=1 dup. Not.
n=58: 0,1,2,3,4. Distinct! ✓
n=59: 1,2,3,4,5. Distinct! ✓
n=60: 0,0,0,0,0. Not.

Great, 3 solutions: 35, 58, 59.

Total = 48 + 1 = 49.

Actually, let me reconsider the counting of solutions from 961 to 999.

961 ≡ 1 (mod 60)
962 ≡ 2
...
960 + k ≡ k for k=1..39.

We need k ∈ {35, 58, 59} ∩ {1,...,39} = {35}.

So n = 960 + 35 = 995. One solution.

Total = 48 + 1 = 49.

Let me verify 16 full periods: 1-60 (1), ..., 901-960 (16). 16*60 = 960. Yes.

So 16*3 = 48, plus 1 = 49.

The answer is 49.