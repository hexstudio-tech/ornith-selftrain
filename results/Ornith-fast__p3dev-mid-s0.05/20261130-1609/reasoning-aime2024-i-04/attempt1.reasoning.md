Jen picks 4 distinct numbers from S = {1,...,10}. Four numbers are randomly chosen.

She wins a prize if at least two of her numbers match the chosen numbers.
She wins grand prize if all four match.

We need P(grand prize | won a prize) = P(4 matches) / P(≥2 matches).

Total ways to choose 4 from 10: C(10,4) = 210.

Number of ways with exactly k matches:
- Exactly 0 matches: C(4,0)*C(6,4) = 1*15 = 15
- Exactly 1 match: C(4,1)*C(6,3) = 4*20 = 80
- Exactly 2 matches: C(4,2)*C(6,2) = 6*15 = 90
- Exactly 3 matches: C(4,3)*C(6,1) = 4*6 = 24
- Exactly 4 matches: C(4,4)*C(6,0) = 1*1 = 1

Check sum: 15+80+90+24+1 = 210. Good.

Won a prize = at least 2 matches = 90 + 24 + 1 = 115.

Grand prize = 1.

Probability = 1/115.

115 = 5 * 23. gcd(1,115) = 1.

m + n = 1 + 115 = 116.