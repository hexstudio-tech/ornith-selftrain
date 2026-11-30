We need to find positive integers $n < 1000$ such that the remainders when $n$ is divided by 2, 3, 4, 5, 6 are all distinct.

Let me denote:
- $r_2 = n \mod 2$ (values 0 or 1)
- $r_3 = n \mod 3$ (values 0, 1, 2)
- $r_4 = n \mod 4$ (values 0, 1, 2, 3)
- $r_5 = n \mod 5$ (values 0, 1, 2, 3, 4)
- $r_6 = n \mod 6$ (values 0, 1, 2, 3, 4, 5)

We need all five remainders $r_2, r_3, r_4, r_5, r_6$ to be distinct.

There's a constraint: $r_2 = n \mod 2$ and $r_6 = n \mod 6$. Note that $r_6 \mod 2 = n \mod 2 = r_2$. So $r_2 \equiv r_6 \pmod 2$.

Also $r_4 = n \mod 4$, and $r_4 \mod 2 = n \mod 2 = r_2$. So $r_2 \equiv r_4 \pmod 2$.

And $r_3 = n \mod 3$, $r_6 = n \mod 6$, and $r_6 \mod 3 = n \mod 3 = r_3$. So $r_3 \equiv r_6 \pmod 3$.

Let me think about the parity. $r_2 \in \{0, 1\}$. $r_4 \in \{0,1,2,3\}$ with $r_4 \equiv r_2 \pmod 2$. $r_6 \in \{0,1,2,3,4,5\}$ with $r_6 \equiv r_2 \pmod 2$.

Case 1: $r_2 = 0$ (n even).
Then $r_4$ is even: $r_4 \in \{0, 2\}$.
$r_6$ is even: $r_6 \in \{0, 2, 4\}$.

Case 2: $r_2 = 1$ (n odd).
Then $r_4$ is odd: $r_4 \in \{1, 3\}$.
$r_6$ is odd: $r_6 \in \{1, 3, 5\}$.

Let me use CRT. The moduli 2,3,4,5,6. The LCM is... lcm(2,3,4,5,6) = 60. Actually since 4 and 6, 2, 3 are all divisors, lcm(4,3,5) = 60. So the pattern repeats every 60.

We need to find $n \mod 60$ such that all remainders are distinct. Then count within 1 to 999.

Let me just enumerate $n$ from 0 to 59 and check.

Actually, let me be systematic. For each $n$ from 0 to 59, compute $r_2, r_3, r_4, r_5, r_6$ and check distinctness.

Let me go through.

$n=0$: $r_2=0, r_3=0, ...$ not distinct.

Let me just compute for each $n$.

Actually let me think about constraints more cleverly.

We have 5 remainders that must be distinct. $r_2 \in \{0,1\}$.

Since $r_4 \equiv r_2 \pmod 2$ and $r_6 \equiv r_2 \pmod 2$, both $r_4$ and $r_6$ have the same parity as $r_2$.

Subcase $r_2 = 0$: $r_4, r_6$ even. $r_4 \in \{0,2\}$, $r_6 \in \{0,2,4\}$, and $r_4 \ne r_6$ (distinct). Also $r_2 = 0$ so $r_4 \ne 0$ means $r_4 = 2$. And $r_6 \ne 0$ means $r_6 \in \{2,4\}$, but $r_6 \ne r_4 = 2$, so $r_6 = 4$.

Wait, let me redo. If $r_2 = 0$:
- $r_4$ must be even and $\ne 0$ (since $r_2=0$), so $r_4 = 2$.
- $r_6$ must be even, $\ne 0$ (since $r_2=0$), $\ne 2$ (since $r_4=2$), so $r_6 = 4$.
- $r_3 \in \{0,1,2\}$, must be distinct from $r_2=0, r_4=2, r_6=4$. So $r_3 \ne 0, r_3 \ne 2$, thus $r_3 = 1$.
- $r_5 \in \{0,1,2,3,4\}$, must be distinct from $\{0, 2, 4, 1\}$ (the values $r_2, r_4, r_6, r_3$). Available: $3$. So $r_5 = 3$.

So for $r_2 = 0$: $r_2=0, r_3=1, r_4=2, r_5=3, r_6=4$.

Now we need to check consistency: We need $n \equiv 0 \pmod 2$, $n \equiv 1 \pmod 3$, $n \equiv 2 \pmod 4$, $n \equiv 3 \pmod 5$, $n \equiv 4 \pmod 6$.

