We need positive integers $n$ where the remainders when divided by 2, 3, 4, 5, 6 are all distinct.

Let me denote:
- $r_2 = n \mod 2$
- $r_3 = n \mod 3$
- $r_4 = n \mod 4$
- $r_5 = n \mod 5$
- $r_6 = n \mod 6$

These must all be distinct.

Constraints on ranges:
- $r_2 \in \{0, 1\}$
- $r_3 \in \{0, 1, 2\}$
- $r_4 \in \{0, 1, 2, 3\}$
- $r_5 \in \{0, 1, 2, 3, 4\}$
- $r_6 \in \{0, 1, 2, 3, 4, 5\}$

We need 5 distinct values.

Key observations:
- $r_2 = n \mod 2$. Note $r_4 \mod 2 = r_2$ and $r_6 \mod 2 = r_2$.
- $r_3 = n \mod 3$, and $r_6 \mod 3 = r_3$.

So $r_6 \equiv r_2 \pmod 2$ and $r_6 \equiv r_3 \pmod 3$.

Let me think about the value of $n \mod \text{lcm}(2,3,4,5,6) = \text{lcm}$.

lcm(2,3,4,5,6): 
- 2 = 2
- 3 = 3
- 4 = 2²
- 5 = 5
- 6 = 2·3
lcm = 2²·3·5 = 60.

So the pattern repeats every 60. Let me find all residues mod 60 that work, then count.

Let me just enumerate. $n$ from 1 to 60 (residues 0-59, but n=60 corresponds to 0).

Actually let me think about constraints more cleverly.

$r_2 \in \{0,1\}$.

Case A: $r_2 = 0$ (n even).
Then $r_4 \in \{0, 2\}$ (even, since $r_4 \equiv r_2 = 0 \pmod 2$).
$r_6 \in \{0, 2, 4\}$ (even).

Case B: $r_2 = 1$ (n odd).
Then $r_4 \in \{1, 3\}$.
$r_6 \in \{1, 3, 5\}$.

Also $r_3 \in \{0,1,2\}$ and $r_6 \equiv r_3 \pmod 3$.
And $r_5 \in \{0,1,2,3,4\}$.

Let me handle Case A: $r_2 = 0$.

$r_4 \in \{0, 2\}$, $r_6 \in \{0,2,4\}$, $r_3 \in \{0,1,2\}$, $r_5 \in \{0,1,2,3,4\}$.

Constraints:
- All 5 distinct.
- $r_6 \equiv r_3 \pmod 3$.

Let's figure out possible $r_6$ and $r_3$ pairs.

$r_6 \in \{0,2,4\}$, $r_3 \in \{0,1,2\}$ with $r_6 \equiv r_3 \pmod 3$.

- $r_6 = 0$: $r_3 \equiv 0 \pmod 3 \Rightarrow r_3 = 0$.
- $r_6 = 2$: $r_3 \equiv 2 \pmod 3 \Rightarrow r_3 = 2$.
- $r_6 = 4$: $r_3 \equiv 1 \pmod 3 \Rightarrow r_3 = 1$.

So three sub-cases:

Sub-case A1: $r_6 = 0, r_3 = 0$. Then $r_2 = 0$. But $r_2 = r_6 = 0$ — not distinct! Since $r_2 = 0$ and $r_6 = 0$ collide. So invalid.

Wait, $r_2 = 0$ always in case A. So $r_6 \ne 0$ and $r_4 \ne 0$ and $r_3 \ne 0$ and $r_5 \ne 0$.

Sub-case A1: $r_6=0$ invalid because $r_2=0$.

Sub-case A2: $r_6 = 2, r_3 = 2$. But $r_6 = 2 = r_3$? $r_3 = 2$, $r_6 = 2$ collide. Invalid.

Sub-case A3: $r_6 = 4, r_3 = 1$. 
Now $r_2 = 0$, $r_3 = 1$, $r_6 = 4$.
$r_4 \in \{0, 2\}$ but must differ from $\{0,1,4\}$. $r_4 = 0$ collides with $r_2=0$. So $r_4 = 2$.
Now used: $\{0, 1, 4, 2\}$. $r_5 \in \{0,1,2,3,4\}$, must differ. Available: 3. So $r_5 = 3$.

Check: $r_2=0, r_3=1, r_4=2, r_5=3, r_6=4$. All distinct! 

So Case A gives: $r_2=0, r_3=1, r_4=2, r_5=3, r_6=4$.

