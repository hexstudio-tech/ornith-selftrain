## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$ if and only if it is divisible by **both** 2 and 11.

**Divisibility by 11:** Let the digits be $a_1a_2\cdots a_8$ (left to right). The alternating sum condition gives:
$$(a_2+a_4+a_6+a_8) - (a_1+a_3+a_5+a_7) \equiv 0 \pmod{11}$$

Let $E = a_2+a_4+a_6+a_8$ and $O = a_1+a_3+a_5+a_7$. Since the digits $1$ through $8$ sum to $36$:
$$E + O = 36, \qquad E - O \equiv 0 \pmod{11}$$

Since $E-O$ has the same parity as $36$ (even), we need $E - O \in \{0, \pm 22, \ldots\}$. Checking ranges (each of $E,O$ is a sum of 4 digits, so between $10$ and $26$):
- $E - O = 0 \Rightarrow E = O = 18$ ✓  
- $E - O = \pm 22 \Rightarrow$ one value is $29$ or $7$ (out of range) ✗

**So we need each group to sum to exactly 18.**

## Counting the Valid Splits

I need 4-element subsets of $\{1,\dots,8\}$ summing to 18. Enumerating:
$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\},\ \{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 subsets** (they pair up as complements).

**Key observation:** Each subset contains exactly **2 even digits** ($\{2,4,6,8\}$). This must be true: with 4 digits summing to 18 (even), the number of even digits is even, and $\{1,3,5,7\}$ sums to 16 while $\{2,4,6,8\}$ sums to 20, ruling out 0 or 4 even digits.

## Applying the Divisibility by 2 Condition

The units digit $a_8$ lies in the **even-position group** (positions $2,4,6,8$), which must sum to 18 and contain an even digit.

For each valid 4-subset placed in even positions:
- Choose the units digit: **2 ways** (pick an even digit)
- Arrange the other 3 even-position digits: $3! = 6$ ways  
- Arrange the 4 odd-position digits: $4! = 24$ ways

$$\text{Per subset} = 2 \cdot 3! \cdot 4! = 2 \cdot 6 \cdot 24 = 288$$

**Total:**
$$N = 8 \times 288 = 2304$$

**Sanity check:** Without the even constraint, there are $8 \cdot 4! \cdot 4! = 4608$ permutations divisible by 11. Since each even-position subset has exactly 2 of 4 even digits, exactly half have an even units digit: $4608 \times \tfrac12 = 2304$ ✓

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279