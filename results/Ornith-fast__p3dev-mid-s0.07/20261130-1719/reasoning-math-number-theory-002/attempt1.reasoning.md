I need to convert $66666_{16}$ to binary and count the bits.

Each hex digit converts to 4 binary digits:
6 = 0110
6 = 0110
6 = 0110
6 = 0110
6 = 0110

So $66666_{16}$ = 0110 0110 0110 0110 0110

Let me write it out:
01100110011001100110

Now count the bits. There are 5 groups of 4 = 20 digits, but the leading zeros need to be removed.

The first group is 0110, so the leading zero is dropped.

The binary number is:
1100110011001100110

Let me count: 
110 0110 0110 0110 0110

Actually let me write all 20 digits:
01100110011001100110

Group them:
0110 0110 0110 0110 0110

Removing leading zeros:
1100110011001100110

Count: 
1-1-0-0-1-1-0-0-1-1-0-0-1-1-0-0-1-1-0

Let me count:
1 (1)
1 (2)
0 (3)
0 (4)
1 (5)
1 (6)
0 (7)
0 (8)
1 (9)
1 (10)
0 (11)
0 (12)
1 (13)
1 (14)
0 (15)
0 (16)
1 (17)
1 (18)
0 (19)

So 19 bits.

Let me verify by computing the decimal value.

$66666_{16}$:
$6 \times 16^4 + 6 \times 16^3 + 6 \times 16^2 + 6 \times 16 + 6$

$16^2 = 256$
$16^3 = 4096$
$16^4 = 65536$

$6 \times 65536 = 393216$
$6 \times 4096 = 24576$
$6 \times 256 = 1536$
$6 \times 16 = 96$
$6 = 6$

Sum: 393216 + 24576 + 1536 + 96 + 6

393216 + 24576 = 417792
417792 + 1536 = 419328
419328 + 96 = 419424
419424 + 6 = 419430

Now let me verify the number of bits. $2^{18} = 262144$, $2^{19} = 524288$.

Since $262144 \le 419430 < 524288$, the number has 19 bits.

The answer is 19.