Now solve via CRT mod 60.
$n \equiv 0 \pmod 2$
$n \equiv 1 \pmod 3$
$n \equiv 2 \pmod 4$
$n \equiv 3 \pmod 5$
$n \equiv 4 \pmod 6$

From $n \equiv 2 \pmod 4$ and $n \equiv 4 \pmod 6$.
$n \equiv 2 \pmod 4$: n = 2,6,10,14,...
$n \equiv 4 \pmod 6$: n = 4,10,16,...

Let me solve. 
$n \equiv 2 \pmod 4$
$n \equiv 4 \pmod 6$

$n = 4k + 2$. Then $4k+2 \equiv 4 \pmod 6 \Rightarrow 4k \equiv 2 \pmod 6 \Rightarrow 2k \equiv 1 \pmod 3 \Rightarrow k \equiv 2 \pmod 3$. So $k = 3m+2$, $n = 4(3m+2)+2 = 12m + 10$. So $n \equiv 10 \pmod{12}$.

Check: $10 \mod 4 = 2$ ✓, $10 \mod 6 = 4$ ✓.

Now $n \equiv 10 \pmod{12}$, $n \equiv 3 \pmod 5$, $n \equiv 1 \pmod 3$.

$n \equiv 10 \pmod{12}$ means $n \equiv 10 \equiv 1 \pmod 3$ (since 10 mod 3 = 1) and $n \equiv 2 \pmod 4$. Good, $n \equiv 1 \pmod 3$ is already satisfied.

Now $n \equiv 3 \pmod 5$ and $n \equiv 10 \pmod{12}$.
$n = 12k + 10$. $12k + 10 \equiv 3 \pmod 5 \Rightarrow 2k + 0 \equiv 3 \pmod 5 \Rightarrow 2k \equiv 3 \pmod 5 \Rightarrow k \equiv 3 \cdot 3 = 9 \equiv 4 \pmod 5$ (since $2^{-1} = 3$). So $k = 5m + 4$, $n = 12(5m+4)+10 = 60m + 48 + 10 = 60m + 58$.

So $n \equiv 58 \pmod{60}$.

Check: $58 \mod 2 = 0$ ✓, $58 \mod 3 = 1$ (57/3=19, remainder 1) ✓, $58 \mod 4 = 2$ ✓, $58 \mod 5 = 3$ ✓, $58 \mod 6 = 4$ (54+4) ✓. 

So Case A gives $n \equiv 58 \pmod{60}$.

Now Case B: $r_2 = 1$.
$r_4 \in \{1, 3\}$, $r_6 \in \{1,3,5\}$, $r_3 \in \{0,1,2\}$, $r_5 \in \{0,1,2,3,4\}$.
$r_2 = 1$ always. So all others $\ne 1$.

$r_6 \equiv r_3 \pmod 3$.
- $r_6 = 1$: $r_3 \equiv 1 \pmod 3 \Rightarrow r_3 = 1$. But $r_3 = 1 = r_2$. Invalid.
- $r_6 = 3$: $r_3 \equiv 0 \pmod 3 \Rightarrow r_3 = 0$.
- $r_6 = 5$: $r_3 \equiv 2 \pmod 3 \Rightarrow r_3 = 2$.

Sub-case B2: $r_6 = 3, r_3 = 0$.
$r_2 = 1$, $r_3 = 0$, $r_6 = 3$.
$r_4 \in \{1,3\}$, differ from $\{1,0,3\}$. $r_4 = 1$ collides, $r_4 = 3$ collides. Invalid!

Sub-case B3: $r_6 = 5, r_3 = 2$.
$r_2 = 1$, $r_3 = 2$, $r_6 = 5$.
$r_4 \in \{1, 3\}$, differ from $\{1,2,5\}$. $r_4 = 1$ collides. So $r_4 = 3$.
Used: $\{1,2,5,3\}$. $r_5 \in \{0,1,2,3,4\}$, differ. Available: 0, 4.

Two options:
B3a: $r_5 = 0$.
$r_2=1, r_3=2, r_4=3, r_5=0, r_6=5$. All distinct? {1,2,3,0,5} ✓.

B3b: $r_5 = 4$.
$r_2=1, r_3=2, r_4=3, r_5=4, r_6=5$. Distinct? {1,2,3,4,5} ✓.

