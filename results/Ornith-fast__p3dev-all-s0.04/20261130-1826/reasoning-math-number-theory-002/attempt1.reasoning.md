I need to convert $66666_{16}$ to base 2 and count the bits.

First, convert each hex digit to 4 binary digits:
- 6 = 0110

So $66666_{16}$ = 0110 0110 0110 0110 0110

Let me write it out:
6 = 0110
6 = 0110
6 = 0110
6 = 0110
6 = 0110

Concatenating: 01100110011001100110

Now remove leading zeros. The first group is 0110, so the leading zero is dropped.

0110 0110 0110 0110 0110

Full binary: 01100110011001100110

Without leading zeros: 1100110011001100110

Let me count the digits.

5 groups of 4 = 20 digits total.

Remove leading zeros: the first group 0110 becomes 110 (drops 1 leading zero).

So 20 - 1 = 19 digits.

Let me verify by writing it out:
0110 0110 0110 0110 0110

Group 1: 0110
Group 2: 0110
Group 3: 0110
Group 4: 0110
Group 5: 0110

Concatenated: 01100110011001100110

Count: 
0110 (4)
0110 (8)
0110 (12)
0110 (16)
0110 (20)

20 digits with leading zero.

Drop leading zero: 19 digits.

Let me verify: 1100110011001100110

Count: 
1100 (4)
1100 (8)
1100 (12)
1100 (16)
110 (19)

Yes, 19 bits.

Let me double-check the value to make sure.

$66666_{16}$:
= 6 × 16^4 + 6 × 16^3 + 6 × 16^2 + 6 × 16 + 6
16^2 = 256
16^3 = 4096
16^4 = 65536

6 × 65536 = 393216
6 × 4096 = 24576
6 × 256 = 1536
6 × 16 = 96
6 = 6

Sum: 393216 + 24576 + 1536 + 96 + 6
393216 + 24576 = 417792
417792 + 1536 = 419328
419328 + 96 = 419424
419424 + 6 = 419430

Now find the number of bits. 2^18 = 262144, 2^19 = 524288.

Since 262144 ≤ 419430 < 524288, the number has 19 bits.

Confirmed: 19 bits.