Check $n \equiv 2 \pmod 4$ implies $n \equiv 0 \pmod 2$. Good.
$n \equiv 4 \pmod 6$ implies $n \equiv 0 \pmod 2$ and $n \equiv 1 \pmod 3$. Good, consistent with $r_2=0$ and $r_3=1$.

Now solve via CRT:
- $n \equiv 2 \pmod 4$
- $n \equiv 4 \pmod 6$
- $n \equiv 3 \pmod 5$

Let me find $n \mod 60$.

From $n \equiv 2 \pmod 4$ and $n \equiv 4 \pmod 6$:
$n \equiv 4 \pmod 6$ means $n \in \{4, 10, 16, 22, 28, ...\}$, i.e., $n = 6k+4$.
$n \equiv 2 \pmod 4$: $6k + 4 \equiv 2 \pmod 4 \Rightarrow 6k \equiv -2 \equiv 2 \pmod 4 \Rightarrow 2k \equiv 2 \pmod 4 \Rightarrow k \equiv 1 \pmod 2$. So $k$ odd, $k = 2m+1$, $n = 6(2m+1)+4 = 12m + 10$. So $n \equiv 10 \pmod{12}$.

Now $n \equiv 3 \pmod 5$: $n = 12m + 10 \equiv 3 \pmod 5 \Rightarrow 12m \equiv -7 \equiv -2 \equiv 3 \pmod 5 \Rightarrow 2m \equiv 3 \pmod 5 \Rightarrow m \equiv 3 \cdot 3 \equiv 9 \equiv 4 \pmod 5$ (since $2^{-1} = 3 \pmod 5$). So $m = 5j + 4$, $n = 12(5j+4)+10 = 60j + 48 + 10 = 60j + 58$. So $n \equiv 58 \pmod{60}$.

Let me verify: $n = 58$. $r_2 = 58 \mod 2 = 0$. $r_3 = 58 \mod 3 = 1$ (57 is divisible by 3, so 58 mod 3 = 1). $r_4 = 58 \mod 4 = 2$ (56 divisible by 4). $r_5 = 58 \mod 5 = 3$. $r_6 = 58 \mod 6 = 4$ (54 divisible by 6, 58-54=4). 

So $n = 58$ works. Remainders: 0,1,2,3,4. All distinct. 

Subcase $r_2 = 1$: $n$ odd.
- $r_4$ odd, $\ne 1$ (since $r_2=1$), so $r_4 = 3$.
- $r_6$ odd, $\ne 1$ (since $r_2=1$), $\ne 3$ (since $r_4=3$), so $r_6 = 5$.
- $r_3 \in \{0,1,2\}$, distinct from $\{1, 3, 5\}$. So $r_3 \ne 1$, thus $r_3 \in \{0, 2\}$.
- $r_5 \in \{0,1,2,3,4\}$, distinct from $\{1, 3, 5, r_3\}$.

Also constraint $r_6 \equiv r_3 \pmod 3$: $r_6 = 5$, $5 \mod 3 = 2$, so $r_3 = 2$. 

So $r_3 = 2$.
- $r_5$ distinct from $\{1, 3, 5, 2\}$: available in $\{0,1,2,3,4\}$: $0$ or $4$. So $r_5 \in \{0, 4\}$.

So for $r_2 = 1$: $r_2=1, r_3=2, r_4=3, r_6=5$, and $r_5 \in \{0, 4\}$.

Now solve via CRT:
- $n \equiv 3 \pmod 4$
- $n \equiv 5 \pmod 6$
- $n \equiv 2 \pmod 3$ (from $r_3=2$)
- $n \equiv r_5 \pmod 5$ where $r_5 \in \{0,4\}$.

Check consistency: $n \equiv 3 \pmod 4$ implies $n$ odd, $r_2 = 1$. Good.
$n \equiv 5 \pmod 6$ implies $n \equiv 1 \pmod 2$ (odd, good) and $n \equiv 2 \pmod 3$ (since $5 \mod 3 = 2$). Good, consistent with $r_3 = 2$.

Now solve:
- $n \equiv 3 \pmod 4$
- $n \equiv 5 \pmod 6$

$n = 6k + 5$. $n \equiv 3 \pmod 4$: $6k + 5 \equiv 3 \pmod 4 \Rightarrow 6k \equiv -2 \equiv 2 \pmod 4 \Rightarrow 2k \equiv 2 \pmod 4 \Rightarrow k \equiv 1 \pmod 2$. $k = 2m+1$, $n = 6(2m+1)+5 = 12m + 11$. So $n \equiv 11 \pmod{12}$.

