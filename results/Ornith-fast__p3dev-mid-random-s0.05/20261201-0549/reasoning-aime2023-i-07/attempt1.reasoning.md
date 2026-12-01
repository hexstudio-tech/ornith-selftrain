We need to find positive integers $n < 1000$ such that the remainders when $n$ is divided by 2, 3, 4, 5, 6 are all distinct.

Let me denote:
- $r_2 = n \mod 2$
- $r_3 = n \mod 3$
- $r_4 = n \mod 4$
- $r_5 = n \mod 5$
- $r_6 = n \mod 6$

These five remainders must be distinct.

Note $r_2 \in \{0, 1\}$, $r_3 \in \{0,1,2\}$, $r_4 \in \{0,1,2,3\}$, $r_5 \in \{0,1,2,3,4\}$, $r_6 \in \{0,1,2,3,4,5\}$.

First, note that $r_2 = n \mod 2$ and $r_6 = n \mod 6$. Since $n \mod 6 \mod 2 = n \mod 2$, we have $r_6 \equiv r_2 \pmod 2$. Actually $r_2 = r_6 \mod 2$.

For $r_2$ and $r_6$ to be distinct, we need... well $r_2 \in \{0,1\}$ and $r_6 \in \{0,...,5\}$. Since $r_6 \equiv r_2 \pmod 2$, if $r_6$ is even then $r_2 = 0$, if $r_6$ is odd then $r_2 = 1$.

For $r_2 \neq r_6$: if $r_6$ is even, $r_2 = 0$, so we need $r_6 \neq 0$, i.e., $r_6 \in \{2, 4\}$. If $r_6$ is odd, $r_2 = 1$, so we need $r_6 \neq 1$, i.e., $r_6 \in \{3, 5\}$.

So $r_6 \in \{2, 3, 4, 5\}$.

Similarly, $r_4 = n \mod 4$ and $r_2 = n \mod 2 = r_4 \mod 2$. For $r_2 \neq r_4$: if $r_4$ even, $r_2 = 0$, need $r_4 \neq 0$, so $r_4 \in \{2\}$ (since $r_4 \in \{0,1,2,3\}$, even ones are 0,2). If $r_4$ odd, $r_2 = 1$, need $r_4 \neq 1$, so $r_4 = 3$.

So $r_4 \in \{2, 3\}$.

Hmm wait, let me reconsider. We need all five distinct. Let me think about the constraint more carefully.

Let me use CRT. The moduli are 2, 3, 4, 5, 6. The LCM is 60. So the pattern repeats every 60.

Actually, let's just think of $n \mod 60$. The remainders $r_2, r_3, r_4, r_5, r_6$ are determined by $n \mod 60$. We need to count $n \in \{1, ..., 999\}$ (well, positive integers less than 1000, so $1 \le n \le 999$) with the distinctness property.

Actually let me just enumerate $n \mod 60$ from 0 to 59 and find which ones work, then count.

Wait, but we need positive integers, and $n=0$ gives all remainders 0, not distinct. Let me just compute for $n = 0$ to $59$ and then figure out the count in $1$ to $999$.

Let me set up. For each $n$ from 0 to 59:
- $r_2 = n \mod 2$
- $r_3 = n \mod 3$
- $r_4 = n \mod 4$
- $r_5 = n \mod 5$
- $r_6 = n \mod 6$

Check if all 5 are distinct.

Let me think about constraints. We established $r_4 \in \{2, 3\}$ and $r_6 \in \{2,3,4,5\}$.

Also $r_2 = r_4 \mod 2$. If $r_4 = 2$, $r_2 = 0$. If $r_4 = 3$, $r_2 = 1$.

