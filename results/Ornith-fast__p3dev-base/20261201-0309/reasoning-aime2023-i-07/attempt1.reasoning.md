We need to find positive integers $n < 1000$ such that the remainders when $n$ is divided by $2, 3, 4, 5, 6$ are all distinct.

The remainders are:
- $n \mod 2$
- $n \mod 3$
- $n \mod 4$
- $n \mod 5$
- $n \mod 6$

Let me denote these as $r_2, r_3, r_4, r_5, r_6$.

Constraints:
- $r_2 \in \{0, 1\}$
- $r_3 \in \{0, 1, 2\}$
- $r_4 \in \{0, 1, 2, 3\}$
- $r_5 \in \{0, 1, 2, 3, 4\}$
- $r_6 \in \{0, 1, 2, 3, 4, 5\}$

We need all five to be distinct.

Let me think about the relationships.

$r_4 = n \mod 4$ and $r_2 = n \mod 2$. Since $n \mod 4$ determines $n \mod 2$ (because $2 | 4$), we have $r_2 = r_4 \mod 2$.

Similarly, $r_6 = n \mod 6$ and $r_3 = n \mod 3$. Since $3 | 6$, we have $r_3 = r_6 \mod 3$.

Also, $r_6 = n \mod 6$ and $r_2 = n \mod 2$. Since $2 | 6$, $r_2 = r_6 \mod 2$.

Let me use CRT. The moduli are $2, 3, 4, 5, 6$. The LCM is $\text{lcm}(2,3,4,5,6) = 60$.

So the pattern repeats every 60. Let me find all $n \mod 60$ that work, then count.

Let me just think of $n$ from $0$ to $59$ and check.

Actually let me be systematic. Let me consider $n \mod 60$.

For each $n$, compute:
- $r_2 = n \mod 2$
- $r_3 = n \mod 3$
- $r_4 = n \mod 4$
- $r_5 = n \mod 5$
- $r_6 = n \mod 6$

Check if all distinct.

Let me list. Actually, let me think about constraints first.

$r_2 = r_4 \mod 2$ and $r_2 = r_6 \mod 2$.
$r_3 = r_6 \mod 3$.

For all five remainders to be distinct, let's think.

$r_2 \in \{0,1\}$. So two of the values are $0$ and $1$... wait no. $r_2$ is either 0 or 1.

The set $\{r_2, r_3, r_4, r_5, r_6\}$ has 5 distinct values. Since $r_2 \in \{0,1\}$, and these are non-negative integers.

Let me just brute force mentally by considering $n \mod 60$.

Actually, let me organize by $n \mod 4$ for $r_4$ and $n \mod 6$ for $r_6$, etc. This is getting complex. Let me just go through residues mod 60.

Let me compute for each residue $n = 0, 1, ..., 59$.

I'll make a table. For each $n$, I compute the five remainders.

Let me think of a shortcut. We need $r_2, r_3, r_4, r_5, r_6$ all distinct.

Note $r_2 = r_4 \bmod 2 = r_6 \bmod 2$.

Case A: $r_2 = 0$ (n even).
Then $r_4$ is even (0 or 2) and $r_6$ is even (0, 2, 4).
We need $r_4 \ne r_2 = 0$, so $r_4 \in \{2\}$... wait $r_4$ even and $\ne 0$, so $r_4 = 2$.
We need $r_6 \ne 0$ and $r_6$ even, so $r_6 \in \{2, 4\}$. But $r_6 \ne r_4 = 2$, so $r_6 = 4$.
We need $r_3 \ne r_6 \bmod 3$... wait $r_3 = r_6 \bmod 3$. $r_6 = 4$, so $r_3 = 4 \bmod 3 = 1$.
Hmm, so $r_3 = 1$.
Now $r_2 = 0, r_4 = 2, r_6 = 4, r_3 = 1$. These are $0, 2, 4, 1$. Distinct so far.
Now $r_5$ must be distinct from $\{0, 2, 4, 1\}$ and $r_5 \in \{0,1,2,3,4\}$. So $r_5 = 3$.
So we need: $n \equiv 0 \pmod 2$, $n \equiv 2 \pmod 4$, $n \equiv 4 \pmod 6$, $n \equiv 1 \pmod 3$, $n \equiv 3 \pmod 5$.

Wait, let me double check $n \equiv 2 \pmod 4$ implies $n \equiv 0 \pmod 2$. Yes.
$n \equiv 4 \pmod 6$: $4 \bmod 2 = 0$, consistent with $n$ even. $4 \bmod 3 = 1$, so $n \equiv 1 \pmod 3$. Consistent with $r_3 = 1$.

So we need:
- $n \equiv 2 \pmod 4$
- $n \equiv 4 \pmod 6$ (equivalently $n \equiv 1 \pmod 3$ and $n \equiv 0 \pmod 2$)
- $n \equiv 3 \pmod 5$

