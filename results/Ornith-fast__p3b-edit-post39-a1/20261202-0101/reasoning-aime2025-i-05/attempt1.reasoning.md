We need to find 8-digit numbers using digits 1-8 exactly once, divisible by 22.

A number is divisible by 22 if it's divisible by both 2 and 11.

Divisibility by 2: last digit must be even. Even digits available: 2, 4, 6, 8.

Divisibility by 11: The alternating sum of digits must be divisible by 11.

For an 8-digit number with digits $d_1 d_2 d_3 d_4 d_5 d_6 d_7 d_8$, the alternating sum is $(d_1 - d_2 + d_3 - d_4 + d_5 - d_6 + d_7 - d_8)$ or we can define it as sum of digits in odd positions minus sum of digits in even positions.

Let me define: positions 1,3,5,7 are "odd positions" and positions 2,4,6,8 are "even positions".

The alternating sum = (sum of odd-position digits) - (sum of even-position digits).

Total sum of digits 1+2+...+8 = 36.

Let $S_o$ = sum of digits in odd positions, $S_e$ = sum of digits in even positions. Then $S_o + S_e = 36$.

For divisibility by 11: $S_o - S_e \equiv 0 \pmod{11}$.

$S_o - S_e = 2S_o - 36 \equiv 0 \pmod{11}$.

$2S_o \equiv 36 \equiv 3 \pmod{11}$ (since 36 = 33+3).

$2S_o \equiv 3 \pmod{11}$. Multiply by inverse of 2 mod 11, which is 6 (since 2*6=12≡1).

$S_o \equiv 3 \times 6 = 18 \equiv 7 \pmod{11}$.

$S_o$ ranges from minimum sum of 4 digits to maximum. Minimum: 1+2+3+4=10. Maximum: 5+6+7+8=26.

So $S_o$ between 10 and 26. $S_o \equiv 7 \pmod{11}$: possible values are 7 (too small), 18. So $S_o = 18$.

Then $S_e = 18$ as well. Both odd and even position sums equal 18.

Wait, let me double check: $S_o - S_e = 18 - 18 = 0$, divisible by 11. Yes.

Also could $S_o = 7$? No, minimum is 10. Could $S_o = 29$? No, max is 26. So only $S_o = 18$.

So we need to partition digits 1-8 into two groups of 4, each summing to 18. One group goes to odd positions, other to even positions.

Let me find all ways to choose 4 digits from {1,...,8} that sum to 18.

Total ways: We need subsets of size 4 summing to 18.

Let me enumerate. Digits 1-8.

Subsets of size 4 summing to 18:

Let me list systematically. The complement also sums to 18 (since total is 36). So these come in complementary pairs.

Let me find all 4-subsets summing to 18.

Start with smallest digit 1:
- 1 + ? + ? + ? = 18, so other three sum to 17, from {2,...,8}.
  - 2 + ? + ? = 15 from {3,...,8}: 
    - 3 + ? + ? = 12 from {4,...,8}: 
      - 4 + 8 = 12: 1,2,3,4,8? wait need 4 digits total. Let me redo.

Let me just enumerate 4-subsets of {1,2,3,4,5,6,7,8} summing to 18.

I'll list them:

With 1,2: remaining two sum to 15 from {3,4,5,6,7,8}: (7,8)=15. So {1,2,7,8}.
With 1,3: remaining two sum to 14 from {4,5,6,7,8}: (6,8)=14. So {1,3,6,8}. Also (7,7) no. So {1,3,6,8}.
  Wait, 5+9 no. Let's see pairs from {4,5,6,7,8} summing to 14: (6,8)=14, (7,7) invalid. So just {1,3,6,8}.
With 1,4: remaining two sum to 13 from {5,6,7,8}: (5,8)=13, (6,7)=13. So {1,4,5,8}, {1,4,6,7}.
With 1,5: remaining two sum to 12 from {6,7,8}: (6,7)? no that's 13. (4,8) but 4<5. Pairs from {6,7,8} summing to 12: none (6+7=13, 6+8=14, 7+8=15). Actually wait we need digits > 5 to avoid duplicates: {6,7,8}. No pair sums to 12. So none.
  Actually, we could also have digits not necessarily increasing but to avoid double counting we require increasing order. With 1,5, next two must be from {6,7,8} and sum to 12: none. So stop.
