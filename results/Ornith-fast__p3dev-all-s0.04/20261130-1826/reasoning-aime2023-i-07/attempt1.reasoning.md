We need to find positive integers $n < 1000$ such that the remainders when $n$ is divided by 2, 3, 4, 5, 6 are all distinct.

Let me denote:
- $r_2 = n \mod 2$ (0 or 1)
- $r_3 = n \mod 3$ (0, 1, or 2)
- $r_4 = n \mod 4$ (0, 1, 2, or 3)
- $r_5 = n \mod 5$ (0, 1, 2, 3, or 4)
- $r_6 = n \mod 6$ (0, 1, 2, 3, 4, or 5)

We need all five remainders to be distinct.

Note some constraints:
- $r_2 \in \{0, 1\}$
- $r_3 \in \{0, 1, 2\}$
- $r_4 \in \{0, 1, 2, 3\}$
- $r_5 \in \{0, 1, 2, 3, 4\}$
- $r_6 \in \{0, 1, 2, 3, 4, 5\}$

First, constraints from relationships.

Note $n \mod 2 = (n \mod 4) \mod 2 = r_4 \mod 2$. So $r_2 = r_4 \mod 2$.

Also $n \mod 2 = (n \mod 6) \mod 2 = r_6 \mod 2$. So $r_2 = r_6 \mod 2.

Also $n \mod 3 = (n \mod 6) \mod 3 = r_6 \mod 3. So $r_3 = r_6 \mod 3.

Also $n \mod 3 = (n \mod ...) $. Actually $r_3 = r_6 \mod 3.

Now let's think. We need 5 distinct values.

The possible values range from 0 to 5 (since max is $r_6 \le 5$). Actually the values are among $\{0,1,2,3,4,5\}$ but $r_2, r_3, r_4, r_5, r_6$ must be distinct.

Since we have 5 distinct numbers from a pool, and $r_2 \le 1$.

Let me consider cases based on $r_2$.

Case A: $r_2 = 0.
Then $n$ is even.
$r_4$ even (0 or 2), $r_6$ even (0, 2, 4).
$r_3 = r_6 \mod 3$.

Since $r_2 = 0$, we need $r_3, r_4, r_5, r_6$ distinct and different from 0.

$r_4 \in \{2\}$ (since 0 is taken by $r_2$, and $r_4$ even, so $r_4 = 2$). Wait $r_4 \in \{0, 2\}$, but 0 taken, so $r_4 = 2$.

$r_6 \in \{2, 4\}$ (even, not 0). But $r_6 \ne r_4 = 2$, so $r_6 = 4$.

Then $r_3 = r_6 \mod 3 = 4 \mod 3 = 1.

$r_5 = ?$ must be distinct from $\{0, 1, 2, 4\}$ and in $\{0,1,2,3,4\}$. Available: 3. So $r_5 = 3$.

Check: $r_2=0, r_3=1, r_4=2, r_5=3, r_6=4$. All distinct. 

Now solve: $n \equiv 0 \pmod 2$, $n \equiv 1 \pmod 3$, $n \equiv 2 \pmod 4$, $n \equiv 3 \pmod 5$, $n \equiv 4 \pmod 6$.

Actually let's use CRT.

$n \equiv 2 \pmod 4$ (implies $n \equiv 0 \pmod 2$).
$n \equiv 4 \pmod 6$. Note $4 \mod 3 = 1$, $4 \mod 2 = 0$. Consistent with above.
$n \equiv 3 \pmod 5$.

Let me solve.
From $n \equiv 2 \pmod 4$ and $n \equiv 4 \pmod 6$.

$n \equiv 2 \pmod 4$ and $n \equiv 4 \pmod 6$.

LCM of 4 and 6 is 12.
$n = 4k + 2. Need $4k + 2 \equiv 4 \pmod 6 → 4k \equiv 2 \pmod 6 → 2k \equiv 1 \pmod 3 → k \equiv 2 \pmod 3.
So $k = 3m + 2$, $n = 4(3m+2)+2 = 12m + 10.
So $n \equiv 10 \pmod{12}$.

Now add $n \equiv 3 \pmod 5.
$n = 12m + 10 \equiv 3 \pmod 5.
$12m + 10 \equiv 2m + 0 \equiv 3 \pmod 5 → 2m \equiv 3 \pmod 5 → m \equiv 3 \cdot 3 = 9 \equiv 4 \pmod 5 (since inverse of 2 mod 5 is 3).
$m = 5t + 4.
$n = 12(5t+4) + 10 = 60t + 48 + 10 = 60t + 58.

So $n \equiv 58 \pmod{60}$.

Let me verify: $n = 58$.
58 mod 2 = 0. ✓
58 mod 3 = 58 - 57 = 1. ✓
58 mod 4 = 58 - 56 = 2. ✓
58 mod 5 = 58 - 55 = 3. ✓
58 mod 6 = 58 - 54 = 4. ✓
All distinct: 0,1,2,3,4. 

Case B: $r_2 = 1.
Then $n$ is odd.
$r_4$ odd (1 or 3), $r_6$ odd (1, 3, 5).
$r_3 = r_6 \mod 3.

$r_2 = 1.

$r_4 \in \{1, 3\}$, but 1 taken, so $r_4 = 3.

$r_6 \in \{1, 3, 5\}$, distinct from 1 (taken) and 3 ($r_4$). So $r_6 = 5.

Then $r_3 = 5 \mod 3 = 2.