Now add $n \equiv r_5 \pmod 5$.

For $r_5 = 0$: $n = 12m + 11 \equiv 0 \pmod 5 \Rightarrow 12m \equiv -11 \equiv -1 \equiv 4 \pmod 5 \Rightarrow 2m \equiv 4 \pmod 5 \Rightarrow m \equiv 2 \pmod 5$ (since $2 \cdot 2 = 4$). $m = 5j + 2$, $n = 12(5j+2)+11 = 60j + 24 + 11 = 60j + 35$. So $n \equiv 35 \pmod{60}$.

Verify $n = 35$: $r_2 = 35 \mod 2 = 1$. $r_3 = 35 \mod 3 = 2$ (33 divisible by 3). $r_4 = 35 \mod 4 = 3$ (32 divisible by 4). $r_5 = 35 \mod 5 = 0$. $r_6 = 35 \mod 6 = 5$ (30 divisible by 6). Remainders: 1,2,3,0,5. All distinct! 

For $r_5 = 4$: $n = 12m + 11 \equiv 4 \pmod 5 \Rightarrow 12m \equiv -7 \equiv -2 \equiv 3 \pmod 5 \Rightarrow 2m \equiv 3 \pmod 5 \Rightarrow m \equiv 3 \cdot 3 \equiv 9 \equiv 4 \pmod 5$. $m = 5j + 4$, $n = 12(5j+4)+11 = 60j + 48 + 11 = 60j + 59$. So $n \equiv 59 \pmod{60}$.

Verify $n = 59$: $r_2 = 1$. $r_3 = 59 \mod 3 = 2$ (57 divisible by 3). $r_4 = 59 \mod 4 = 3$ (56 divisible by 4). $r_5 = 59 \mod 5 = 4$. $r_6 = 59 \mod 6 = 5$ (54 divisible by 6). Remainders: 1,2,3,4,5. All distinct! 

So within each block of 60, there are exactly 3 solutions: $n \equiv 35, 58, 59 \pmod{60}$.

Let me double check there are no other solutions. In subcase $r_2=0$, we derived unique remainders, giving one solution mod 60. In subcase $r_2=1$, we got $r_5 \in \{0, 4\}$, giving two solutions mod 60. Total 3 per period of 60.

Now count $n$ with $1 \le n < 1000$, i.e., $n \in \{1, 2, ..., 999\}$.

$n \equiv 35 \pmod{60}$: values $35, 95, 155, ..., $ up to $< 1000$. Largest: $35 + 60k < 1000 \Rightarrow 60k < 965 \Rightarrow k < 16.08$, so $k = 0, ..., 16$, that's 17 values. Let me check: $k=16$: $35 + 960 = 995 < 1000$. $k=17$: $35 + 1020 = 1055 > 999$. So 17 values.

$n \equiv 58 \pmod{60}$: $58, 118, ..., 58 + 60k < 1000 \Rightarrow 60k < 942 \Rightarrow k < 15.7$, $k=0,...,15$, 16 values. Check $k=15$: $58 + 900 = 958 < 1000$. $k=16$: $58+960 = 1018 > 999$. So 16 values.

$n \equiv 59 \pmod{60}$: $59, 119, ..., 59 + 60k < 1000 \Rightarrow 60k < 941 \Rightarrow k < 15.68$, $k=0,...,15$, 16 values. $k=15$: $59+900 = 959 < 1000$. $k=16$: $59+960 = 1019 > 999$. So 16 values.

Total: $17 + 16 + 16 = 49$.

Wait, let me double-check the counts.

For $n \equiv 35 \pmod{60}$, $n$ ranges from 35 to 995. Number of terms: $(995 - 35)/60 + 1 = 960/60 + 1 = 16 + 1 = 17$. Yes.

For $n \equiv 58 \pmod{60}$, from 58 to 958. $(958-58)/60 + 1 = 900/60 + 1 = 15 + 1 = 16$. Yes.

For $n \equiv 59 \pmod{60}$, from 59 to 959. $(959-59)/60 + 1 = 900/60 + 1 = 16$. Yes.

Total $17 + 16 + 16 = 49$.

Hmm wait, let me reconsider whether $n=0$ type issues. We want positive integers less than 1000, so $n \in \{1, ..., 999\}$. All our solutions are $\ge 35 > 0$, so no issue.

Let me double-check by re-examining the count of residues. In range 1 to 999, there are $999$ integers. $999 = 60 \times 16 + 39$. So there are 16 full periods (0 to 959) plus 960 to 999 (40 numbers: 960,...,999).

