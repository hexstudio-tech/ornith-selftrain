I need to find positive integers $n < 1000$ such that the remainders when divided by 2, 3, 4, 5, 6 are all distinct.

Let me denote:
- $r_2 = n \bmod 2$ (range 0-1)
- $r_3 = n \bmod 3$ (range 0-2)
- $r_4 = n \bmod 4$ (range 0-3)
- $r_5 = n \bmod 5$ (range 0-4)
- $r_6 = n \bmod 6$ (range 0-5)

All five must be distinct.

Let me think about constraints.

First, $r_2 \in \{0, 1\}$.
$r_3 \in \{0, 1, 2\}$.
$r_4 \in \{0, 1, 2, 3\}$.
$r_5 \in \{0, 1, 2, 3, 4\}$.
$r_6 \in \{0, 1, 2, 3, 4, 5\}$.

Note relationships:
- $r_2 = r_4 \bmod 2 = r_6 \bmod 2$. So $r_4 \equiv r_2 \pmod 2$ and $r_6 \equiv r_2 \pmod 2$.
- $r_3 = r_6 \bmod 3$. So $r_6 \equiv r_3 \pmod 3$.
- $r_5$ is independent-ish (mod 5).

Since all distinct, let's think.

$r_2 \in \{0,1\}$.

Case analysis. Let me consider based on $r_2$.

Since $r_4 \equiv r_2 \pmod 2$ and $r_6 \equiv r_2 \pmod 2$.

Subcase A: $r_2 = 0$.
Then $r_4$ is even: $r_4 \in \{0, 2\}$.
$r_6$ is even: $r_6 \in \{0, 2, 4\}$.
$r_3 \in \{0,1,2\}$ with $r_6 \equiv r_3 \pmod 3$.
$r_5 \in \{0,1,2,3,4\}$.

All distinct.

Let me enumerate.

$r_2 = 0$.

$r_4 \in \{0, 2\}$.

Since $r_2 = 0$, and $r_4 \neq 0$ (distinct), so $r_4 = 2$.

Wait, $r_4$ even and $\neq 0$ (since $r_2 = 0$). So $r_4 = 2$.

$r_6 \in \{0, 2, 4\}$, all $\neq$ existing values. Existing: $r_2 = 0, r_4 = 2$.
- $r_6 = 0$: conflicts with $r_2$. No.
- $r_6 = 2$: conflicts with $r_4$. No.
- $r_6 = 4$: OK so far.

So $r_6 = 4$.

Now $r_6 = 4$, $r_3 \equiv 4 \equiv 1 \pmod 3$, so $r_3 \in \{1\}$ (since $r_3 \in \{0,1,2\}$, $r_3 = 1$). Check $r_3 = 1 \neq$ existing.

Existing: $r_2=0, r_3=1, r_4=2, r_6=4$.

$r_5 \in \{0,1,2,3,4\}$, distinct from these. Used: 0,1,2,4. Available: 3.

So $r_5 = 3$.

Now solve via CRT:
$n \equiv 0 \pmod 2$
$n \equiv 1 \pmod 3$
$n \equiv 2 \pmod 4$
$n \equiv 3 \pmod 5$
$n \equiv 4 \pmod 6$

Let me solve.

From mod 4: $n \equiv 2 \pmod 4$. This gives $n$ even, consistent with mod 2.

$n \equiv 2 \pmod 4$.

$n \equiv 1 \pmod 3$.

Combine mod 4 and mod 3 (mod 12):
$n = 4k + 2$. $4k + 2 \equiv 1 \pmod 3 \Rightarrow 4k \equiv -1 \equiv 2 \pmod 3 \Rightarrow k \equiv 2 \pmod 3$ (since $4 \equiv 1$). So $k = 3m + 2$, $n = 4(3m+2)+2 = 12m + 10$. So $n \equiv 10 \pmod{12}$.

Now mod 5: $n \equiv 3 \pmod 5$.
$n = 12m + 10 \equiv 3 \pmod 5$. $12m + 10 \equiv 2m + 0 \pmod 5$. Wait $12 \equiv 2$, $10 \equiv 0$. So $2m \equiv 3 \pmod 5$. Multiply by inverse of 2 mod 5 = 3: $m \equiv 9 \equiv 4 \pmod 5$. So $m = 5p + 4$, $n = 12(5p+4) + 10 = 60p + 48 + 10 = 60p + 58$.

