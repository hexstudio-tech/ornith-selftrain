We need to find the number of 8-digit permutations of 1,2,3,4,5,6,7,8 that are divisible by 22.

Divisibility by 22 = divisible by 2 and by 11.

Divisibility by 2: last digit is even.

Divisibility by 11: alternating sum of digits is divisible by 11.

Let positions be 1-8 from left to right. Alternating sum: (d1 - d2 + d3 - d4 + d5 - d6 + d7 - d8).

Actually for divisibility by 11, we sum digits in odd positions minus sum of digits in even positions, and check divisible by 11.

Positions (from left): 1,2,3,4,5,6,7,8.

Odd positions: 1,3,5,7 (four positions).
Even positions: 2,4,6,8 (four positions).

Let $S_{odd}$ = sum of digits in odd positions, $S_{even}$ = sum in even positions.

Total sum = 1+2+...+8 = 36.

$S_{odd} + S_{even} = 36$.

$S_{odd} - S_{even} \equiv 0 \pmod{11}$.

So $2 S_{odd} \equiv 36 \pmod{11}$. $36 \equiv 3 \pmod{11}$. So $2 S_{odd} \equiv 3 \pmod{11}$. Multiply by inverse of 2 mod 11, which is 6. $S_{odd} \equiv 18 \equiv 7 \pmod{11}$.

So $S_{odd} \equiv 7 \pmod{11}$.

$S_{odd}$ is sum of 4 distinct digits from 1-8. Min sum = 1+2+3+4 = 10. Max sum = 5+6+7+8 = 26.

Possible $S_{odd} \in \{7, 18, 29, ...\}$ in range. 7 is too small (min 10). 18 is in range. 29 too big (max 26). So $S_{odd} = 18$, $S_{even} = 18$.

So we need to choose 4 digits for odd positions summing to 18, rest to even positions summing to 18.

Now count the number of ways to partition.

We need subsets of size 4 from {1,...,8} summing to 18.

Let me enumerate subsets of size 4 summing to 18.

Digits 1-8. Choose 4 distinct summing to 18.

Let me list. We want a<b<c<d, a+b+c+d=18.

d=8: a+b+c=10 with a<b<c ≤7.
  - 1+2+7=10 → {1,2,7,8}
  - 1+3+6=10 → {1,3,6,8}
  - 1+4+5=10 → {1,4,5,8}
  - 2+3+5=10 → {2,3,5,8}
  - 2+4+4 no
  - 3+... 3+? a<b<c. Let's be systematic.
  a+b+c=10, a<b<c≤7.
  a=1:
    b=2: c=7 → {1,2,7}
    b=3: c=6 → {1,3,6}
    b=4: c=5 → {1,4,5}
    b=5: c=4 invalid (c>b)
  a=2:
    b=3: c=5 → {2,3,5}
    b=4: c=4 invalid
  a=3:
    b=4: c=3 invalid
  So with d=8: {1,2,7,8},{1,3,6,8},{1,4,5,8},{2,3,5,8}.

d=7: a+b+c=11 with a<b<c≤6.
  a=1:
    b=2: c=8 invalid (>6)
    b=3: c=7 invalid (>6)
    b=4: c=6 → {1,4,6}
    b=5: c=5 invalid
  a=2:
    b=3: c=6 → {2,3,6}
    b=4: c=5 → {2,4,5}
  a=3:
    b=4: c=4 invalid
  So with d=7: {1,4,6,7},{2,3,6,7},{2,4,5,7}.

