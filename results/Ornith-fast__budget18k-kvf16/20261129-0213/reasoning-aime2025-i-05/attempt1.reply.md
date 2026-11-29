## Setting Up the Divisibility Conditions

A number is divisible by $22$ if and only if it is divisible by both $2$ and $11$.

**Divisibility by 11:** Writing the digits as $d_1 d_2 \cdots d_8$, since $10 \equiv -1 \pmod{11}$:
$$\text{Number} \equiv (d_2+d_4+d_6+d_8) - (d_1+d_3+d_5+d_7) = S_{\text{even}} - S_{\text{odd}} \pmod{11}$$

Since the total sum is $1+2+\cdots+8 = 36$, we have $S_{\text{odd}} + S_{\text{even}} = 36$. The alternating sum $S_{\text{even}} - S_{\text{odd}} = 2S_{\text{odd}} - 36$ lies in $[-16, 16]$, so it must equal $0$ (the only multiple of 11 in range giving integer $S_{\text{odd}}$). Thus:
$$S_{\text{odd}} = S_{\text{even}} = 18$$

## Counting Valid Partitions

I need 4-subsets of $\{1,\dots,8\}$ summing to 18. Enumerating:
$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\},\ \{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 subsets**. Since each 4-subset summing to 18 has an *even* number of odd digits (sum is even), and the all-even/all-odd cases would give sums $36/16 \neq 18$, **each subset has exactly 2 even and 2 odd digits**.

## Counting Arrangements

For each partition, assign one set to odd positions $\{1,3,5,7\}$ and the complement to even positions $\{2,4,6,8\}$.

**Divisibility by 2:** The last digit $d_8$ sits in an even position, so it must be even. Each even-position group contains exactly **2 even digits**.

Counting arrangements per partition:
- Choose the even last digit: $2$ ways
- Arrange remaining 3 even-position digits (positions 2,4,6): $3! = 6$ ways  
- Arrange 4 odd-position digits (positions 1,3,5,7): $4! = 24$ ways

$$\text{Per partition} = 2 \times 6 \times 24 = 288$$

## Final Count

$$N = 8 \times 288 = 2304$$

**Verification:** Total arrangements with $S_{\text{odd}}=S_{\text{even}}=18$ equal $8 \times 4! \times 4! = 4608$. Exactly half have an even last digit (each even group has 2 even of 4 digits), giving $4608/2 = 2304$. ✓

## Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279