Check mod 6: $n \equiv 4 \pmod 6$. $n = 60p + 58$. $60p \equiv 0 \pmod 6$. $58 = 54 + 4 \equiv 4 \pmod 6$. 

So $n \equiv 58 \pmod{60}$.

Now mod 6 check done.

So one family: $n \equiv 58 \pmod{60}$.

Subcase B: $r_2 = 1$.
Then $r_4$ odd: $r_4 \in \{1, 3\}$.
$r_6$ odd: $r_6 \in \{1, 3, 5\}$.
$r_3 \in \{0,1,2\}$ with $r_6 \equiv r_3 \pmod 3$.
$r_5 \in \{0,1,2,3,4\}$.

$r_2 = 1$.

$r_4$ odd, $\neq 1$ (since $r_2=1$), so $r_4 = 3$.

$r_6$ odd, distinct from 1, 3. Options: 5 (since 1 and 3 used). $r_6 = 5$.

$r_6 = 5$, $r_3 \equiv 5 \equiv 2 \pmod 3$, so $r_3 = 2$.

Existing: $r_2=1, r_3=2, r_4=3, r_6=5$.

$r_5 \in \{0,1,2,3,4\}$ distinct from used {1,2,3,5}. Available: 0, 4.

Two options: $r_5 = 0$ or $r_5 = 4$.

Option B1: $r_5 = 0$.
$n \equiv 1 \pmod 2$
$n \equiv 2 \pmod 3$
$n \equiv 3 \pmod 4$
$n \equiv 0 \pmod 5$
$n \equiv 5 \pmod 6$

Combine mod 4 and mod 3:
$n = 4k+3$. $4k+3 \equiv 2 \pmod 3 \Rightarrow 4k \equiv -1 \equiv 2 \pmod 3 \Rightarrow k \equiv 2 \pmod 3$. $k = 3m+2$, $n = 12m + 11$. So $n \equiv 11 \pmod{12}$.

Check mod 6: $12m+11 \equiv 0 + 5 = 5 \pmod 6$. Good, consistent with $r_6=5$.

Now mod 5: $n \equiv 0 \pmod 5$.
$12m + 11 \equiv 0 \pmod 5$. $12 \equiv 2$, $11 \equiv 1$. $2m + 1 \equiv 0 \Rightarrow 2m \equiv -1 \equiv 4 \Rightarrow m \equiv 2 \pmod 5$ (inverse of 2 is 3, $m \equiv 3 \cdot 4 = 12 \equiv 2$). $m = 5p+2$, $n = 12(5p+2)+11 = 60p + 24 + 11 = 60p + 35$.

So $n \equiv 35 \pmod{60}$.

Option B2: $r_5 = 4$.
$n \equiv 1 \pmod 2$
$n \equiv 2 \pmod 3$
$n \equiv 3 \pmod 4$
$n \equiv 4 \pmod 5$
$n \equiv 5 \pmod 6$

mod 12: $n \equiv 11 \pmod{12}$ (same as before).

mod 5: $12m + 11 \equiv 4 \pmod 5$. $2m + 1 \equiv 4 \Rightarrow 2m \equiv 3 \Rightarrow m \equiv 3 \cdot 3 = 9 \equiv 4 \pmod 5$. $m = 5p + 4$, $n = 12(5p+4)+11 = 60p + 48 + 11 = 60p + 59$.

So $n \equiv 59 \pmod{60}$.

So three families:
1. $n \equiv 58 \pmod{60}$
2. $n \equiv 35 \pmod{60}$
3. $n \equiv 59 \pmod{60}$

Now count positive integers < 1000.

Family 1: $n \equiv 58 \pmod{60}$.
$n = 58, 118, 178, ..., < 1000$.
Largest: $58 + 60k < 1000$. $60k < 942$. $k < 15.7$. $k = 0..15$. That's 16 values.
Check: $k=15$: $58 + 900 = 958 < 1000$. $k=16$: $58+960=1018 > 1000$. So 16 values.

Family 2: $n \equiv 35 \pmod{60}$.
$n = 35, 95, ..., < 1000$.
$35 + 60k < 1000$. $60k < 965$. $k < 16.08$. $k = 0..16$. 17 values.
Check: $k=16$: $35 + 960 = 995 < 1000$. $k=17$: $35+1020 = 1055 > 1000$. So 17 values.