Case $r_4 = 2$: $r_2 = 0$. Then $r_6$ is even (since $r_6 \equiv r_2 = 0$), and $r_6 \in \{2,4\}$ but $r_6 \neq r_4 = 2$, so $r_6 = 4$.
So $r_4 = 2, r_2 = 0, r_6 = 4$.
Now $r_3, r_5$ must be distinct from each other and from $\{0, 2, 4\}$.
$r_3 \in \{0,1,2\}$, distinct from 0, 2, so $r_3 = 1$.
$r_5 \in \{0,1,2,3,4\}$, distinct from 0,2,4,1, so $r_5 \in \{3\}$. So $r_5 = 3$.
So we need: $n \equiv 2 \pmod 4$, $n \equiv 0 \pmod 2$ (implied), $n \equiv 4 \pmod 6$, $n \equiv 1 \pmod 3$, $n \equiv 3 \pmod 5$.
$n \equiv 1 \pmod 3$ and $n \equiv 4 \pmod 6$: $4 \mod 3 = 1$. Good, consistent. $n \equiv 4 \pmod 6$ implies $n \equiv 1 \pmod 3$ and $n$ even.
$n \equiv 2 \pmod 4$ and $n$ even: $n \equiv 2 \pmod 4$ is consistent with even.
So constraints: $n \equiv 2 \pmod 4$, $n \equiv 4 \pmod 6$, $n \equiv 3 \pmod 5$.
$n \equiv 2 \pmod 4$ and $n \equiv 4 \pmod 6$: Let's solve. $n \equiv 2 \pmod 4$ means $n \in \{2, 6, 10, 14, 18, 22, ...\}$. $n \equiv 4 \pmod 6$ means $n \in \{4, 10, 16, 22, ...\}$. Common: $10, 22, ...$? Let's find LCM of 4 and 6 = 12. $n \equiv ? \pmod{12}$. $n \equiv 2 \pmod 4$: $n \in \{2,6,10\} \pmod{12}$. $n \equiv 4 \pmod 6$: $n \in \{4, 10\} \pmod{12}$. Intersection: $n \equiv 10 \pmod{12}$.
Then $n \equiv 10 \pmod{12}$ and $n \equiv 3 \pmod 5$. LCM(12,5) = 60. $n \equiv 10 \pmod{12}$: $n \in \{10, 22, 34, 46, 58\} \pmod{60}$. Which is $\equiv 3 \pmod 5$? $10 \mod 5 = 0$, $22 \mod 5 = 2$, $34 \mod 5 = 4$, $46 \mod 5 = 1$, $58 \mod 5 = 3$. So $n \equiv 58 \pmod{60}$.

So in Case $r_4 = 2$, we get $n \equiv 58 \pmod{60}$.

Let me verify $n = 58$: $r_2 = 0, r_3 = 58 \mod 3 = 1, r_4 = 58 \mod 4 = 2, r_5 = 58 \mod 5 = 3, r_6 = 58 \mod 6 = 4$. So remainders $\{0,1,2,3,4\}$, all distinct. 

Case $r_4 = 3$: $r_2 = 1$. Then $r_6$ is odd, $r_6 \in \{3, 5\}$, but $r_6 \neq r_4 = 3$, so $r_6 = 5$.
So $r_4 = 3, r_2 = 1, r_6 = 5$.
$r_3 \in \{0,1,2\}$ distinct from $1, 3, 5$: $r_3 \in \{0, 2\}$.
$r_5 \in \{0,1,2,3,4\}$ distinct from $1,3,5$ (5 not relevant): $r_5 \in \{0, 2, 4\}$.
Also $r_3 \neq r_5$.

Sub-case $r_3 = 0$: Then $n \equiv 0 \pmod 3$. Combined with $n \equiv 5 \pmod 6$ (odd and $\equiv 2 \pmod 3$)... wait $n \equiv 5 \pmod 6$ gives $n \equiv 2 \pmod 3$. But $r_3 = 0$ means $n \equiv 0 \pmod 3$. Contradiction! So $r_3 = 0$ is impossible when $r_6 = 5$.

Wait, $r_6 = 5$ means $n \equiv 5 \pmod 6$, so $n \equiv 5 \equiv 2 \pmod 3$. So $r_3 = 2$. So actually $r_3$ is forced to be 2, not a free choice.

Let me redo. $r_6 = 5 \Rightarrow n \equiv 5 \pmod 6 \Rightarrow n \equiv 2 \pmod 3 \Rightarrow r_3 = 2$.