With 2,3: remaining two sum to 13 from {4,5,6,7,8}: (5,8)=13, (6,7)=13. So {2,3,5,8}, {2,3,6,7}.
With 2,4: remaining two sum to 12 from {5,6,7,8}: (5,7)=12. So {2,4,5,7}. (4,8) but 4 used. (6,6) no. So {2,4,5,7}.
  Also (5,7), (6,6) invalid. Just {2,4,5,7}.
With 2,5: remaining two sum to 11 from {6,7,8}: (none, 6+7=13). Actually {6,7,8} pairs: 6+7=13,6+8=14,7+8=15. None = 11. So none.
With 3,4: remaining two sum to 11 from {5,6,7,8}: (5,6)=11. So {3,4,5,6}. (3,8) no 3 used. (4,7) 4 used. So {3,4,5,6}.
  Also (5,6)=11. Just one.
With 3,5: remaining two sum to 10 from {6,7,8}: none (6+7=13). Actually need sum 10 from {6,7,8}: none. So stop.

Let me also check with 2,6: remaining two sum to 10 from {7,8}: 7+8=15 no. And digits must be > 6. So {7,8} sum 15. None.

Let me also reconsider. I want to make sure I get all. Let me recount the ones found:

{1,2,7,8} sum = 18. ✓
{1,3,6,8} sum = 18. ✓
{1,4,5,8} sum = 18. ✓
{1,4,6,7} sum = 18. ✓
{2,3,5,8} sum = 18. ✓
{2,3,6,7} sum = 18. ✓
{2,4,5,7} sum = 18. ✓
{3,4,5,6} sum = 18. ✓

Let me verify I haven't missed any. Let me check the complements:
{1,2,7,8} complement {3,4,5,6} ✓ (both in list)
{1,3,6,8} complement {2,4,5,7} ✓
{1,4,5,8} complement {2,3,6,7} ✓
{1,4,6,7} complement {2,3,5,8} ✓

Great, 8 subsets, 4 complementary pairs.

So there are 8 ways to choose which 4 digits go to odd positions (and the rest to even positions). For each such partition, we need to count arrangements such that the last digit is even.

Wait, but we need the whole number divisible by 22. The last digit (position 8, even position) must be even.

Let me think. We have a partition of {1..8} into set A (odd positions 1,3,5,7) and set B (even positions 2,4,6,8), each summing to 18. There are 8 such partitions (choosing which 4-subset is A). For each partition, the number of arrangements = (arrangements of A in odd positions) × (arrangements of B in even positions) = 4! × 4! = 24 × 24 = 576. But we need the last digit (position 8, which is an even position, so a digit from B) to be even.

So for each partition, we need to count arrangements where position 8 is even.

Position 8 is in the even positions (set B). So the digit at position 8 must be an even digit, and it's from B.

Let me reconsider. Among the 8 digits, even digits are 2,4,6,8. They're distributed between A and B.

For each partition (A, B), the number of valid arrangements where last digit is even:
- The last digit must be an even digit from B.
- Choose which even digit from B goes to position 8.
- Arrange remaining 3 digits of A in the 4 odd positions: 4! ways.
- Arrange remaining 3 digits of B in positions 2,4,6: 3! ways.

So count = (number of even digits in B) × 4! × 3!.

So total N = sum over all 8 partitions of (even digits in B) × 24 × 6 = sum × 144.

Wait, but we need to be careful. Let me reconsider whether both A and B are interchangeable. Actually, the partition into "odd positions" and "even positions" matters. When I choose A as the odd-position set, B is the even-position set. The last digit is at position 8 ∈ even positions = B. So we need even digit in B.

But actually, we could also have chosen B as odd-position set and A as even-position set. But that's a different partition. Let me recount.

The 8 four-subsets each summing to 18: there are 8 of them. Each corresponds to choosing the odd-position set A. The remaining is B (even-position set). Since we're summing over all 8 choices of A, each unordered partition {A,B} is counted twice (once with A as odd set, once with B as odd set).