d=6: a+b+c=12 with a<b<c≤5.
  a=1:
    b=2: c=9 invalid
    b=3: c=8 invalid
    b=4: c=7 invalid
    b=5: c=6 invalid (>5)
  a=2:
    b=3: c=7 invalid
    b=4: c=6 invalid
  a=3:
    b=4: c=5 → {3,4,5} sum=12 → {3,4,5,6}.
  Let me double-check: d=6, need a+b+c=12, c≤5.
  Max a+b+c with ≤5: 3+4+5=12. So {3,4,5,6}.
  Also check other combos:
  a=1: max b+c with b<c≤5: 4+5=9, a+9=10≠12. No.
  Actually let me just verify {3,4,5,6}=18. Yes.
  Any others with d=6? 
  Need a+b+c=12, a<b<c≤5.
  Possible c=5: a+b=7, a<b<5: (2,5)? b=5=c invalid. (3,4)→{3,4,5}. (1,6) invalid. So {3,4,5}.
  c=4: a+b=8, a<b<4: (3,5) invalid b. None (max 2+... ). Actually a<b<4 means b≤3. a+b=8 impossible.
  So only {3,4,5,6}.

So total subsets: 
{1,2,7,8},{1,3,6,8},{1,4,5,8},{2,3,5,8},{1,4,6,7},{2,3,6,7},{2,4,5,7},{3,4,5,6}.

That's 8 subsets.

For each subset, the odd positions get these 4 digits (4! arrangements) and even positions get the complement (4! arrangements).

But wait—we also need divisibility by 2: last digit (position 8, even position) must be even.

Hmm, so we need to count more carefully.

For each partition into odd-set O and even-set E (both sum 18), we arrange digits in odd positions and even positions, with the constraint that position 8 (an even position) is even.

Total arrangements for a partition = (arrangements of O in odd positions) × (arrangements of E in even positions) with the constraint that position 8 is even.

Let me think. Odd positions: 1,3,5,7. Even positions: 2,4,6,8.

We place the 4 digits of O into odd positions: 4! = 24 ways.
We place the 4 digits of E into even positions: 4! = 24 ways, but position 8 must be even.

Number of E-arrangements with position 8 even:
Count even digits in E. Let k = number of even digits in E. Then position 8 can be filled with one of k even digits, and remaining 3 even positions filled with remaining 3 digits in 3! = 6 ways. So k × 6 arrangements.

Wait, but we need to be careful: the total count = sum over partitions of [24 × (k_E × 6)] where k_E = number of even digits in E.

Actually total = 24 × 6 × sum over partitions of k_E = 144 × sum k_E.

Now compute for each partition the even-set E (complement of O) and count even digits in E.

The even digits overall: 2,4,6,8. Odd digits: 1,3,5,7.

Let me list each O and its complement E, count evens in E.

1. O={1,2,7,8}, E={3,4,5,6}. Evens in E: 4,6 → k=2.
2. O={1,3,6,8}, E={2,4,5,7}. Evens: 2,4 → k=2.
3. O={1,4,5,8}, E={2,3,6,7}. Evens: 2,6 → k=2.
4. O={2,3,5,8}, E={1,4,6,7}. Evens: 4,6 → k=2.
5. O={1,4,6,7}, E={2,3,5,8}. Evens: 2,8 → k=2.
6. O={2,3,6,7}, E={1,4,5,8}. Evens: 4,8 → k=2.
7. O={2,4,5,7}, E={1,3,6,8}. Evens: 6,8 → k=2.
8. O={3,4,5,6}, E={1,2,7,8}. Evens: 2,8 → k=2.

Interesting, each has k=2. Let me verify.

Actually, let me check: each O has some evens, each E has the rest.

Total evens = 4. Each partition splits evens between O and E.

1. O={1,2,7,8}: evens in O: 2,8 (2 evens). E evens: 4,6 (2). ✓
2. O={1,3,6,8}: evens: 6,8 (2). E evens: 2,4 (2). ✓
3. O={1,4,5,8}: evens: 4,8 (2). E evens: 2,6 (2). ✓
4. O={2,3,5,8}: evens: 2,8 (2). E evens: 4,6 (2). ✓
5. O={1,4,6,7}: evens: 4,6 (2). E evens: 2,8 (2). ✓
6. O={2,3,6,7}: evens: 2,6 (2). E evens: 4,8 (2). ✓
7. O={2,4,5,7}: evens: 2,4 (2). E evens: 6,8 (2). ✓
8. O={3,4,5,6}: evens: 4,6 (2). E evens: 2,8 (2). ✓