So $r_3 = 2$. Then $r_5 \in \{0, 2, 4\}$ but $r_5 \neq 2$ (since $r_3 = 2$), so $r_5 \in \{0, 4\}$.

Constraints: $n \equiv 3 \pmod 4$, $n \equiv 5 \pmod 6$, $n \equiv 2 \pmod 3$ (implied by mod 6), $n \equiv 0$ or $4 \pmod 5$.

$n \equiv 3 \pmod 4$ and $n \equiv 5 \pmod 6$: LCM(4,6) = 12. $n \equiv 3 \pmod 4$: $n \in \{3, 7, 11\} \pmod{12}$. $n \equiv 5 \pmod 6$: $n \in \{5, 11\} \pmod{12}$. Intersection: $n \equiv 11 \pmod{12}$.
Then $n \equiv 11 \pmod{12}$ and ($n \equiv 0 \pmod 5$ or $n \equiv 4 \pmod 5$).
$n \equiv 11 \pmod{12}$: $n \in \{11, 23, 35, 47, 59\} \pmod{60}$.
- $11 \mod 5 = 1$
- $23 \mod 5 = 3$
- $35 \mod 5 = 0$ ✓
- $47 \mod 5 = 2$
- $59 \mod 5 = 4$ ✓
So $n \equiv 35 \pmod{60}$ or $n \equiv 59 \pmod{60}$.

Let me verify $n = 35$: $r_2 = 1, r_3 = 2, r_4 = 3, r_5 = 0, r_6 = 5$. Remainders $\{1,2,3,0,5\}$, distinct. 

$n = 59$: $r_2 = 1, r_3 = 59 \mod 3 = 2, r_4 = 59 \mod 4 = 3, r_5 = 59 \mod 5 = 4, r_6 = 59 \mod 6 = 5$. Remainders $\{1,2,3,4,5\}$, distinct. 

So the solutions mod 60 are $n \equiv 35, 58, 59 \pmod{60}$.

Wait, let me double check I haven't missed cases. The analysis: $r_4 \in \{2,3\}$ is forced. In each case we derived unique forced values. So there are exactly 3 residues mod 60.

Hold on, let me re-examine whether $r_4$ could be something else. $r_2 = r_4 \bmod 2$ and $r_2 \neq r_4$. $r_2 \in \{0,1\}$. If $r_4 = 0$: $r_2 = 0 = r_4$, not distinct. $r_4 = 1$: $r_2 = 1 = r_4$, not distinct. $r_4 = 2$: $r_2 = 0 \neq 2$, OK. $r_4 = 3$: $r_2 = 1 \neq 3$, OK. So indeed $r_4 \in \{2, 3\}$. Good.

So there are exactly 3 residues mod 60: 35, 58, 59.

Now count positive integers $n$ with $1 \le n \le 999$ (less than 1000) such that $n \equiv 35, 58, 59 \pmod{60}$.

$999 = 60 \times 16 + 39$. So $60 \times 16 = 960$, and $960 + 39 = 999$. So there are 16 full cycles (n from 1 to 960 covers residues... let me think).

Let me count residues in range $[1, 999]$.

For residue 35: $n = 35, 95, 155, ..., 35 + 60k$. Largest $\le 999$: $35 + 60k \le 999 \Rightarrow 60k \le 964 \Rightarrow k \le 16.06$, so $k = 0, ..., 16$, that's 17 values. (k=16: $35 + 960 = 995 \le 999$. ✓)

For residue 58: $n = 58, 118, ..., 58 + 60k \le 999 \Rightarrow 60k \le 941 \Rightarrow k \le 15.68$, so $k = 0, ..., 15$, that's 16 values. (k=15: $58 + 900 = 958 \le 999$. k=16 would be 1018 > 999.)

For residue 59: $n = 59, 119, ..., 59 + 60k \le 999 \Rightarrow 60k \le 940 \Rightarrow k \le 15.67$, so $k = 0, ..., 15$, that's 16 values. (k=15: $59 + 900 = 959$.)

