We need to find positive integers $n < 1000$ such that the remainders when $n$ is divided by $2, 3, 4, 5, 6$ are all distinct.

Let me denote:
- $r_2 = n \mod 2$ (values 0 or 1)
- $r_3 = n \mod 3$ (values 0, 1, 2)
- $r_4 = n \mod 4$ (values 0, 1, 2, 3)
- $r_5 = n \mod 5$ (values 0, 1, 2, 3, 4)
- $r_6 = n \mod 6$ (values 0, 1, 2, 3, 4, 5)

We need $r_2, r_3, r_4, r_5, r_6$ to be 5 distinct values.

Note that $r_2 = n \mod 2$ and $r_4 = n \mod 4$ satisfy $r_4 \mod 2 = r_2$. Also $r_6 \mod 2 = r_2$ and $r_6 \mod 3 = r_3$.

Let me think about constraints.

Since $r_2 \in \{0, 1\}$, and all five remainders are distinct.

$r_4 \mod 2 = r_2$. So $r_4$ and $r_2$ have the same parity. Since they must be distinct, $r_4 \neq r_2$.

$r_6 \mod 2 = r_2$, so $r_6$ has the same parity as $r_2$. Since all must be distinct, $r_6 \neq r_2$.

$r_6 \mod 3 = r_3$, so $r_6$ and $r_3$ have the same residue mod 3. Since they must be distinct, $r_6 \neq r_3$.

Let me consider cases based on $r_2$.

Case $r_2 = 0$: $n$ is even.
Then $r_4$ is even (0, 1, 2, 3 → even means 0 or 2), and $r_4 \neq r_2 = 0$, so $r_4 = 2$.
Wait, $r_4 \in \{0, 2\}$ and $r_4 \neq 0$, so $r_4 = 2$.
$r_6$ is even (0, 2, 4) and $r_6 \neq 0$, so $r_6 \in \{2, 4\}$. But $r_6 \neq r_4 = 2$, so $r_6 = 4$.
$r_3 = r_6 \mod 3 = 4 \mod 3 = 1$. So $r_3 = 1$.
Now we have $r_2 = 0, r_4 = 2, r_6 = 4, r_3 = 1$. These are distinct so far (0, 2, 4, 1).
$r_5$ must be distinct from $0, 2, 4, 1$, so $r_5 \in \{3\}$ (since $r_5 \in \{0,1,2,3,4\}$, excluding 0,1,2,4 leaves 3). So $r_5 = 3$.

So in Case $r_2 = 0$: $n \equiv 0 \pmod 2$, $n \equiv 2 \pmod 4$, $n \equiv 4 \pmod 6$, $n \equiv 1 \pmod 3$, $n \equiv 3 \pmod 5$.

Wait, let me check consistency. $n \equiv 2 \pmod 4$ implies $n \equiv 0 \pmod 2$. Good.
$n \equiv 4 \pmod 6$ implies $n \equiv 4 \mod 6$, so $n \equiv 0 \pmod 2$ (consistent) and $n \equiv 4 \equiv 1 \pmod 3$ (consistent with $n \equiv 1 \pmod 3$).
$n \equiv 3 \pmod 5$.

So we need:
- $n \equiv 2 \pmod 4$
- $n \equiv 4 \pmod 6$
- $n \equiv 1 \pmod 3$ (implied by mod 6 condition)
- $n \equiv 3 \pmod 5$

Let me solve. $n \equiv 2 \pmod 4$ and $n \equiv 4 \pmod 6$.

$n \equiv 4 \pmod 6$ means $n = 6k + 4$. Then $n \mod 4 = (6k+4) \mod 4 = (2k) \mod 4$. We need this $\equiv 2 \pmod 4$, so $2k \equiv 2 \pmod 4$, i.e., $k \equiv 1 \pmod 2$, $k$ odd. So $k = 2m+1$, $n = 6(2m+1)+4 = 12m + 10$. So $n \equiv 10 \pmod{12}$.

Then $n \equiv 3 \pmod 5$. $n = 12m + 10$. $12m + 10 \equiv 3 \pmod 5$ → $2m + 0 \equiv 3 \pmod 5$ → $2m \equiv 3 \pmod 5$ → $m \equiv 3 \cdot 3 \equiv 9 \equiv 4 \pmod 5$ (since $2^{-1} = 3 \pmod 5$). So $m = 5j + 4$, $n = 12(5j+4) + 10 = 60j + 48 + 10 = 60j + 58$. So $n \equiv 58 \pmod{60}$.

So in Case $r_2 = 0$, $n \equiv 58 \pmod{60}$.

Let me verify: $n = 58$. $58 \mod 2 = 0$, $58 \mod 3 = 1$, $58 \mod 4 = 2$, $58 \mod 5 = 3$, $58 \mod 6 = 4$. Remainders: 0, 1, 2, 3, 4. All distinct! 