Great, each k=2.

So sum k_E = 8 × 2 = 16.

N = 144 × 16 = 2304.

Wait let me double check the formula.

For each partition:
- Arrange O in odd positions: 4! = 24.
- Arrange E in even positions with position 8 even: k × 3! = 2 × 6 = 12.

Per partition: 24 × 12 = 288.

Total N = 8 × 288 = 2304.

Let me recompute: 24 × 12 = 288. 8 × 288 = 2304.

So N = 2304.

Difference N - 2025 = 2304 - 2025 = 279.

Let me double-check the count of partitions and the logic.

Actually, let me reconsider whether all these partitions are valid and whether I've correctly identified subsets summing to 18.

Let me recount subsets of size 4 from {1..8} summing to 18.

I'll enumerate all. Actually let me be thorough.

We want 4 distinct numbers from {1,...,8} summing to 18.

Equivalently, complement also sums to 18 (since total 36). So subsets come in complementary pairs. There should be an even number.

Let me list all 4-subsets summing to 18:

Start with smallest element.

a=1:
  b=2: c+d=15, c<d, c>2, d≤8.
    c=7,d=8 → {1,2,7,8} ✓
    c=... c=6,d=9 invalid. So only {1,2,7,8}.
    Wait c ranges: c<d, c+d=15, c≥3. 
    c=7,d=8. c=6,d=9 invalid. So {1,2,7,8}.
  b=3: c+d=14, c≥4, d≤8.
    c=6,d=8 → {1,3,6,8}
    c=7,d=7 invalid
    c=5,d=9 invalid.
    So {1,3,6,8}.
  b=4: c+d=13, c≥5, d≤8.
    c=5,d=8 → {1,4,5,8}
    c=6,d=7 → {1,6,7} → {1,4,6,7}
    c=... c=5,d=8, c=6,d=7.
    So {1,4,5,8},{1,4,6,7}.
  b=5: c+d=12, c≥6, d≤8.
    c=6,d=6 invalid. c=4? no c>b=5. c=6,d=6 invalid. Actually c≥6, c+d=12: c=6,d=6 invalid (need c<d). No valid.
    Hmm wait c=5? no. Let me redo: b=5, c>5, c+d=12.
    c=6,d=6 invalid. No valid.
    Actually we need c<d, c≥6. c=6→d=6 invalid. So none.
  So a=1: {1,2,7,8},{1,3,6,8},{1,4,5,8},{1,4,6,7}.

a=2:
  b=3: c+d=13, c≥4.
    c=5,d=8 → {2,3,5,8}
    c=6,d=7 → {2,3,6,7}
    c=4,d=9 invalid.
    So {2,3,5,8},{2,3,6,7}.
  b=4: c+d=12, c≥5.
    c=5,d=7 → {2,4,5,7}
    c=6,d=6 invalid.
    So {2,4,5,7}.
  b=5: c+d=11, c≥6.
    c=6,d=5 invalid (d>c). c=6,d=5 no. c≥6: c=6,d=5 invalid. Actually c+d=11, c≥6: c=6,d=5 (d<c invalid). No.
    Hmm, c=6,d=5 invalid. None.
  So a=2: {2,3,5,8},{2,3,6,7},{2,4,5,7}.

a=3:
  b=4: c+d=11, c≥5.
    c=5,d=6 → {3,4,5,6}
    c=6,d=5 invalid.
    So {3,4,5,6}.
  b=5: c+d=10, c≥6.
    c=6,d=4 invalid. c≥6: c=6,d=4 invalid. None.
  So a=3: {3,4,5,6}.

a=4:
  b=5: c+d=9, c≥6.
    c=6,d=3 invalid. None.
  So none.

Total: {1,2,7,8},{1,3,6,8},{1,4,5,8},{1,4,6,7},{2,3,5,8},{2,3,6,7},{2,4,5,7},{3,4,5,6}. That's 8 subsets. ✓

Great.

So N = 2304.

Difference = 2304 - 2025 = 279.