Total: $17 + 16 + 16 = 49$.

Wait, let me double-check the count. $n$ ranges over positive integers less than 1000, i.e., $1 \le n \le 999$.

Residues mod 60 that work: 35, 58, 59.

Count of $n \in [1,999]$ with $n \equiv r \pmod{60}$:

Number of integers in $[1, 999]$ congruent to $r$ mod 60.

General formula: number of $n$ with $1 \le n \le N$ and $n \equiv r \pmod m$ where $0 \le r < m$. It's $\lfloor (N - r)/m \rfloor + 1$ if $r \ge 1$ and $r \le N$... let me just be careful.

For $r = 35$: smallest positive is 35, then 95, ... The values are $35 + 60k$ for $k \ge 0$. We need $35 + 60k \le 999$. $k \le (999-35)/60 = 964/60 = 16.066$. So $k \in \{0,...,16\}$, count 17.

For $r = 58$: $58 + 60k \le 999$, $k \le (999-58)/60 = 941/60 = 15.683$. $k \in \{0,...,15\}$, count 16.

For $r = 59$: $59 + 60k \le 999$, $k \le (999-59)/60 = 940/60 = 15.667$. $k \in \{0,...,15\}$, count 16.

Total = 17 + 16 + 16 = 49.

Hmm, let me reconsider whether the problem means "less than 1000" as $n \le 999$. Yes.

So the answer is 49.

But wait, let me double-check by re-examining the residues. Let me verify there are no other solutions by checking a few values.

Actually, let me reconsider. I want to make sure I've correctly identified all residues. Let me just brute-force think through $n = 0$ to $59$ mentally for the ones I found: 35, 58, 59. Let me verify a couple others are not solutions.

$n = 0$: all 0, no.
Let me spot check $n=1$: $r_2=1, r_3=1$ — not distinct (1=1). No.
$n=2$: $r_2=0, r_3=2, r_4=2$ — 2=2. No.
$n=3$: $r_2=1, r_3=0, r_4=3, r_5=3$ — 3=3. No.
$n=4$: $r_2=0, r_3=1, r_4=0$ — 0=0. No.

OK the pattern seems consistent with constraints.

Let me just re-verify the three solutions once more and also make sure I count correctly.

Actually, let me reconsider the problem. It says remainders when divided by 2, 3, 4, 5, 6 are distinct. I've been assuming that. Good.

So the answer is 49.

Hmm wait, let me reconsider. Let me re-examine whether I need $n$ to be a positive integer. The problem says "positive integer $n$". And "less than 1000". So $1 \le n \le 999$. Good.

Let me recount to be safe.

The three residues mod 60 are 35, 58, 59.

In one full period of 60 (say 1 to 60), there are exactly 3 solutions: 35, 58, 59. Actually 1 to 60: 35, 58, 59. Yes 3.

From 1 to 960, there are $960/60 = 16$ full periods, so $16 \times 3 = 48$ solutions.

From 961 to 999, we check residues: $961 \equiv 1 \pmod{60}$ (since $960 \equiv 0$). So 961 to 999 corresponds to residues 1 to 39. Among our residues {35, 58, 59}, only 35 is in [1, 39]. So $n = 995$ (which is $960 + 35$) is a solution. That's 1 more.

Total: 48 + 1 = 49.

Great, consistent. Answer: 49.

Let me just double-check $961 \equiv 1$: $961 - 960 = 1$, $960 = 16 \times 60$. Yes. So $960 + r \equiv r$. For $r = 35$: $995$. $995 \le 999$. ✓. For $r = 58$: $1018 > 999$. For $r = 59$: $1019 > 999$. So only 995. Good.

So total 49.

Actually, let me re-verify my derivation of residues more carefully by checking all constraints once more, because I want to be sure.

We need $r_2, r_3, r_4, r_5, r_6$ all distinct.

Key relations:
- $r_2 \equiv r_4 \pmod 2$ (since $n \bmod 2 = (n \bmod 4) \bmod 2$)
- $r_2 \equiv r_6 \pmod 2$ (since $n \bmod 2 = (n \bmod 6) \bmod 2$)
- $r_3 \equiv r_6 \pmod 3$ (since $n \bmod 3 = (n \bmod 6) \bmod 3$)
- $r_2 \equiv r_3$? Not necessarily.

