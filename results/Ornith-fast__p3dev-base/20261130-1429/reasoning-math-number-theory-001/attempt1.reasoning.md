We have $x = 2^2 \cdot 3^3 \cdot 4^4 \cdot 5^5 \cdot 6^6 \cdot 7^7 \cdot 8^8 \cdot 9^9$.

Let me express everything in prime factorization.

$2^2 = 2^2$
$3^3 = 3^3$
$4^4 = (2^2)^4 = 2^8$
$5^5 = 5^5$
$6^6 = (2 \cdot 3)^6 = 2^6 \cdot 3^6$
$7^7 = 7^7$
$8^8 = (2^3)^8 = 2^{24}$
$9^9 = (3^2)^9 = 3^{18}$

Now collect the exponents for each prime.

Prime 2: $2 + 8 + 6 + 24 = 40$
Prime 3: $3 + 6 + 18 = 27$
Prime 5: $5$
Prime 7: $7$

So $x = 2^{40} \cdot 3^{27} \cdot 5^5 \cdot 7^7$.

For a perfect square, all exponents must be even.

$2^{40}$: exponent 40 is even. Good.
$3^{27}$: exponent 27 is odd. Need one more factor of 3.
$5^5$: exponent 5 is odd. Need one more factor of 5.
$7^7$: exponent 7 is odd. Need one more factor of 7.

So we need to multiply by $3^1 \cdot 5^1 \cdot 7^1 = 105$.

Let me double check the exponent of 2.
$2^2$: exponent 2
$4^4 = 2^8$: exponent 8
$6^6 = 2^6 \cdot 3^6$: exponent 6
$8^8 = 2^{24}$: exponent 24
Total: $2 + 8 + 6 + 24 = 40$. Even. Good.

Exponent of 3:
$3^3$: 3
$6^6$: 6
$9^9 = 3^{18}$: 18
Total: $3 + 6 + 18 = 27$. Odd.

Exponent of 5: 5. Odd.
Exponent of 7: 7. Odd.

So smallest positive integer to multiply is $3 \cdot 5 \cdot 7 = 105$.

The answer is 105.