Let me solve. From $n \equiv 2 \pmod 4$ and $n \equiv 0 \pmod 2$: the mod 4 condition subsumes mod 2.

Let me combine $n \equiv 2 \pmod 4$ and $n \equiv 4 \pmod 6$.

$n \equiv 2 \pmod 4$: $n \in \{2, 6, 10, 14, 18, 22, 26, ...\}$.
$n \equiv 4 \pmod 6$: $n \in \{4, 10, 16, 22, 28, ...\}$.
Common: $n \equiv 10 \pmod{12}$? Let's see. lcm(4,6) = 12. $n \equiv 2 \pmod 4$ and $n \equiv 4 \pmod 6$.
$n = 10$: $10 \bmod 4 = 2$. ✓. $10 \bmod 6 = 4$. ✓.
So $n \equiv 10 \pmod{12}$.

Now combine with $n \equiv 3 \pmod 5$. lcm(12,5) = 60.
$n \equiv 10 \pmod{12}$: $n \in \{10, 22, 34, 46, 58\}$ mod 60.
$n \equiv 3 \pmod 5$: 
$10 \bmod 5 = 0$. No.
$22 \bmod 5 = 2$. No.
$34 \bmod 5 = 4$. No.
$46 \bmod 5 = 1$. No.
$58 \bmod 5 = 3$. Yes!
So $n \equiv 58 \pmod{60}$.

Let me verify $n = 58$:
$58 \bmod 2 = 0$. ✓ ($r_2 = 0$)
$58 \bmod 3 = 1$. ($r_3 = 1$)
$58 \bmod 4 = 2$. ($r_4 = 2$)
$58 \bmod 5 = 3$. ($r_5 = 3$)
$58 \bmod 6 = 4$. ($r_6 = 4$)
Values: $0, 1, 2, 3, 4$. All distinct! ✓

Great, so Case A gives $n \equiv 58 \pmod{60}$.

Case B: $r_2 = 1$ (n odd).
Then $r_4$ is odd (1 or 3) and $r_6$ is odd (1, 3, 5).
$r_4 \ne r_2 = 1$, so $r_4 = 3$.
$r_6 \ne 1$ and $r_6$ odd, so $r_6 \in \{3, 5\}$. But $r_6 \ne r_4 = 3$, so $r_6 = 5$.
$r_3 = r_6 \bmod 3 = 5 \bmod 3 = 2$. So $r_3 = 2$.
Now $r_2 = 1, r_4 = 3, r_6 = 5, r_3 = 2$. These are $1, 3, 5, 2$. Distinct.
$r_5$ must be distinct from $\{1, 3, 5, 2\}$ and $r_5 \in \{0,1,2,3,4\}$. So $r_5 = 0$.
So we need:
- $n \equiv 3 \pmod 4$
- $n \equiv 5 \pmod 6$ (i.e., $n \equiv 2 \pmod 3$ and $n \equiv 1 \pmod 2$)
- $n \equiv 0 \pmod 5$

Combine $n \equiv 3 \pmod 4$ and $n \equiv 5 \pmod 6$.
$n \equiv 3 \pmod 4$: $n \in \{3, 7, 11, 15, 19, 23, ...\}$.
$n \equiv 5 \pmod 6$: $n \in \{5, 11, 17, 23, ...\}$.
Common mod lcm(4,6)=12: $n = 11$: $11 \bmod 4 = 3$ ✓, $11 \bmod 6 = 5$ ✓. So $n \equiv 11 \pmod{12}$.
Combine with $n \equiv 0 \pmod 5$.
$n \equiv 11 \pmod{12}$: $n \in \{11, 23, 35, 47, 59\}$ mod 60.
$n \equiv 0 \pmod 5$:
$11 \bmod 5 = 1$. No.
$23 \bmod 5 = 3$. No.
$35 \bmod 5 = 0$. Yes!
So $n \equiv 35 \pmod{60}$.

Let me verify $n = 35$:
$35 \bmod 2 = 1$. ✓
$35 \bmod 3 = 2$. ($r_3 = 2$)
$35 \bmod 4 = 3$. ($r_4 = 3$)
$35 \bmod 5 = 0$. ($r_5 = 0$)
$35 \bmod 6 = 5$. ($r_6 = 5$)
Values: $1, 2, 3, 0, 5$. All distinct! ✓

So Case B gives $n \equiv 35 \pmod{60}$.

So there are exactly 2 residues mod 60: $35$ and $58$.

Now count positive integers $n < 1000$ with $n \equiv 35$ or $58 \pmod{60}$.