Now solve B3a.
$n \equiv 1 \pmod 2$
$n \equiv 2 \pmod 3$
$n \equiv 3 \pmod 4$
$n \equiv 0 \pmod 5$
$n \equiv 5 \pmod 6$

$n \equiv 3 \pmod 4$ and $n \equiv 5 \pmod 6$.
$n = 4k+3$. $4k+3 \equiv 5 \pmod 6 \Rightarrow 4k \equiv 2 \pmod 6 \Rightarrow 2k \equiv 1 \pmod 3 \Rightarrow k \equiv 2 \pmod 3$. $k = 3m+2$, $n = 4(3m+2)+3 = 12m + 11$. So $n \equiv 11 \pmod{12}$.
Check: $11 \mod 4 = 3$ ✓, $11 \mod 6 = 5$ ✓. Also $11 \mod 2 = 1$ ✓, $11 \mod 3 = 2$ ✓.

Now $n \equiv 11 \pmod{12}$ and $n \equiv 0 \pmod 5$.
$n = 12k + 11$. $12k + 11 \equiv 0 \pmod 5 \Rightarrow 2k + 1 \equiv 0 \pmod 5 \Rightarrow 2k \equiv 4 \pmod 5 \Rightarrow k \equiv 2 \pmod 5$ (since $2^{-1}=3$, $k \equiv 3\cdot4=12\equiv2$). $k = 5m+2$, $n = 12(5m+2)+11 = 60m + 24 + 11 = 60m + 35$.

So B3a: $n \equiv 35 \pmod{60}$.

Check: $35 \mod 2 = 1$ ✓, $35 \mod 3 = 2$ ✓, $35 \mod 4 = 3$ ✓, $35 \mod 5 = 0$ ✓, $35 \mod 6 = 5$ ✓.

Now B3b.
$n \equiv 1 \pmod 2$
$n \equiv 2 \pmod 3$
$n \equiv 3 \pmod 4$
$n \equiv 4 \pmod 5$
$n \equiv 5 \pmod 6$

$n \equiv 3 \pmod 4$, $n \equiv 5 \pmod 6$: from above $n \equiv 11 \pmod{12}$.
$n \equiv 4 \pmod 5$.
$n = 12k + 11$. $12k + 11 \equiv 4 \pmod 5 \Rightarrow 2k + 1 \equiv 4 \pmod 5 \Rightarrow 2k \equiv 3 \pmod 5 \Rightarrow k \equiv 3 \cdot 3 = 9 \equiv 4 \pmod 5$. $k = 5m+4$, $n = 12(5m+4)+11 = 60m + 48 + 11 = 60m + 59$.

So B3b: $n \equiv 59 \pmod{60}$.

Check: $59 \mod 2 = 1$ ✓, $59 \mod 3 = 2$ ✓, $59 \mod 4 = 3$ ✓, $59 \mod 5 = 4$ ✓, $59 \mod 6 = 5$ ✓.

So we have three solutions mod 60: 35, 58, 59.

Wait, let me double check I haven't missed any cases. Let me re-examine.

Actually, let me reconsider. I need to be careful and systematic. Let me re-derive.

We need $r_2, r_3, r_4, r_5, r_6$ all distinct.

Constraints:
- $r_2 \in \{0,1\}$
- $r_4 \equiv r_2 \pmod 2$
- $r_6 \equiv r_2 \pmod 2$
- $r_6 \equiv r_3 \pmod 3$

Case A: $r_2 = 0$.
$r_4 \in \{0,2\}$, $r_6 \in \{0,2,4\}$.
$r_3 \in \{0,1,2\}$, $r_6 \equiv r_3 \pmod 3$.
Options for $(r_6, r_3)$:
- (0,0): $r_2=0$ collides with $r_6$ and $r_3$. Invalid.
- (2,2): $r_6 = r_3 = 2$. Invalid.
- (4,1): valid so far. $r_2=0, r_3=1, r_6=4$.
  - $r_4$: from {0,2}, exclude {0,1,4}: $r_4=2$.
  - $r_5$: from {0,1,2,3,4}, exclude {0,1,4,2}: $r_5 = 3$.
  Solution: (0,1,2,3,4) → $n \equiv 58$.