From $r_2 \equiv r_4 \pmod 2$ and distinct: $r_4 \in \{2,3\}$ as shown.

From $r_2 \equiv r_6 \pmod 2$ and distinct: $r_6 \in \{2,3,4,5\}$.

Now combine with $r_3 \equiv r_6 \pmod 3$.

Case A: $r_4 = 2 \Rightarrow r_2 = 0$. Then $r_6$ even and $\ne 0$ (distinct from $r_2$) and $\ne r_4=2$, so $r_6 \in \{4\}$ (even values in {2,3,4,5} are 2,4; exclude 2). Wait also need $r_6 \ne r_2 = 0$, which 4 satisfies. So $r_6 = 4$.
Then $r_3 \equiv r_6 = 4 \equiv 1 \pmod 3$, so $r_3 = 1$.
$r_5$ distinct from $\{0,1,2,4\}$ (which are $r_2=0, r_3=1, r_4=2, r_6=4$), and $r_5 \in \{0,1,2,3,4\}$, so $r_5 = 3$.
Unique: $(r_2,r_3,r_4,r_5,r_6) = (0,1,2,3,4)$.
CRT: $n \equiv 0 \pmod 2, \equiv 1 \pmod 3, \equiv 2 \pmod 4, \equiv 3 \pmod 5, \equiv 4 \pmod 6$.
This gives $n \equiv 58 \pmod{60}$ (computed above).

Case B: $r_4 = 3 \Rightarrow r_2 = 1$. Then $r_6$ odd and $\ne 1$, so $r_6 \in \{3,5\}$; exclude $r_4 = 3$, so $r_6 = 5$.
$r_3 \equiv r_6 = 5 \equiv 2 \pmod 3$, so $r_3 = 2$.
$r_5$ distinct from $\{1,2,3,5\}$ ($r_2=1, r_3=2, r_4=3, r_6=5$), $r_5 \in \{0,1,2,3,4\}$, so $r_5 \in \{0, 4\}$.
Two sub-cases:
- $r_5 = 0$: $(r_2,...,r_6) = (1,2,3,0,5)$. CRT: $n \equiv 1 \pmod 2, \equiv 2 \pmod 3, \equiv 3 \pmod 4, \equiv 0 \pmod 5, \equiv 5 \pmod 6$. Gives $n \equiv 35 \pmod{60}$.
- $r_5 = 4$: $(1,2,3,4,5)$. CRT gives $n \equiv 59 \pmod{60}$.

So three residues: 35, 58, 59. Confirmed.

Answer: 49.

Let me just double-check the CRT computations.

Case A: $n \equiv 58 \pmod{60}$.
$58 \bmod 2 = 0$ ✓ ($r_2=0$)
$58 \bmod 3 = 58 - 57 = 1$ ✓ ($r_3=1$)
$58 \bmod 4 = 58 - 56 = 2$ ✓ ($r_4=2$)
$58 \bmod 5 = 58 - 55 = 3$ ✓ ($r_5=3$)
$58 \bmod 6 = 58 - 54 = 4$ ✓ ($r_6=4$)
All distinct {0,1,2,3,4}. 

Case B1: $n \equiv 35 \pmod{60}$.
$35 \bmod 2 = 1$ ✓
$35 \bmod 3 = 2$ ✓
$35 \bmod 4 = 3$ ✓
$35 \bmod 5 = 0$ ✓
$35 \bmod 6 = 5$ ✓
All distinct {1,2,3,0,5}. 

Case B2: $n \equiv 59 \pmod{60}$.
$59 \bmod 2 = 1$ ✓
$59 \bmod 3 = 2$ ✓
$59 \bmod 4 = 3$ ✓
$59 \bmod 5 = 4$ ✓
$59 \bmod 6 = 5$ ✓
All distinct {1,2,3,4,5}. 

All confirmed. Answer is 49.