For $n \equiv 35 \pmod{60}$: $n = 35, 95, 155, ..., < 1000$.
Largest: $35 + 60k < 1000 \Rightarrow 60k < 965 \Rightarrow k < 16.08$, so $k = 0, 1, ..., 16$. That's 17 values.
Check: $k = 16$: $35 + 960 = 995 < 1000$. ✓. $k = 17$: $995 + 60 = 1055 > 1000$. So 17 values.

For $n \equiv 58 \pmod{60}$: $n = 58, 118, ..., < 1000$.
$58 + 60k < 1000 \Rightarrow 60k < 942 \Rightarrow k < 15.7$, so $k = 0, ..., 15$. That's 16 values.
Check: $k = 15$: $58 + 900 = 958 < 1000$. ✓. $k = 16$: $958 + 60 = 1018 > 1000$. So 16 values.

Total: $17 + 16 = 33$.

Wait, let me double-check the counts.

$n \equiv 35 \pmod{60}$, $1 \le n < 1000$.
$n = 35, 95, 155, 215, 275, 335, 395, 455, 515, 575, 635, 695, 755, 815, 875, 935, 995$.
Count: let me count: 35(1), 95(2), 155(3), 215(4), 275(5), 335(6), 395(7), 455(8), 515(9), 575(10), 635(11), 695(12), 755(13), 815(14), 875(15), 935(16), 995(17). Yes, 17 values.

$n \equiv 58 \pmod{60}$, $1 \le n < 1000$.
$n = 58, 118, 178, 238, 298, 358, 418, 478, 538, 598, 658, 718, 778, 838, 898, 958$.
Count: 58(1), 118(2), 178(3), 238(4), 298(5), 358(6), 418(7), 478(8), 538(9), 598(10), 658(11), 718(12), 778(13), 838(14), 898(15), 958(16). Yes, 16 values.

Total = 17 + 16 = 33.

Hmm wait, let me reconsider. I should double-check that there are no other solutions. My case analysis: $r_2$ must be 0 or 1. In each case, I derived that all remainders are forced. Let me re-examine.

In Case A ($r_2 = 0$):
- $r_4$ must be even (since $r_4 \equiv r_2 \pmod 2$, $r_4 \equiv 0$). $r_4 \in \{0, 2\}$. $r_4 \ne r_2 = 0$, so $r_4 = 2$. ✓
- $r_6$ must be even. $r_6 \in \{0, 2, 4\}$. $r_6 \ne 0$ ($= r_2$), $r_6 \ne 2$ ($= r_4$), so $r_6 = 4$. ✓
- $r_3 = r_6 \bmod 3 = 4 \bmod 3 = 1$. And $r_3 \ne r_2 = 0$? $1 \ne 0$ ✓. $r_3 = 1$.
- $r_5 \in \{0,1,2,3,4\}$, distinct from $\{0, 2, 4, 1\}$, so $r_5 = 3$. ✓

All forced. Good.

In Case B ($r_2 = 1$):
- $r_4$ odd, $\in \{1, 3\}$, $\ne 1$, so $r_4 = 3$. ✓
- $r_6$ odd, $\in \{1, 3, 5\}$, $\ne 1$ ($r_2$), $\ne 3$ ($r_4$), so $r_6 = 5$. ✓
- $r_3 = r_6 \bmod 3 = 5 \bmod 3 = 2$. $r_3 \ne r_2 = 1$ ✓.
- $r_5 \in \{0,1,2,3,4\}$, distinct from $\{1, 3, 5, 2\}$, so $r_5 = 0$. ✓

All forced. Good.

So exactly 2 residues mod 60. Total 33.

Actually wait, I need to double check the constraint that these forced values are consistent, i.e., there actually exists $n$ with these remainders. I verified with $n = 58$ and $n = 35$ directly, so yes.

Therefore the answer is 33.

Let me just re-verify the two example solutions once more.

$n = 35$:
$35 / 2 = 17$ R $1$. $r_2 = 1$.
$35 / 3 = 11$ R $2$. $r_3 = 2$.
$35 / 4 = 8$ R $3$. $r_4 = 3$.
$35 / 5 = 7$ R $0$. $r_5 = 0$.
$35 / 6 = 5$ R $5$. $r_6 = 5$.
Remainders: $1, 2, 3, 0, 5$. Distinct. ✓

$n = 58$:
$58 / 2 = 29$ R $0$. $r_2 = 0$.
$58 / 3 = 19$ R $1$. $r_3 = 1$.
$58 / 4 = 14$ R $2$. $r_4 = 2$.
$58 / 5 = 11$ R $3$. $r_5 = 3$.
$58 / 6 = 9$ R $4$. $r_6 = 4$.
Remainders: $0, 1, 2, 3, 4$. Distinct. ✓

Both work.

So the answer is 33.

Hmm, let me reconsider whether the problem counts $n < 1000$ strictly. "positive integers less than 1000" means $1 \le n \le 999$. Yes, I used $n < 1000$.

Final answer: 33.