Family 3: $n \equiv 59 \pmod{60}$.
$n = 59, 119, ..., < 1000$.
$59 + 60k < 1000$. $60k < 941$. $k < 15.68$. $k = 0..15$. 16 values.
Check: $k=15$: $59 + 900 = 959 < 1000$. $k=16$: $59 + 960 = 1019 > 1000$. So 16 values.

Total: 16 + 17 + 16 = 49.

Wait, let me double-check by verifying a few values.

Verify $n = 58$:
$58 / 2 = 29$ r 0. ✓
$58 / 3 = 19$ r 1. ✓
$58 / 4 = 14$ r 2. ✓
$58 / 5 = 11$ r 3. ✓
$58 / 6 = 9$ r 4. ✓
Remainders: 0,1,2,3,4. Distinct! ✓

Verify $n = 35$:
$35/2 = 17$ r 1.
$35/3 = 11$ r 2.
$35/4 = 8$ r 3.
$35/5 = 7$ r 0.
$35/6 = 5$ r 5.
Remainders: 1,2,3,0,5. Distinct! ✓

Verify $n = 59$:
$59/2 = 29$ r 1.
$59/3 = 19$ r 2.
$59/4 = 14$ r 3.
$59/5 = 11$ r 4.
$59/6 = 9$ r 5.
Remainders: 1,2,3,4,5. Distinct! ✓

Let me verify a couple more to be sure, including boundary.

$n = 95$:
$95/2 = 47$ r 1.
$95/3 = 31$ r 2.
$95/4 = 23$ r 3.
$95/5 = 19$ r 0.
$95/6 = 15$ r 5.
1,2,3,0,5. Distinct ✓.

$n = 995$:
$992/... $ let me compute. $995/2 = 497$ r 1.
$995/3 = 331$ r 2 (3*331=993, r 2).
$995/4 = 248$ r 3 (4*248=992, r 3).
$995/5 = 199$ r 0.
$995/6 = 165$ r 5 (6*165=990, r 5).
1,2,3,0,5. Distinct ✓.

$n = 958$:
$958/2 = 479$ r 0.
$958/3 = 319$ r 1 (3*319=957, r1).
$958/4 = 239$ r 2 (4*239=956, r2).
$958/5 = 191$ r 3 (5*191=955, r3).
$958/6 = 159$ r 4 (6*159=954, r4).
0,1,2,3,4. Distinct ✓.

$n = 959$:
$959/2 = 479$ r 1.
$959/3 = 319$ r 2 (957, r2).
$959/4 = 239$ r 3 (956, r3).
$959/5 = 191$ r 4 (955, r4).
$959/6 = 159$ r 5 (954, r5).
1,2,3,4,5. Distinct ✓.

Now let me count carefully.

Family 1: 58, 118, ..., 958. Number = (958-58)/60 + 1 = 900/60 + 1 = 15 + 1 = 16.

Family 2: 35, 95, ..., 995. Number = (995-35)/60 + 1 = 960/60 + 1 = 16 + 1 = 17.

Family 3: 59, 119, ..., 959. Number = (959-59)/60 + 1 = 900/60 + 1 = 16.

Total = 16 + 17 + 16 = 49.

Let me double check the counts by listing a few of each.

Family 1 (≡58): 58, 118, 178, 238, 298, 358, 418, 478, 538, 598, 658, 718, 778, 838, 898, 958. Count: 16. ✓

Family 2 (≡35): 35, 95, 155, 215, 275, 335, 395, 455, 515, 575, 635, 695, 755, 815, 875, 935, 995. Count: 17. ✓

Family 3 (≡59): 59, 119, 179, 239, 299, 359, 419, 479, 539, 599, 659, 719, 779, 839, 899, 959. Count: 16. ✓

Total = 49.

Let me also verify a sample from family 2 middle, e.g., n = 635.
$635/2 = 317$ r 1.
$635/3 = 211$ r 2 (633, r2).
$635/4 = 158$ r 3 (632, r3).
$635/5 = 127$ r 0.
$635/6 = 105$ r 5 (630, r5).
1,2,3,0,5. Distinct ✓.

Great. The answer is 49.