Let me double-check the arithmetic and reasoning once more.

Divisibility by 22 requires divisibility by 2 and 11.

Div by 11: alternating sum (from left, position 1 positive): d1 - d2 + d3 - d4 + d5 - d6 + d7 - d8.

This equals (d1+d3+d5+d7) - (d2+d4+d6+d8) = S_odd - S_even.

We need S_odd - S_even ≡ 0 mod 11.

S_odd + S_even = 36.

S_odd - S_even = 2 S_odd - 36 ≡ 0 mod 11.
2 S_odd ≡ 36 ≡ 3 mod 11.
S_odd ≡ 3 × 6 = 18 ≡ 7 mod 11.

Range of S_odd: min 1+2+3+4=10, max 5+6+7+8=26.
Values ≡7 mod 11 in [10,26]: 18 (since 7 too small, 29 too big). ✓

S_odd = S_even = 18.

Number of ways: For each valid partition (O, E), arrange.

Constraint: last digit (position 8) even.

Count = Σ_{partitions} 4! × (number of E-arrangements with position 8 even).

For each partition, E has 2 even digits and 2 odd digits. Position 8: 2 choices (even). Remaining 3 even positions: 3! = 6. So 12.

Odd positions: 4! = 24.

Per partition: 288. 8 partitions: 2304.

N = 2304.

2304 - 2025 = 279.

The answer is 279.

Actually, let me reconsider the divisibility by 11 convention to make sure signs are right. A number is divisible by 11 iff the alternating sum of its digits (starting with + from the rightmost) is divisible by 11. Starting from the rightmost digit with +.

8-digit number: d1 d2 d3 d4 d5 d6 d7 d8 where d1 is leftmost (most significant), d8 rightmost.

From the right: d8(+), d7(-), d6(+), d5(-), d4(+), d3(-), d2(+), d1(-).

Alternating sum = d8 - d7 + d6 - d5 + d4 - d3 + d2 - d1.

= -(d1 - d2 + d3 - d4 + d5 - d6 + d7 - d8).

This is the negative of what I had. Divisibility by 11 is unaffected by sign. So S_odd - S_even ≡ 0 mod 11 where S_odd = positions 1,3,5,7. Same as before. Good.

So answer 279.

Let me also sanity check with a rough estimate: total permutations 40320. Divisible by 11: fraction ~ 1/11 → ~3665. Divisible by 2 among those: roughly half → ~1832. But we got 2304, which is a bit higher. Let me reconsider.

Hmm, the divisibility by 11 gives exactly the partitions where S_odd=18. Number of such arrangements (ignoring even constraint) = 8 × 24 × 24 = 4608. Dividing by 11: 4608/11 ≈ 419. That doesn't match ~3665 expectation... 

Wait, I think I mis-estimated. Let me reconsider.

Total permutations = 40320.
Divisible by 11: expected ~40320/11 ≈ 3665.

Number divisible by 11 = Σ over all valid (O,E) partitions of 4!×4!.

Number of partitions with S_odd=18 is 8. So divisible by 11 = 8 × 24 × 24 = 4608.

But 4608/40320 = 0.1143 ≈ 1/8.75. Hmm, that's a bit more than 1/11. That's fine—divisibility by 11 isn't perfectly uniform.

Actually the number of permutations with alternating sum ≡ 0 mod 11. Let me verify 4608 is plausible.

The alternating sum ranges... Actually it's fine. The count 4608 for divisible by 11.

Now among these, divisible by 2 (last digit even). We computed 2304.

Check: 2304/4608 = 0.5 exactly. Makes sense because by symmetry, half have last digit even.

Actually, let me verify the "half" claim differently. Among all 4608 permutations with S_odd=18, the last digit is even in exactly half? 

For each partition, E has 2 evens and 2 odds. Probability position 8 is even = 2/4 = 1/2. So yes exactly half. 2304.

Total divisible by 22 = 2304.

Difference = 279.

Let me verify 2304 - 2025 = 279. Yes.

The answer is 279.