Case $r_2 = 1$: $n$ is odd.
Then $r_4$ is odd (1 or 3), and $r_4 \neq r_2 = 1$, so $r_4 = 3$.
$r_6$ is odd (1, 3, 5) and $r_6 \neq 1$, so $r_6 \in \{3, 5\}$. But $r_6 \neq r_4 = 3$, so $r_6 = 5$.
$r_3 = r_6 \mod 3 = 5 \mod 3 = 2$. So $r_3 = 2$.
Now we have $r_2 = 1, r_4 = 3, r_6 = 5, r_3 = 2$. Distinct so far (1, 3, 5, 2).
$r_5$ must be distinct from $1, 3, 5, 2$, so $r_5 \in \{0, 4\}$ (from $\{0,1,2,3,4\}$ excluding 1,2,3,5... wait 5 isn't in range). $r_5 \in \{0, 4\}$.

So in Case $r_2 = 1$: 
- $n \equiv 1 \pmod 2$
- $n \equiv 3 \pmod 4$
- $n \equiv 5 \pmod 6$
- $n \equiv 2 \pmod 3$
- $r_5 \in \{0, 4\}$

$n \equiv 3 \pmod 4$ and $n \equiv 5 \pmod 6$.
$n = 6k + 5$. $n \mod 4 = (6k+5) \mod 4 = (2k + 1) \mod 4$. Need $\equiv 3 \pmod 4$: $2k + 1 \equiv 3 \pmod 4$ → $2k \equiv 2 \pmod 4$ → $k \equiv 1 \pmod 2$, $k$ odd. $k = 2m+1$, $n = 6(2m+1) + 5 = 12m + 11$. So $n \equiv 11 \pmod{12}$.

Check: $n \equiv 11 \pmod{12}$ means $n \equiv 3 \pmod 4$ and $n \equiv 5 \pmod 6$. Good.

Now $n \equiv 2 \pmod 3$: $12m + 11 \equiv 2 \pmod 3$ → $0 + 11 \equiv 2$, $11 \equiv 2 \pmod 3$. Yes, $11 = 9 + 2$. So automatically satisfied. Good.

Now $r_5 \in \{0, 4\}$:
- $n \equiv 0 \pmod 5$: $n = 12m + 11 \equiv 0 \pmod 5$ → $2m + 1 \equiv 0 \pmod 5$ → $2m \equiv 4 \pmod 5$ → $m \equiv 2 \pmod 5$. $m = 5j + 2$, $n = 12(5j+2) + 11 = 60j + 24 + 11 = 60j + 35$. So $n \equiv 35 \pmod{60}$.
- $n \equiv 4 \pmod 5$: $n = 12m + 11 \equiv 4 \pmod 5$ → $2m + 1 \equiv 4 \pmod 5$ → $2m \equiv 3 \pmod 5$ → $m \equiv 3 \cdot 3 = 9 \equiv 4 \pmod 5$. $m = 5j + 4$, $n = 12(5j+4) + 11 = 60j + 48 + 11 = 60j + 59$. So $n \equiv 59 \pmod{60}$.

So in Case $r_2 = 1$: $n \equiv 35 \pmod{60}$ or $n \equiv 59 \pmod{60}$.

Let me verify $n = 35$: $35 \mod 2 = 1$, $35 \mod 3 = 2$, $35 \mod 4 = 3$, $35 \mod 5 = 0$, $35 \mod 6 = 5$. Remainders: 1, 2, 3, 0, 5. Distinct! 

Let me verify $n = 59$: $59 \mod 2 = 1$, $59 \mod 3 = 2$, $59 \mod 4 = 3$, $59 \mod 5 = 4$, $59 \mod 6 = 5$. Remainders: 1, 2, 3, 4, 5. Distinct! 

So the solutions are $n \equiv 58, 35, 59 \pmod{60}$.

Wait, let me double-check I haven't missed any subcases. In Case $r_2 = 0$, I derived everything deterministically except $r_5$ which was forced to be 3. In Case $r_2 = 1$, $r_5$ had two choices.

Let me recount. Actually let me re-examine whether the remainders being distinct could have other configurations. Let me re-derive.

For $r_2 = 0$:
- $r_4 \in \{0, 2\}$ (even, since $r_4 \equiv r_2 = 0 \pmod 2$). $r_4 \neq 0$ so $r_4 = 2$.
- $r_6 \in \{0, 2, 4\}$ (even). $r_6 \neq 0$ (distinct from $r_2$), $r_6 \neq 2$ (distinct from $r_4$). So $r_6 = 4$.
- $r_3 = r_6 \mod 3 = 1$.
- $r_5 \in \{0,1,2,3,4\} \setminus \{0, 2, 4, 1\} = \{3\}$. So $r_5 = 3$.

For $r_2 = 1$:
- $r_4 \in \{1, 3\}$ (odd). $r_4 \neq 1$ so $r_4 = 3$.
- $r_6 \in \{1, 3, 5\}$ (odd). $r_6 \neq 1$, $r_6 \neq 3$. So $r_6 = 5$.
- $r_3 = r_6 \mod 3 = 2$.
- $r_5 \in \{0,1,2,3,4\} \setminus \{1, 3, 5, 2\} = \{0, 4\}$. So $r_5 \in \{0, 4\}$.

Great, so the three residue classes mod 60 are 35, 58, 59.

Now count positive integers $n < 1000$ with $n \equiv 35, 58, 59 \pmod{60}$.

For each residue class $r$, count of $n$ with $1 \le n \le 999$ and $n \equiv r \pmod{60}$.

Number of integers in $[1, 999]$ congruent to $r \pmod{60}$: 

$\lfloor (999 - r)/60 \rfloor + 1$ if $r \le 999$ and $r \ge 1$.

For $r = 35$: $n = 35, 95, 155, \ldots$. Largest $\le 999$: $35 + 60k \le 999$ → $60k \le 964$ → $k \le 16.06$, so $k = 0, 1, \ldots, 16$, that's 17 values.

For $r = 58$: $58 + 60k \le 999$ → $60k \le 941$ → $k \le 15.68$, $k = 0, \ldots, 15$, 16 values.

For $r = 59$: $59 + 60k \le 999$ → $60k \le 940$ → $k \le 15.67$, $k = 0, \ldots, 15$, 16 values.

Total: $17 + 16 + 16 = 49$.

Wait, let me double check the counts.

For $r = 35$: values $35, 95, 155, 215, 275, 335, 395, 455, 515, 575, 635, 695, 755, 815, 875, 935, 995$. Let me count: 35 (1), 95 (2), 155 (3), 215 (4), 275 (5), 335 (6), 395 (7), 455 (8), 515 (9), 575 (10), 635 (11), 695 (12), 755 (13), 815 (14), 875 (15), 935 (16), 995 (17). Yes, 17 values.

For $r = 58$: $58, 118, 178, 238, 298, 358, 418, 478, 538, 598, 658, 718, 778, 838, 898, 958$. Count: 58 (1), 118 (2), 178 (3), 238 (4), 298 (5), 358 (6), 418 (7), 478 (8), 538 (9), 598 (10), 658 (11), 718 (12), 778 (13), 838 (14), 898 (15), 958 (16). Yes, 16 values. Next would be 1018 > 999.

For $r = 59$: $59, 119, 179, 239, 299, 359, 419, 479, 539, 599, 659, 719, 779, 839, 899, 959$. Count 16. Next 1019 > 999.

Total $17 + 16 + 16 = 49$.

Hmm wait, let me reconsider. The problem says "positive integers less than 1000", so $n$ from 1 to 999. Good.

So the answer is 49.

Let me double-check by re-examining the derivation once more, especially the constraint $r_4 \equiv r_2 \pmod 2$.

$n \mod 4 = r_4$. Then $n \mod 2 = r_4 \mod 2$. Yes, because $n = 4q + r_4$, so $n \mod 2 = r_4 \mod 2$. Correct.

Similarly $n \mod 6 = r_6$, $n = 6q + r_6$, $n \mod 2 = r_6 \mod 2$ and $n \mod 3 = r_6 \mod 3$. Correct.

So the constraints are right.

Let me also double check that there's no additional subtlety: the five remainders must be distinct. We have $r_2, r_3, r_4, r_5, r_6$. In case $r_2 = 0$: $\{0, 1, 2, 3, 4\}$ — distinct. In case $r_2 = 1$ with $r_5 = 0$: $\{1, 2, 3, 0, 5\}$ distinct. With $r_5 = 4$: $\{1, 2, 3, 4, 5\}$ distinct. Good.

So the answer is 49.

Actually, let me reconsider whether I should double check the count differently. The pattern repeats every 60. In each block of 60 consecutive integers, there are exactly 3 extra-distinct numbers (those $\equiv 35, 58, 59 \pmod{60}$).

From 1 to 999, that's $999 = 16 \times 60 + 39$. So 16 full blocks (1 to 960) plus 961 to 999.

In each full block of 60 (say 1-60, 61-120, ...), the residues 35, 58, 59 each appear once. So 3 per block. 16 blocks = 48.

Then from 961 to 999: these correspond to residues... 961 = 16*60 + 1, so 961 ≡ 1, 962 ≡ 2, ..., 999 ≡ 39 (mod 60). So residues 1 through 39. Among 35, 58, 59, only 35 is in range [1, 39]. So one more: $n = 961 + 34 = 995$ (which is 35 mod 60). Indeed 995 was in our list. So 1 more.

Total 48 + 1 = 49. 

The answer is 49.