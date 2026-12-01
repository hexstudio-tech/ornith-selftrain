Let me carefully parse this problem.

Jen picks 4 distinct numbers from $S = \{1, 2, \ldots, 10\}$. 

4 numbers are randomly chosen from $S$.

She wins a prize if at least two of her numbers were 2 of the randomly chosen numbers.

Wait, let me re-read. "She wins a prize if at least two of her numbers were 2 of the randomly chosen numbers"

So she wins a prize if at least 2 of her numbers match the randomly chosen numbers.

She wins the grand prize if all four of her numbers match.

We need the probability of winning the grand prize given that she won a prize.

This is a hypergeometric distribution problem.

Total ways to choose 4 numbers from 10: $\binom{10}{4} = 210$.

Let me define:
- "Match" means one of Jen's numbers is among the 4 randomly chosen.

She wins a prize if she matches at least 2 numbers.

Number of ways to match exactly $k$: $\binom{4}{k}\binom{6}{4-k}$ (choosing $k$ of Jen's 4 numbers and $4-k$ of the other 6).

Match exactly 2: $\binom{4}{2}\binom{6}{2} = 6 \times 15 = 90$.
Match exactly 3: $\binom{4}{3}\binom{6}{1} = 4 \times 6 = 24$.
Match exactly 4: $\binom{4}{4}\binom{6}{0} = 1 \times 1 = 1$.

Total ways to win a prize (match at least 2): $90 + 24 + 1 = 115$.

Probability of grand prize given prize = $\frac{1}{115}$.

So $m = 1$, $n = 115$. $\gcd(1, 115) = 1$. 

$m + n = 116$.

Wait, let me double-check the problem statement. "She wins a prize if at least two of her numbers were 2 of the randomly chosen numbers". Hmm, this is a bit awkwardly worded. Let me interpret it as: at least two of her numbers are among the randomly chosen numbers.

Actually, let me reconsider. Maybe "at least two of her numbers were 2 of the randomly chosen numbers" means at least 2 of her numbers match.

Yes, that's the natural interpretation.

So probability = $\frac{1}{115}$, and $m + n = 116$.

Hmm wait, let me reconsider whether the answer is between 0 and 999. 116 is between 0 and 999. Good.

Let me double check the calculation.

$\binom{10}{4} = \frac{10 \cdot 9 \cdot 8 \cdot 7}{4 \cdot 3 \cdot 2 \cdot 1} = \frac{5040}{24} = 210$. Good.

Match exactly 2: choose 2 of Jen's 4 numbers to be among the chosen ($\binom{4}{2} = 6$), and the other 2 chosen numbers from the 6 not chosen by Jen ($\binom{6}{2} = 15$). So $6 \times 15 = 90$.

Match exactly 3: $\binom{4}{3} \binom{6}{1} = 4 \times 6 = 24$.

Match exactly 4: $\binom{4}{4}\binom{6}{0} = 1$.

Total = $90 + 24 + 1 = 115$.

Grand prize given prize = $1/115$.

$m + n = 1 + 115 = 116$.

So the answer is 116.

Actually, let me reconsider the problem. There might be a subtlety. The problem says "at least two of her numbers were 2 of the randomly chosen numbers". 

Hmm, actually maybe this is saying she wins a prize if at least 2 match. That's what I assumed.

So the answer is 116.

Let me reconsider once more. The condition "given that she won a prize" means we condition on the event that she matched at least 2 numbers. The grand prize is matching all 4.

P(grand prize | prize) = P(match 4) / P(match at least 2) = 1/115.

$m + n = 116$.

The answer is 116.