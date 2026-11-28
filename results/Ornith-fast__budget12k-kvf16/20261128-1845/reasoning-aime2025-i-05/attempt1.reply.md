## Setting Up the Divisibility Conditions

A number is divisible by $22 = 2 \times 11$, so I need **both**:
- **Divisibility by 2:** the last digit $d_8$ is even
- **Divisibility by 11:** the alternating digit sum is divisible by 11

**Divisibility by 11 condition.** For digits $d_1\cdots d_8$, the alternating sum is
$$(d_2+d_4+d_6+d_8) - (d_1+d_3+d_5+d_7) \equiv 0 \pmod{11}$$

Let $A = d_1+d_3+d_5+d_7$ and $B = d_2+d_4+d_6+d_8$. Since all digits sum to $1+2+\cdots+8 = 36$:
$$A + B = 36, \qquad B - A = 36 - 2A \equiv 0 \pmod{11}$$

This gives $2A \equiv 36 \equiv 3 \pmod{11}$, so $A \equiv 3\cdot 6 = 18 \equiv 7 \pmod{11}$.

Since $A$ is a sum of 4 distinct digits from $\{1,\dots,8\}$, we have $10 \le A \le 26$, forcing $A = 18$, hence $B = 18$.

## Counting Valid Partitions

I need 4-element subsets of $\{1,\dots,8\}$ summing to 18. Enumerating by largest element:

- **Largest = 8:** $\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{2,3,5,8\}$  
- **Largest = 7:** $\{1,4,6,7\},\ \{2,3,6,7\},\ \{2,4,5,7\}$  
- **Largest = 6:** $\{3,4,5,6\}$  

That's **8 subsets** (each pairs with its complement).

**Key observation:** Each subset summing to 18 (even) contains exactly **2 even digits**. Since the sum of 4 digits is even, the number of odd digits must be even, giving 0, 2, or 4 odd digits. Checking: four odds $\{1,3,5,7\}$ sum to 16 ≠ 18, and four evens $\{2,4,6,8\}$ sum to 20 ≠ 18. So each subset has exactly **2 even digits**.

## Counting Arrangements

The even-position set $E = \{d_2,d_4,d_6,d_8\}$ must sum to 18, and $d_8$ must be even.

For each of the 8 choices of $E$:
- Choose $d_8$: **2 ways** (must be even)
- Arrange remaining 3 elements of $E$ in positions $2,4,6$: $3! = 6$ ways  
- Arrange complement in positions $1,3,5,7$: $4! = 24$ ways

$$N = 8 \times 2 \times 3! \times 4! = 8 \times 2 \times 6 \times 24 = 2304$$

**Verification:** Without the last-digit constraint, there are $8 \times 4! \times 4! = 4608$ arrangements. Since exactly half of each set's elements are even, exactly half have $d_8$ even: $4608/2 = 2304$. ✓

## Final Computation

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279