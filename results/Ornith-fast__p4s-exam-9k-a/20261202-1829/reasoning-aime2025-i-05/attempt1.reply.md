## Setting Up the Divisibility Conditions

A number is divisible by 22 if and only if it's divisible by both **2** and **11**.

**Divisibility by 2:** The last digit must be even (from {2, 4, 6, 8}).

**Divisibility by 11:** The alternating sum must be divisible by 11. Let $S_o$ = sum of digits in odd positions (1,3,5,7) and $S_e$ = sum in even positions (2,4,6,8). Then:
$$S_o - S_e \equiv 0 \pmod{11}, \qquad S_o + S_e = 1+2+\cdots+8 = 36$$

Since $2S_o = (S_o+S_e) + (S_o - S_e) \equiv 36 \equiv 3 \pmod{11}$, and $6$ is the inverse of $2$ mod 11:
$$S_o \equiv 18 \equiv 7 \pmod{11}$$

Since $S_o$ ranges over $[10, 26]$ (sum of 4 distinct digits), the only solution is $S_o = 18$, giving $S_e = 18$.

## Counting Valid Digit Partitions

I need 4-subsets of {1,…,8} summing to 18. Checking systematically:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\}$$
$$\{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 subsets** (each pairs with its complement, which also sums to 18).

**Key observation:** Each such subset contains exactly **2 even digits** (I verified $a=0,1,3,4$ even-digits are all impossible for sum 18). Therefore each complement (the even-position set) also contains exactly **2 even digits**.

## Counting Arrangements

For each partition (odd-set $A$, even-set $B$):
- **Odd positions:** arrange 4 digits freely: $4! = 24$ ways
- **Even positions** (with last digit even): choose one of 2 even digits for position 8, then arrange the remaining 3 digits: $2 \times 3! = 12$ ways

Each partition gives $24 \times 12 = 288$ valid numbers.

$$N = 8 \times 288 = 2304$$

**Verification:** The 4608 permutations divisible by 11 split evenly on the last digit (exactly half have an even last digit), giving $4608/2 = 2304$. ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279