So for the total count, I should sum over all 8 ordered choices.

Let me compute for each of the 8 subsets (as A = odd positions), the number of even digits in B = 8 - (even digits in A).

Even digits: 2,4,6,8.

For each subset A, count even digits in A, then even in B = 4 - (even in A).

1. A = {1,2,7,8}: even in A = {2,8} = 2. Even in B = 4-2 = 2.
2. A = {1,3,6,8}: even in A = {6,8} = 2. Even in B = 2.
3. A = {1,4,5,8}: even in A = {4,8} = 2. Even in B = 2.
4. A = {1,4,6,7}: even in A = {4,6} = 2. Even in B = 2.
5. A = {2,3,5,8}: even in A = {2,8} = 2. Even in B = 2.
6. A = {2,3,6,7}: even in A = {2,6} = 2. Even in B = 2.
7. A = {2,4,5,7}: even in A = {2,4} = 2. Even in B = 2.
8. A = {3,4,5,6}: even in A = {4,6} = 2. Even in B = 2.

Interesting, every subset has exactly 2 even digits! That makes sense because... hmm, is that always the case? Let me think. 

Actually, each 4-subset summing to 18 has exactly 2 even digits. Let me verify: The even digits are 2,4,6,8 (sum 20). Odd digits 1,3,5,7 (sum 16). A subset of 4 digits summing to 18.

If a subset has k even digits, then it has 4-k odd digits. The sum of even digits chosen + sum of odd digits chosen = 18.

Hmm, it's not immediately obvious each has exactly 2. But from enumeration, all 8 subsets have exactly 2 even digits. Let me double-check one: {1,2,7,8}: evens 2,8 → 2 evens. {3,4,5,6}: evens 4,6 → 2 evens. Yes.

Actually, let me think about why. Consider the complementary structure. Hmm, let me just trust enumeration. All 8 subsets have exactly 2 even digits.

So for each of the 8 partitions, even in B = 2. So each contributes 2 × 144 = 288.

Total N = 8 × 288 = 2304.

Wait let me recompute. For each partition (choice of A), count = (even in B) × 4! × 3! = 2 × 24 × 6 = 288.

Sum over 8 partitions: 8 × 288 = 2304.

So N = 2304.

Difference between N and 2025: 2304 - 2025 = 279.

Let me double-check the logic.

Total 8-digit permutations: 40320. Divisible by 22 means divisible by 2 and 11.

Divisibility by 11: alternating sum divisible by 11. We found $S_o = S_e = 18$.

Number of permutations with $S_o = S_e = 18$: We need to place 4 digits summing to 18 in odd positions and the complementary 4 in even positions.

Number of ways: choose which 4-subset (summing to 18) goes to odd positions: 8 ways. Then arrange: 4! for odd positions, 4! for even positions. Total = 8 × 24 × 24 = 8 × 576 = 4608.

Now among these, we need last digit even. By symmetry, fraction with last digit even... Let's just count directly.

Total permutations with $S_o = S_e = 18$: 4608. Among these, how many have last digit even?

The last digit is at position 8 (even position). Among all 4608 permutations, the last digit is uniformly... hmm not exactly uniform because of the constraint. Let me just count directly as I did.

For each partition (A odd, B even), arrangements with position 8 even: position 8 gets an even digit from B. Even digits in B = 2. Choose that digit (2 ways), arrange remaining 3 in B's even positions (positions 2,4,6): 3! = 6 ways. Arrange A in odd positions: 4! = 24 ways. Total per partition: 2 × 6 × 24 = 288.

8 partitions: 2304.

Alternatively, by symmetry: among 4608 permutations, each permutation has a digit at position 8. The digit at position 8 is even in some fraction. Let's compute: total even digits across all positions... Actually let me just verify with the direct count.

Total arrangements with $S_o=S_e=18$ is 4608. For each, position 8 has some digit. Sum over all permutations of [indicator position 8 is even]. 

By symmetry between the 4608 permutations... hmm, let me think. Actually let me just trust the direct computation.

Actually, let me reconsider. Let me recompute using a cleaner symmetry argument to double check.