Wait, $60 \times 16 = 960$. So numbers 1 to 959 form... hmm let me think in terms of residues.

Full periods: residues mod 60. From $n=0$ to $n=959$, that's 960 numbers = 16 full periods. In each period, 3 solutions. So $16 \times 3 = 48$ solutions in $0$ to $959$.

But we need $n \ge 1$. $n=0$ is not a solution anyway (remainders all 0). So solutions in $1$ to $959$ = 48.

Then $n = 960$ to $999$: these have residues $960 \mod 60 = 0$, so residues 0 to 39. Our solution residues are 35, 58, 59. Among 0 to 39, only 35 is present. So $n = 995$ (residue 35) is in this range. That's 1 more solution.

Total: $48 + 1 = 49$.

Great, consistent.

So the answer is 49.

Let me just double-check the three residues are correct by re-verifying each.

$n = 35$: mod 2 = 1, mod 3 = 2, mod 4 = 3, mod 5 = 0, mod 6 = 5. Set {1,2,3,0,5} distinct. ✓
$n = 58$: mod 2 = 0, mod 3 = 1, mod 4 = 2, mod 5 = 3, mod 6 = 4. Set {0,1,2,3,4} distinct. ✓
$n = 59$: mod 2 = 1, mod 3 = 2, mod 4 = 3, mod 5 = 4, mod 6 = 5. Set {1,2,3,4,5} distinct. ✓

Now let me verify there are no others in 0-59 by checking a few more. Let me actually just brute-force think about it more carefully to be sure.

We need $r_2, r_3, r_4, r_5, r_6$ all distinct.

Constraint: $r_4 \equiv r_2 \pmod 2$, $r_6 \equiv r_2 \pmod 2$, $r_6 \equiv r_3 \pmod 3$.

$r_2 \in \{0,1\}$.

The possible values of the 5-tuple $(r_2, r_3, r_4, r_5, r_6)$ with distinct entries.

$r_2 = 0$: $r_4 \in \{0, 2\}$, but $r_4 \ne r_2 = 0$ so $r_4 = 2$. $r_6 \in \{0,2,4\}$, $r_6 \ne 0, 2$ so $r_6 = 4$. $r_3 \in \{0,1,2\}$, $r_3 \ne 0, 2$ so $r_3 = 1$. $r_6 \equiv r_3 \pmod 3$: $4 \mod 3 = 1 = r_3$. ✓. $r_5 \in \{0,1,2,3,4\} \setminus \{0,2,4,1\} = \{3\}$. So $r_5 = 3$. Unique. One solution.

$r_2 = 1$: $r_4 \in \{1, 3\}$, $r_4 \ne 1$ so $r_4 = 3$. $r_6 \in \{1,3,5\}$, $r_6 \ne 1, 3$ so $r_6 = 5$. $r_3 \in \{0,1,2\}$, $r_3 \ne 1$ so $r_3 \in \{0, 2\}$. $r_6 \equiv r_3 \pmod 3$: $5 \mod 3 = 2$, so $r_3 = 2$. $r_5 \in \{0,1,2,3,4\} \setminus \{1,3,5,2\} = \{0, 4\}$. Two solutions.

Total 3 solutions mod 60. Confirmed.

So the answer is 49.

Actually wait, I should double check that $r_6 \equiv r_3 \pmod 3$ is a valid constraint. $r_6 = n \mod 6$, $r_3 = n \mod 3$. Since $6$ is a multiple of $3$, $n \mod 3 = (n \mod 6) \mod 3$. Yes, $r_3 = r_6 \mod 3$. Correct.

And $r_2 = n \mod 2 = (n \mod 4) \mod 2 = r_4 \mod 2 = (n \mod 6) \mod 2 = r_6 \mod 2$. Correct.

So the answer is 49.

Let me reconsider the counting once more to be safe.

Solutions mod 60: 35, 58, 59.

List all solutions less than 1000:

35, 95, 155, 215, 275, 335, 395, 455, 515, 575, 635, 695, 755, 815, 875, 935, 995. That's 17 (from 35 to 995, step 60).

58, 118, 178, 238, 298, 358, 418, 478, 538, 598, 658, 718, 778, 838, 898, 958. That's 16 (from 58 to 958).

59, 119, 179, 239, 299, 359, 419, 479, 539, 599, 659, 719, 779, 839, 899, 959. That's 16 (from 59 to 959).

Total: 17 + 16 + 16 = 49.

The answer is 49.