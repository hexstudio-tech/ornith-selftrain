We need to find 8-digit numbers using digits 1-8 exactly once, divisible by 22.

Divisible by 22 means divisible by 2 and by 11.

Divisible by 2: last digit is even (2, 4, 6, 8).

Divisible by 11: alternating sum divisible by 11.

Let the digits be $d_1 d_2 d_3 d_4 d_5 d_6 d_7 d_8$.

Alternating sum for divisibility by 11: $d_1 - d_2 + d_3 - d_4 + d_5 - d_6 + d_7 - d_8$.

This should be divisible by 11.

Sum of all digits = 1+2+...+8 = 36.

Let $S_{odd} = d_1 + d_3 + d_5 + d_7$ (odd positions) and $S_{even} = d_2 + d_4 + d_6 + d_8$ (even positions).

$S_{odd} + S_{even} = 36$.

Alternating sum $= S_{odd} - S_{even}$.

We need $S_{odd} - S_{even} \equiv 0 \pmod{11}$.

$S_{odd} - S_{even} = 2 S_{odd} - 36$.

We need $2 S_{odd} - 36 \equiv 0 \pmod{11}$.

$2 S_{odd} \equiv 36 \equiv 3 \pmod{11}$ (since 36 = 33+3).

$S_{odd} \equiv 3 \cdot 6 \pmod{11}$ (inverse of 2 mod 11 is 6).

$3 \cdot 6 = 18 \equiv 7 \pmod{11}$.

So $S_{odd} \equiv 7 \pmod{11}$.

$S_{odd}$ ranges: minimum sum of 4 distinct digits from 1-8 = 1+2+3+4 = 10, max = 5+6+7+8 = 26.

Values $\equiv 7 \pmod{11}$ in range [10, 26]: 18 (since 7 is below, 18, then 29 above).

Wait, 7, 18, 29. In [10,26]: 18.

So $S_{odd} = 18$, $S_{even} = 18$.

Alternating sum = 0, divisible by 11. Good.

Now we need: partition the digits into two sets of 4, each summing to 18, with odd positions getting one set, even positions getting the other. The last digit $d_8$ must be even.

First, find all 4-subsets of {1,...,8} summing to 18.

Let me enumerate.

Subsets of size 4 from {1,2,3,4,5,6,7,8} summing to 18.

Let me list systematically.

We need $a<b<c<d$, sum = 18.

Start with smallest.

1,2,...: 1+2+c+d=18 => c+d=15, c>2.
Pairs (c,d) with c<d, c≥3, c+d=15: (3,12)no, (4,11)no, (5,10)no, (6,9)no, (7,8). So (1,2,7,8). Sum 18. ✓
Actually c+d=15 with c<d, both ≤8, c≥3: (7,8). Only one.

1,3,...: 1+3+c+d=18 => c+d=14, c>3.
Pairs: (4,10)no,(5,9)no,(6,8): yes (1,3,6,8). (7,7)no. So (1,3,6,8).
Wait c≥4: (6,8) sum 14. Also (5,9) no, (4,10) no. So (1,3,6,8).

Hmm wait let me be systematic. Let me just enumerate all 4-subsets summing to 18.

I'll iterate over the largest element d from 8 down.

d=8:
Need a+b+c=10 with a<b<c<8, i.e., a,b,c ≤7.
Triples from {1..7} summing to 10:
1+2+7=10 ✓ → (1,2,7,8)
1+3+6=10 ✓ → (1,3,6,8)
1+4+5=10 ✓ → (1,4,5,8)
2+3+5=10 ✓ → (2,3,5,8)
2+4+4 no.
3+... 3+? need sum 7 with 3<b<c<8: 3+? no wait c>3.
Actually let me redo: triples a<b<c, all ≤7, sum 10.
a=1:
 b=2: c=7 ✓
 b=3: c=6 ✓
 b=4: c=5 ✓
 b=5: c=4 no (c>b)
a=2:
 b=3: c=5 ✓
 b=4: c=4 no
a=3:
 b=4: c=3 no
So triples: (1,2,7),(1,3,6),(1,4,5),(2,3,5).
d=8 subsets: (1,2,7,8),(1,3,6,8),(1,4,5,8),(2,3,5,8).

d=7:
Need a+b+c=11 with a<b<c<7, i.e., a,b,c ≤6.
Triples from {1..6} sum 11:
a=1:
 b=2: c=8 no (>6)
 b=3: c=7 no
 b=4: c=6 ✓ → (1,4,6)
 b=5: c=5 no
a=2:
 b=3: c=6 ✓ → (2,3,6)
 b=4: c=5 ✓ → (2,4,5)
a=3:
 b=4: c=4 no
So triples: (1,4,6),(2,3,6),(2,4,5).
d=7 subsets: (1,4,6,7),(2,3,6,7),(2,4,5,7).

d=6:
Need a+b+c=12 with a<b<c<6, i.e., ≤5.
Max triple with ≤5: 3+4+5=12 ✓ → (3,4,5).
Others: a=1: b+c=11, b<c≤5: (5,6) no (6>5)... (b,c) with c≤5: max b+c=4+5=9<11. No.
a=2: b+c=10, ≤5: (5,5) no. No.
a=3: b+c=9, b<c≤5: (4,5) ✓.
So only (3,4,5).
d=6 subset: (3,4,5,6).