We have 8 partitions (choice of A). For each, 4!×4! = 576 total arrangements. Among these, how many have last digit even?

The last digit is one of the 4 digits in B. Among B's 4 digits, how many are even? We said 2. So probability that a random arrangement has last digit even = 2/4 = 1/2. So 576 × 1/2 = 288. ✓.

Total = 8 × 288 = 2304. ✓.

So N = 2304.

Difference: 2304 - 2025 = 279.

Let me just double-check the divisibility by 11 condition once more.

Alternating rule: For a number with digits $d_1 d_2 \ldots d_8$ (left to right), it's divisible by 11 iff $(d_1 - d_2 + d_3 - d_4 + d_5 - d_6 + d_7 - d_8) \equiv 0 \pmod{11}$.

This equals (sum of digits at odd positions) - (sum of digits at even positions) = $S_o - S_e$.

We need $S_o - S_e \equiv 0 \pmod {11}$.

$S_o + S_e = 36$. $S_o - S_e = 2 S_o - 36$.

$2S_o - 36 \equiv 0 \pmod{11}$ → $2 S_o \equiv 36 \equiv 3 \pmod {11}$ → $S_o \equiv 3 \cdot 6 = 18 \equiv 7 \pmod {11}$.

$S_o \in \{10, ..., 26\}$. $S_o \equiv 7 \pmod{11}$: $S_o = 7$ (no), $S_o = 18$ (yes), $S_o = 29$ (no). So $S_o = 18$. ✓.

Great.

So N = 2304, difference = 279.

Actually, let me reconsider whether the problem counts "positive integers that use each of the digits 1-8 exactly once" — yes, these are 8-digit numbers, all permutations of 1-8. Since 0 is not used, no leading zero issue.

So N = 2304.

2304 - 2025 = 279.

The answer is 279.

Let me just re-examine the count of 4-subsets summing to 18 to be sure there are exactly 8.

4-subsets of {1,...,8} summing to 18. Total number of 4-subsets is C(8,4) = 70. Let me count those summing to 18.

I'll be systematic. Let the subset be {a<b<c<d}.

d can be 5,6,7,8 (since need 4 distinct, max d... if d=5, then a,b,c <5, max is 2+3+4+5=14 <18, so d≥6).

Actually let's just enumerate by d:

d=8: need a<b<c<8 with a+b+c=10.
  c can be up to 7.
  c=7: a+b=3, a<b<7: (1,2). → {1,2,7,8}
  c=6: a+b=4, a<b<6: (1,3). → {1,3,6,8}
  c=5: a+b=5, a<b<5: (1,4),(2,3). → {1,4,5,8},{2,3,5,8}
  c=4: a+b=6, a<b<4: (2,4)? no b<4 so b≤3, a<b, a+b=6: (3,3) no. Max a+b with b<4: 2+3=5<6. none.
  So d=8 gives: {1,2,7,8},{1,3,6,8},{1,4,5,8},{2,3,5,8}. (4 subsets)

d=7: need a+b+c=11, a<b<c<7 (c≤6).
  c=6: a+b=5, a<b<6: (1,4),(2,3). → {1,4,6,7},{2,3,6,7}
  c=5: a+b=6, a<b<5: (1,5)? b<5 so b≤4, a<b, a+b=6: (2,4). → {2,4,5,7}. (1,5) invalid since b=5 not <5. 
  c=4: a+b=7, a<b<4: b≤3, a+b=7 impossible (max 2+3=5). none.
  So d=7 gives: {1,4,6,7},{2,3,6,7},{2,4,5,7}. (3 subsets)

d=6: need a+b+c=12, a<b<c<6 (c≤5).
  c=5: a+b=7, a<b<5: (3,4). → {3,4,5,6}. (2,5) invalid b<5. 
  c=4: a+b=8, a<b<4: max 2+3=5<8. none.
  So d=6 gives: {3,4,5,6}. (1 subset)

d=5: need a+b+c=13, a<b<c<5 (c≤4). Max 2+3+4=9<13. none.

Total: 4+3+1 = 8 subsets. ✓.

Great, confirmed 8 subsets.

So N = 2304. Answer: 2304 - 2025 = 279.

The answer is 279.