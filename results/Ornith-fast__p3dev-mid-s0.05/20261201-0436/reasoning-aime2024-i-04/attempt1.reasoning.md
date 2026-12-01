We need to find the probability that Jen wins the grand prize given that she won a prize.

Jen picks 4 distinct numbers from S = {1, 2, ..., 10}.

4 numbers are randomly chosen.

She wins a prize if at least 2 of her numbers match.
She wins grand prize if all 4 match.

We need P(all 4 match | at least 2 match).

This is a hypergeometric distribution problem.

Total ways: C(10, 4) = 210.

Number of matches k from 0 to 4.

P(k matches) = C(4, k) * C(6, 4-k) / C(10, 4).

Let me compute:

C(4,0)*C(6,4) = 1 * 15 = 15 (k=0)
C(4,1)*C(6,3) = 4 * 20 = 80 (k=1)
C(4,2)*C(6,2) = 6 * 15 = 90 (k=2)
C(4,3)*C(6,1) = 4 * 6 = 24 (k=3)
C(4,4)*C(6,0) = 1 * 1 = 1 (k=4)

Total: 15 + 80 + 90 + 24 + 1 = 210. ✓

She wins a prize if at least 2 matches: 90 + 24 + 1 = 115.

Grand prize: 1.

P(grand prize | prize) = 1/115.

m = 1, n = 115, gcd = 1.

m + n = 116.