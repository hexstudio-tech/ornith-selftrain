I need to convert $66666_{16}$ to base 2 and count the number of bits.

Each hexadecimal digit corresponds to 4 binary digits. 

$66666_{16}$ has 5 hexadecimal digits.

Let me convert each digit:
- $6_{16} = 0110_2$

So $66666_{16} = 0110\ 0110\ 0110\ 0110\ 0110_2$

The leading zeros in the first group (0110) can be dropped since the number starts with 6, not 0.

$6 = 0110$, so the leading zero is dropped, giving $110$.

So the full representation is $110\ 0110\ 0110\ 0110\ 0110_2$.

Count: The first digit 6 gives 3 bits (110), and the remaining four 6's give 4 bits each = 16 bits.

Total = 3 + 16 = 19 bits.

Let me verify by computing the value.

$66666_{16} = 6 \times 16^4 + 6 \times 16^3 + 6 \times 16^2 + 6 \times 16 + 6$

$16^4 = 65536$, so $6 \times 65536 = 393216$
$16^3 = 4096$, so $6 \times 4096 = 24576$
$16^2 = 256$, so $6 \times 256 = 1536$
$16^1 = 16$, so $6 \times 16 = 96$
$6 \times 1 = 6$

Total = 393216 + 24576 + 1536 + 96 + 6 = 419430

Now, $2^{18} = 262144$, $2^{19} = 524288$.

Since $262144 \le 419430 < 524288$, the number has 19 bits.

Yes, 19 bits.