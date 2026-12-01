## Setting Up the Divisibility Conditions

A number is divisible by $22$ if and only if it is divisible by both $2$ and $11$.

**Divisibility by 2:** The last digit (position 8) must be even.

**Divisibility by 11:** With digits $d_1d_2\cdots d_8$, the alternating sum must be divisible by 11. Let $S_o$ = sum of odd-position digits (positions 1,3,5,7) and $S_e$ = sum of even-position digits (positions 2,4,6,8). We need:
$$S_o - S_e \equiv 0 \pmod{11}$$

Since $S_o + S_e = 1+2+\cdots+8 = 36$:
$$36 - 2S_e \equiv 0 \pmod{11} \implies 2S_e \equiv 3 \pmod{11}$$

Multiplying by $6$ (inverse of 2 mod 11): $S_e \equiv 18 \equiv 7 \pmod{11}$.

Since $S_e$ is a sum of 4 distinct digits from 1–8, we have $10 \le S_e \le 26$. The only value $\equiv 7 \pmod{11}$ is $S_e = 18$, giving $S_o = 18$.

## Finding Valid Subsets

I need all 4-element subsets of $\{1,\dots,8\}$ summing to 18:

$$\{1,2,7,8\},\ \{1,3,6,8\},\ \{1,4,5,8\},\ \{1,4,6,7\},$$
$$\{2,3,5,8\},\ \{2,3,6,7\},\ \{2,4,5,7\},\ \{3,4,5,6\}$$

That's **8 subsets** (4 complementary pairs).

**Key observation:** Each subset has exactly **2 even digits**. Since the sum 18 is even, the number of odd digits must be even (0, 2, or 4). But $\{1,3,5,7\}$ sums to 16 and $\{2,4,6,8\}$ sums to 20, so no subset has 0 or 4 evens — every valid subset has exactly 2.

## Counting the Arrangements

For each of the 8 subsets placed in even positions:
- **Position 8** (last digit): choose one of the **2 even digits** → 2 ways
- **Positions 2, 4, 6:** arrange remaining 3 digits → $3! = 6$ ways  
- **Positions 1, 3, 5, 7:** arrange the complement → $4! = 24$ ways

$$\text{Per subset} = 2 \times 6 \times 24 = 288$$

$$N = 8 \times 288 = 2304$$

## Verification

Take number $13247586$: alternating sum $= (1+2+7+8)-(3+4+5+6) = 0$ ✓ (div by 11), last digit $6$ even ✓ (div by 2), and $13247586 = 22 \times 602163$ ✓.

## Final Answer

$$N - 2025 = 2304 - 2025 = 279$$

ANSWER: 279