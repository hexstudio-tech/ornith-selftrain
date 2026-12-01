## Setting Up the Conversion

Each hexadecimal digit converts to exactly 4 binary digits (bits):

$$6 = 0110$$

So:
$$66666_{16} = \underbrace{0110}_{6}\ \underbrace{0110}_{6}\ \underbrace{0110}_{6}\ \underbrace{0110}_{6}\ \underbrace{0110}_{6}$$

## Combining and Dropping Leading Zero

$$0110\,0110\,0110\,0110\,0110$$

Removing the leading zero (which doesn't count as a digit):

$$1100110011001100110$$

## Counting the Bits

The five hex digits give $5 \times 4 = 20$ bits, but the leading digit $0110$ starts with a $0$, so we drop one bit:

$$20 - 1 = 19 \text{ bits}$$

**Verification:** The value is 
$$6(16^4 + 16^3 + 16^2 + 16 + 1) = 419430$$
Checking the binary gives $2^{18} + 2^{17} + \cdots = 419430$ ✓

ANSWER: 19