Case B: $r_2 = 1$.
$r_4 \in \{1,3\}$, $r_6 \in \{1,3,5\}$.
Options for $(r_6, r_3)$:
- (1,1): $r_6 = r_3 = 1 = r_2$. Invalid.
- (3,0): $r_2=1, r_3=0, r_6=3$. $r_4$ from {1,3} exclude {1,0,3}: none. Invalid.
- (5,2): $r_2=1, r_3=2, r_6=5$. $r_4$ from {1,3} exclude {1,2,5}: $r_4=3$. $r_5$ from {0,1,2,3,4} exclude {1,2,5,3}: {0,4}.
  - $r_5=0$: (1,2,3,0,5) → $n \equiv 35$.
  - $r_5=4$: (1,2,3,4,5) → $n \equiv 59$.

Great, three solutions mod 60: 35, 58, 59.

Now count positive integers $< 1000$.

For each residue class $r$, count $n \in \{1, ..., 999\}$ with $n \equiv r \pmod{60}$.

Number of integers in $[1, 999]$ with $n \equiv r \pmod{60}$.

$999 = 60 \cdot 16 + 39$. So $60 \cdot 16 = 960$, remainder 39. So residues $0$ through $39$ appear 17 times (for $k=0..16$), residues $40$ through $59$ appear 16 times.

Wait let me be careful. $n = 60k + r$.

For residue 35: $n = 35, 95, ..., $ up to ≤ 999. Largest: $60k + 35 \le 999 \Rightarrow 60k \le 964 \Rightarrow k \le 16.06$, so $k = 0..16$, that's 17 values.

For residue 58: $60k + 58 \le 999 \Rightarrow 60k \le 941 \Rightarrow k \le 15.68$, so $k=0..15$, 16 values.

For residue 59: $60k + 59 \le 999 \Rightarrow 60k \le 940 \Rightarrow k \le 15.67$, so $k=0..15$, 16 values.

Total: 17 + 16 + 16 = 49.

Let me double-check the counts.

Residue 35: values 35, 95, 155, 215, 275, 335, 395, 455, 515, 575, 635, 695, 755, 815, 875, 935, 995. That's 17 values. ✓ (995 ≤ 999 ✓)

Residue 58: 58, 118, ..., 58 + 60·15 = 58+900 = 958. Next would be 1018 > 999. So k=0..15, 16 values.

Residue 59: 59, 119, ..., 59+900 = 959. 16 values.

Total 17+16+16 = 49.

Let me verify a few of the solutions actually work.

n=35:
35 mod 2 = 1
35 mod 3 = 2 (33+2)
35 mod 4 = 3 (32+3)
35 mod 5 = 0
35 mod 6 = 5 (30+5)
Remainders: 1,2,3,0,5. All distinct. ✓

n=58:
58 mod 2 = 0
58 mod 3 = 1 (57+1)
58 mod 4 = 2 (56+2)
58 mod 5 = 3 (55+3)
58 mod 6 = 4 (54+4)
Remainders: 0,1,2,3,4. Distinct ✓

n=59:
59 mod 2 = 1
59 mod 3 = 2 (57+2)
59 mod 4 = 3 (56+3)
59 mod 5 = 4 (55+4)
59 mod 6 = 5 (54+5)
Remainders: 1,2,3,4,5. Distinct ✓

Great.

Let me verify n=995:
995 mod 2 = 1
995 mod 3: 995 = 993+2, 993/3=331, so 2
995 mod 4: 995 = 992+3, 992/4=248, so 3
995 mod 5 = 0
995 mod 6: 995 = 990+5, so 5
Remainders: 1,2,3,0,5. Distinct ✓

So the answer is 49.

Actually, let me reconsider whether I've correctly identified all residues. Let me just brute-force think through all residues mod 60 quickly to be safe. Actually, my systematic approach is solid. But let me double check by considering the structure once more.

Actually, I'm confident. The answer is 49.

Wait, I should double-check the count of integers once more.

We want positive integers $n < 1000$, i.e., $1 \le n \le 999$.

Residue 35 mod 60: $n = 60k + 35$, $k \ge 0$. Need $60k + 35 \le 999$. $60k \le 964$. $k \le 16.0\overline{6}$. So $k \in \{0,...,16\}$: 17 values.

Residue 58 mod 60: $60k + 58 \le 999$, $60k \le 941$, $k \le 15.68$, $k \in \{0..15\}$: 16 values.

Residue 59 mod 60: $60k + 59 \le 999$, $60k \le 940$, $k \le 15.67$, $k \in \{0..15\}$: 16 values.

Total = 17 + 16 + 16 = 49.

The answer is 49.