$r_5$ distinct from $\{1, 3, 5, 2\}$, in $\{0,1,2,3,4\}$. Available: 0. So $r_5 = 0.

Check: $r_2=1, r_3=2, r_4=3, r_5=0, r_6=5. All distinct.

Solve:
$n \equiv 1 \pmod 2$
$n \equiv 2 \pmod 3
$n \equiv 3 \pmod 4
$n \equiv 0 \pmod 5
$n \equiv 5 \pmod 6

$n \equiv 3 \pmod 4 (implies odd).
$n \equiv 5 \pmod 6 (5 mod 3 = 2, 5 mod 2 = 1). Consistent.
$n \equiv 0 \pmod 5.

$n \equiv 3 \pmod 4, n \equiv 5 \pmod 6.
$n = 4k + 3. $4k + 3 \equiv 5 \pmod 6 → 4k ≡ 2 → 2k ≡ 1 → k ≡ 2 mod 3.
k = 3m + 2. n = 4(3m+2)+3 = 12m + 11.
n ≡ 11 mod 12.

Add n ≡ 0 mod 5.
12m + 11 ≡ 0 mod 5 → 2m + 1 ≡ 0 → 2m ≡ -1 ≡ 4 → m ≡ 2 mod 5.
m = 5t + 2. n = 12(5t+2) + 11 = 60t + 24 + 11 = 60t + 35.

n ≡ 35 mod 60.

Verify n = 35.
35 mod 2 = 1 ✓
35 mod 3 = 35 - 33 = 2 ✓
35 mod 4 = 35 - 32 = 3 ✓
35 mod 5 = 0 ✓
35 mod 6 = 35 - 30 = 5 ✓
All distinct: 1,2,3,0,5 ✓

So there are two families:
$n \equiv 58 \pmod{60}$ and $n \equiv 35 \pmod{60}$.

Now count positive integers $n < 1000$.

For $n \equiv 35 \pmod{60}$:
n = 35, 95, 155, ..., < 1000.
Largest: 35 + 60k < 1000 → 60k < 965 → k < 16.08 → k = 0..16. That's 17 values.

Check: k=16: 35 + 960 = 995 < 1000. ✓
k=17: 35 + 1020 = 1055 > 1000. So 17 values.

For $n \equiv 58 \pmod{60}$:
n = 58, 118, ..., < 1000.
58 + 60k < 1000 → 60k < 942 → k < 15.7 → k = 0..15. That's 16 values.

Check: k=15: 58 + 900 = 958 < 1000. ✓
k=16: 58 + 960 = 1018 > 1000. So 16 values.

Total: 17 + 16 = 33.

Wait, let me double-check by re-examining the logic.

Actually, let me reconsider whether there are only these two cases.

We have 5 remainders. Constraints:
- $r_2 = r_4 \bmod 2 = r_6 \bmod 2$
- $r_3 = r_6 \bmod 3$

We need all distinct.

Since $r_2 \in \{0,1\}$, two cases.

Case A ($r_2=0$):
$r_4$ even, $r_6$ even.
$r_4 \in \{0,2\}$, $r_6 \in \{0,2,4\}$.
$r_2 = 0$.
Need distinct.

$r_4 \ne 0$ (since $r_2=0$), so $r_4 = 2$.
$r_6 \ne 0, 2$, so $r_6 = 4.
$r_3 = 4 mod 3 = 1.
$r_5$ from remaining.

Values used: 0,2,4,1. Remaining for $r_5$: from {0,1,2,3,4} minus {0,1,2,4} = {3}. So $r_5=3.

Case B ($r_2=1$):
$r_4 \in \{1,3\}$, $r_6 \in \{1,3,5\}$.
$r_2 = 1.
$r_4 \ne 1$, so $r_4 = 3.
$r_6 \ne 1, 3$, so $r_6 = 5.
$r_3 = 5 mod 3 = 2.
Values used: 1,3,5,2. $r_5$ from remaining: {0,1,2,3,4} minus {1,2,3,5} = {0}. $r_5 = 0.

Great, confirmed.

Now count.

Total = 33.

Actually let me recount carefully.

$n \equiv 35 \pmod{60}$, $1 \le n \le 999$.
n = 35 + 60k, k ≥ 0.
35 + 60k ≤ 999.
60k ≤ 964.
k ≤ 16.066...
k = 0 to 16: 17 values.

$n \equiv 58 \pmod{60}$, $1 \le n \le 999$.
n = 58 + 60k.
58 + 60k ≤ 999.
60k ≤ 941.
k ≤ 15.68.
k = 0 to 15: 16 values.

Total = 33.

Let me verify a few more values to be safe.

n=95 (35+60): 
95 mod 2 = 1
95 mod 3 = 95-93=2
95 mod 4 = 95-92=3
95 mod 5 = 0
95 mod 6 = 95-90=5
Distinct: 1,2,3,0,5 ✓

n=995 (35+960):
995 mod 2 = 1
995 mod 3: 995 = 993+2, 993=3*331, so 2
995 mod 4: 995 = 992+3, 992=4*248, so 3
995 mod 5 = 0
995 mod 6: 995 = 990+5, 990=6*165, so 5
✓

n=958 (58+900):
958 mod 2 = 0
958 mod 3: 958 = 957+1, 957=3*319, so 1
958 mod 4: 958 = 956+2, 956=4*239, so 2
958 mod 5: 958 = 955+3, so 3
958 mod 6: 958 = 954+4, 954=6*159, so 4
✓

Great.

Answer: 33.