Total subsets summing to 18:
1. {1,2,7,8}
2. {1,3,6,8}
3. {1,4,5,8}
4. {2,3,5,8}
5. {1,4,6,7}
6. {2,3,6,7}
7. {2,4,5,7}
8. {3,4,5,6}

That's 8 subsets. Each has complement also summing to 18. Let's verify complements:
1. {1,2,7,8} complement {3,4,5,6} = subset 8. ✓
2. {1,3,6,8} complement {2,4,5,7} = subset 7. ✓
3. {1,4,5,8} complement {2,3,6,7} = subset 6. ✓
4. {2,3,5,8} complement {1,4,6,7} = subset 5. ✓

So 4 complementary pairs.

Now, for each partition (odd set, even set), we count arrangements where last digit is even.

The last digit $d_8$ is in the even set and must be even.

For a given partition (odd positions set $O$, even positions set $E$):
Number of arrangements = (permutations of O in odd positions) × (permutations of E in even positions) with $d_8$ even.

Actually total arrangements for partition = 4! × 4! but with constraint on last digit.

Let me count: choose $d_8$ from even digits in E. Then arrange remaining 3 in even positions (3!), arrange O in odd positions (4!).

So count = (# even digits in E) × 3! × 4!.

Wait, but we need to be careful. For each complementary pair, we can assign either set to odd positions and the other to even positions. Both assignments are valid (since both sets sum to 18). So each pair gives 2 partitions.

For each partition, count = (number of even digits in E) × 3! × 4!.

Let me compute for each.

3! = 6, 4! = 24. Product 144.

Partition A: O = {1,2,7,8}, E = {3,4,5,6}.
Even digits in E: {4,6} → 2.
Count = 2 × 144 = 288.

Partition B: O = {3,4,5,6}, E = {1,2,7,8}.
Even digits in E: {2,8} → 2.
Count = 2 × 144 = 288.

Partition C: O = {1,3,6,8}, E = {2,4,5,7}.
Even in E: {2,4} → 2.
Count = 288.

Partition D: O = {2,4,5,7}, E = {1,3,6,8}.
Even in E: {6,8} → 2.
Count = 288.

Partition E: O = {1,4,5,8}, E = {2,3,6,7}.
Even in E: {2,6} → 2.
Count = 288.

Partition F: O = {2,3,6,7}, E = {1,4,5,8}.
Even in E: {4,8} → 2.
Count = 288.

Partition G: O = {2,3,5,8}, E = {1,4,6,7}.
Even in E: {4,6} → 2.
Count = 288.

Partition H: O = {1,4,6,7}, E = {2,3,5,8}.
Even in E: {2,8} → 2.
Count = 288.

Total N = 8 × 288 = 2304.

Wait, let me double check each even count.

Partition A: E = {3,4,5,6}. Even: 4,6. Count 2. ✓
Partition B: E = {1,2,7,8}. Even: 2,8. Count 2. ✓
Partition C: E = {2,4,5,7}. Even: 2,4. Count 2. ✓
Partition D: E = {1,3,6,8}. Even: 6,8. Count 2. ✓
Partition E: E = {2,3,6,7}. Even: 2,6. Count 2. ✓
Partition F: E = {1,4,5,8}. Even: 4,8. Count 2. ✓
Partition G: E = {1,4,6,7}. Even: 4,6. Count 2. ✓
Partition H: E = {2,3,5,8}. Even: 2,8. Count 2. ✓

Total N = 8 × 288 = 2304.

Difference from 2025: 2304 - 2025 = 279.

Let me double-check the arithmetic: 8 × 288 = 2304. 2304 - 2025 = 279.

Let me verify with a sanity check on a small example.

Check partition A: O={1,2,7,8}, E={3,4,5,6}.
Odd positions (1,3,5,7) get a permutation of {1,2,7,8}.
Even positions (2,4,6,8) get a permutation of {3,4,5,6}, with $d_8 \in \{4,6\}$.

E.g., O = 1,2,7,8 in positions 1,3,5,7: d1=1,d3=2,d5=7,d7=8.
E = 3,4,6,4... no. Let's pick d2=3,d4=5,d6=4,d8=6.
Number: 1 3 2 5 7 4 8 6 = 13257486.
Check: divisible by 2? ends in 6, yes.
Alternating sum: 1-3+2-5+7-4+8-6 = (1+2+7+8)-(3+4+5+6) = 18-18=0. Divisible by 11.
13257486 / 22 = 602613. Let me verify: 602613 × 22 = 602613×22 = 13257486. 602613×20=12052260, +602613×2=1205226, total 13257486. ✓

Great.

So N = 2304, difference = 279.

Actually, let me reconsider whether all 8 subsets are correct and the count is right.

Let me recount the 4-subsets summing to 18.

I'll verify each sums to 18:
1. 1+2+7+8 = 18 ✓
2. 1+3+6+8 = 18 ✓
3. 1+4+5+8 = 18 ✓
4. 2+3+5+8 = 18 ✓
5. 1+4+6+7 = 18 ✓
6. 2+3+6+7 = 18 ✓
7. 2+4+5+7 = 18 ✓
8. 3+4+5+6 = 18 ✓

Good, 8 subsets, 4 complementary pairs.

Each partition gives 288. Total 2304.

Difference: 2304 - 2025 = 279.

The answer is 279.