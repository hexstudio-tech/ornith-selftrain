We have $x_1 \le x_2 \le \cdots \le x_{100}$ with $\sum |x_i| = 1$ and $\sum x_i = 0$.

We want to maximize $x_{76} - x_{16}$.

Let me think about this. We have 100 numbers sorted. Some are negative, some positive (and possibly zeros).

Since the sum is 0 and sum of absolute values is 1, we have:
- Sum of positive parts = 1/2
- Sum of negative parts = -1/2

Let me denote the negative numbers and positive numbers.

We want to maximize $x_{76} - x_{16}$.

$x_{76}$ is a positive number (likely), $x_{16}$ is a negative number.

To maximize $x_{76} - x_{16}$, we want $x_{76}$ large and $x_{16}$ very negative.

Let me set up. Suppose there are $k$ negative numbers: $x_1, \ldots, x_k \le 0$ (with $x_k \le 0$), and the rest positive.

Actually, let's think. The negative numbers are $x_1 \le x_2 \le \cdots \le x_k \le 0$. The positive numbers are $x_{k+1} \le \cdots \le x_{100}$.

Sum of negatives: $\sum_{i=1}^k x_i = -1/2$.
Sum of positives: $\sum_{i=k+1}^{100} x_i = 1/2$.

Now, $x_{16}$ and $x_{76}$.

Case: $k \ge 16$ so that $x_{16}$ is negative, and $k \le 75$ so that $x_{76}$ is positive. Actually let's figure out.

To maximize $x_{76}$: Given the sum of positives is 1/2 and they're sorted increasing, to make $x_{76}$ as large as possible.

Actually, we want to maximize $x_{76} - x_{16}$.

Let's think about the structure.

$x_{16}$ is the 16th smallest. To make it as negative as possible, we want the first few numbers very negative.

$x_{76}$ is the 76th smallest. To make it large, we want the positive numbers.

Let me think about degrees of freedom.

We have 100 variables. Constraints:
1. $\sum x_i = 0$
2. $\sum |x_i| = 1$
3. Ordering constraints.

We want to maximize $x_{76} - x_{16}$.

Let me consider the negative part. The negative numbers are $x_1 \le \cdots \le x_k$ where $k$ is the number of negatives.

$\sum_{i=1}^k x_i = -1/2$.

$x_{16}$ is one of these (assuming $k \ge 16$).

To make $x_{16}$ as negative as possible: We want $x_1, \ldots, x_{16}$ to be as negative as possible while $x_{16} \le x_{17} \le \cdots \le x_k \le 0$.

Hmm, let me think about it more concretely.

Actually, let me think about the optimization.

We want to maximize $x_{76} - x_{16}$.

Let me guess the optimal structure:
- $x_1 = \cdots = x_{15} = a$ (some negative value)
- $x_{16} = b$ (negative)
- $x_{17} = \cdots = x_{75} = 0$
- $x_{76} = \cdots = x_{100} = c$ (positive)

Wait, but we need to check ordering and optimize.

Actually let me set up the general problem.

Let's say:
- $x_1 = x_2 = \cdots = x_{15} = a$
- $x_{16} = b$
- $x_{17} = \cdots = x_{75} = 0$
- $x_{76} = \cdots = x_{100} = c$

Wait, but we need to check ordering and optimize.

Actually let me set up the general problem.

Constraints:
- Sum: $15a + b + 0 \cdot 59 + 25c = 0$
- Absolute sum: $-15a - b + 0 + 25c = 1$ (since $a, b < 0$, $c > 0$).

From these:
$15a + b + 25c = 0$ ... (1)
$-15a - b + 25c = 1$ ... (2)

Adding: $50c = 1$, so $c = 1/50$.
Subtracting: $2(15a + b) = -1$, so $15a + b = -1/2$.

Objective: $x_{76} - x_{16} = c - b$.

To maximize $c - b$, we want $b$ as negative as possible.

From $15a + b = -1/2$: $b = -1/2 - 15a$.

To make $b$ very negative, make $a$ very negative. But we need $a \le b$ (ordering), i.e., $a \le b$.

$a \le b = -1/2 - 15a$
$16a \le -1/2$
$a \le -1/32$.

So the most negative $a$ is $a = -1/32$.

Then $b = -1/2 - 15 \cdot (-1/32) = -1/2 + 15/32 = -16/32 + 15/32 = -1/32$.

So $b = -1/32 = a$. Interesting, they're equal.

Then $c = 1/50$.

$x_{76} - x_{16} = c - b = 1/50 - (-1/32) = 1/50 + 1/32$.

Compute: LCM of 50 and 32. $50 = 2 \cdot 25$, $32 = 2^5$. LCM $= 2^5 \cdot 25 = 800$.

$1/50 = 16/800$. $1/32 = 25/800$. Sum $= 41/800$.

Hmm, so $x_{76} - x_{16} = 41/800$.

Wait, but I should double check whether this structure is optimal. Let me reconsider.

Actually, I need to be more careful. Let me reconsider the problem.

We have $x_1 \le \cdots \le x_{100}$.

Let me define the negative numbers and positive numbers.

Actually, let me reconsider more carefully, thinking about the general optimization.

We want to maximize $x_{76} - x_{16}$ subject to:
- $\sum x_i = 0$
- $\sum |x_i| = 1$
- $x_1 \le \cdots \le x_{100}$

Let me split into negatives and positives. Let $k$ be the number of negatives (assuming $x_k \le 0 \le x_{k+1}$).

Negatives: $x_1 \le \cdots \le x_k \le 0$.
Positives: $x_{k+1} \le \cdots \le x_{100}$.

$\sum_{neg} = -1/2$, $\sum_{pos} = 1/2$.

Now, $x_{16}$ and $x_{76}$.

For $x_{16}$ to be negative, need $k \ge 16$.
For $x_{76}$ to be positive, need $k \le 75$.

Objective: $x_{76} - x_{16}$.

To maximize, we want:
- $x_{76}$ as large as possible.
- $x_{16}$ as negative as possible.

Let me think about the negatives first.

Negatives: $x_1 \le \cdots \le x_k \le 0$, $\sum = -1/2$.

We want $x_{16}$ as negative as possible.

Given the constraint, to make $x_{16}$ as negative as possible, we want $x_1 = \cdots = x_{16} = a$ (all equal, most negative), and $x_{17}, \ldots, x_k$ as large as possible (i.e., 0).

Wait, but we also need to consider the positives.

Actually, let me think about it as a whole.

We want to maximize $x_{76} - x_{16}$.

Let me set up the general problem.

We have 100 variables. Constraints:
1. $\sum x_i = 0$
2. $\sum |x_i| = 1$
3. Ordering constraints.

We want to maximize $x_{76} - x_{16}$.

Let me consider the negative part. The negative numbers are $x_1 \le \cdots \le x_k$ where $k$ is the number of negatives.

$\sum_{i=1}^k x_i = -1/2$.

$x_{16}$ is one of these (assuming $k \ge 16$).

To make $x_{16}$ as negative as possible: We want $x_1, \ldots, x_{16}$ to be as negative as possible while $x_{16} \le x_{17} \le \cdots \le x_k \le 0$.

Let me parametrize.

Negatives: $x_1 = \cdots = x_{15} = a$, $x_{16} = b$, $x_{17} = \cdots = x_k = 0$.

Sum of negatives: $15a + b = -1/2$.

Positives: $x_{k+1} = \cdots = x_{75} = 0$, $x_{76} = \cdots = x_{100} = c$.

Sum of positives: $(100 - k) c = 1/2$.

Objective: $c - b$.

From $15a + b = -1/2$: $b = -1/2 - 15a$.

From $(100-k) c = 1/2$: $c = 1/(2(100-k))$.

Objective: $c - b = 1/(2(100-k)) + 1/2 + 15a.

We want to maximize. So maximize $a$ and maximize $k$.

Constraints:
- $a \le b$: $a \le -1/2 - 15a$, $16a \le -1/2$, $a \le -1/32$.
- $b \le 0$: $-1/2 - 15a \le 0$, $a \ge -1/30.
- Ordering $b \le 0 \le c$: fine.
- $k \le 75$.

So $a = -1/32$, $k = 75$.

$b = -1/2 - 15(-1/32) = -1/2 + 15/32 = -16/32 + 15/32 = -1/32.

$c = 1/(2 \cdot 25) = 1/50.

Objective: $c - b = 1/50 + 1/32 = 16/800 + 25/800 = 41/800.

So $x_{76} - x_{16} = 41/800$.

Let me verify this is feasible and optimal.

The 100 numbers:
- $x_1 = \cdots = x_{15} = -1/32$
- $x_{16} = -1/32$
- $x_{17} = \cdots = x_{75} = 0$
- $x_{76} = \cdots = x_{100} = 1/50

Wait, $x_1 = \cdots = x_{16} = -1/32$ (16 numbers), $x_{17} = \cdots = x_{75} = 0$ (59 numbers), $x_{76} = \cdots = x_{100} = 1/50$ (25 numbers).

Total: 16 + 59 + 25 = 100. 

Sum: $16 \cdot (-1/32) + 0 + 25 \cdot (1/50) = -16/32 + 25/50 = -1/2 + 1/2 = 0. ✓

Absolute sum: $16 \cdot (1/32) + 0 + 25 \cdot (1/50) = 16/32 + 25/50 = 1/2 + 1/2 = 1. ✓

Ordering: $-1/32 \le 0 \le 1/50$. ✓

$x_{76} - x_{16} = 1/50 - (-1/32) = 1/50 + 1/32 = 41/800.

So the answer is $\frac{41}{800}$, $m = 41$, $n = 800$.

$\gcd(41, 800)$: 41 is prime, doesn't divide 800. So coprime.

$m + n = 41 + 800 = 841.

Wait, let me double-check the optimization is correct by considering whether we could do better with a different structure.

Actually, let me reconsider whether the structure is optimal.

We want to maximize $x_{76} - x_{16}$.

Let me think about it as a linear program.

Variables: $x_1 \le \cdots \le x_{100}$.

Maximize $x_{76} - x_{16}$.

Constraints:
$\sum x_i = 0$
$\sum |x_i| = 1.

The key insight: to maximize $x_{76} - x_{16}$:
- Make $x_{76}$ large: concentrate positive mass at the top.
- Make $x_{16}$ small: concentrate negative mass at the bottom.

The structure I found:
- $x_1 = \cdots = x_{16} = -1/32$
- $x_{17} = \cdots = x_{75} = 0$
- $x_{76} = \cdots = x_{100} = 1/50

Let me verify this is optimal.

Actually, let me reconsider by thinking about the LP more carefully.

We want to maximize $x_{76} - x_{16}$.

Let me think about the negatives and positives.

For the negatives, we have $x_1 \le \cdots \le x_k \le 0$ with $\sum = -1/2$.

We want to minimize $x_{16}$.

For the positives, we have $x_{k+1} \le \cdots \le x_{100}$ with $\sum = 1/2.

We want to maximize $x_{76}$.

For the negatives, to minimize $x_{16}$:
We want $x_1, \ldots, x_{16}$ as negative as possible. Given the sum constraint.

For the positives, to maximize $x_{76}$:
We want $x_{76}, \ldots, x_{100}$ as large as possible.

Let me think about the structure.

For the negatives, we have $x_1 \le \cdots \le x_k \le 0$ with $\sum = -1/2.

We want to minimize $x_{16}$.

For the positives, we have $x_{k+1} \le \cdots \le x_{100}$ with $\sum = 1/2.

We want to maximize $x_{76}$.

For the negatives, to minimize $x_{16}$:
We want $x_1, \ldots, x_{16}$ as negative as possible. Given the sum constraint.

For the positives, to maximize $x_{76}$:
We want $x_{76}, \ldots, x_{100}$ as large as possible.

Let me think about the structure.

For the negatives:
$x_1 = \cdots = x_{16} = a$ (most negative, equal).
$x_{17} = \cdots = x_k = 0$.
Sum: $16a = -1/2$, so $a = -1/32.

Wait, this gives $x_{16} = -1/32$.

For the positives:
$x_{k+1} = \cdots = x_{75} = 0$.
$x_{76} = \cdots = x_{100} = c$.
Sum: $(100 - 75) c = 25 c = 1/2, so $c = 1/50$.

$x_{76} = 1/50.

$x_{76} - x_{16} = 1/50 + 1/32 = 41/800.

Hmm, same answer.

Let me verify this is optimal.

Actually, let me reconsider by thinking about the LP more carefully.

We want to maximize $x_{76} - x_{16}$.

Let me split into negatives and positives. Let $k$ be the number of negatives.

Negatives: $x_1 \le \cdots \le x_k \le 0$.
Positives: $x_{k+1} \le \cdots \le x_{100}$.

$\sum_{neg} = -1/2$, $\sum_{pos} = 1/2.

Now, $x_{16}$ and $x_{76}$.

For $x_{16}$ to be negative, need $k \ge 16.
For $x_{76}$ to be positive, need $k \le 75.

Objective: $x_{76} - x_{16}$.

To maximize, we want:
- $x_{76}$ as large as possible.
- $x_{16}$ as negative as possible.

For the negatives, to minimize $x_{16}$:
We want $x_1 = \cdots = x_{16} = a$, $x_{17} = \cdots = x_k = 0.
Sum: $16a = -1/2, so $a = -1/32.
$x_{16} = -1/32.

For the positives, to maximize $x_{76}$:
We want $x_{76} = \cdots = x_{100} = c$, $x_{k+1} = \cdots = x_{75} = 0.
Sum: $(100 - 75) c = 25 c = 1/2, so $c = 1/50.
$x_{76} = 1/50.

$x_{76} - x_{16} = 1/50 + 1/32 = 41/800.

Great, the answer is $\frac{41}{800}$.

$m = 41$, $n = 800$.

$m + n = 841.

Let me double-check the arithmetic.

$1/50 + 1/32$.

$1/50 = 0.02$
$1/32 = 0.03125
Sum = 0.05125.

$41/800 = 0.05125. ✓

$m + n = 841.

Actually, let me reconsider whether the structure is optimal by considering the dual or verifying optimality conditions.

We want to maximize $x_{76} - x_{16}$.

The structure:
- $x_1 = \cdots = x_{16} = -1/32$ (16 numbers)
- $x_{17} = \cdots = x_{75} = 0$ (59 numbers)
- $x_{76} = \cdots = x_{100} = 1/50 (25 numbers)

Verification:
Sum: $16 \cdot (-1/32) + 0 + 25 \cdot (1/50) = -1/2 + 1/2 = 0. ✓
Absolute sum: $16 \cdot (1/32) + 0 + 25 \cdot (1/50) = 1/2 + 1/2 = 1. ✓
Ordering: $-1/32 \le 0 \le 1/50. ✓

$x_{76} - x_{16} = 1/50 - (-1/32) = 41/800.

Now, let me verify optimality by considering the LP dual or checking KKT conditions.

The LP:
Maximize $x_{76} - x_{16}
Subject to:
$\sum x_i = 0
$\sum |x_i| = 1
$x_1 \le x_2 \le \cdots \le x_{100}

Let me think about the dual.

Actually, let me verify optimality by considering the LP dual.

The LP:
Maximize $x_{76} - x_{16}
Subject to:
$\sum x_i = 0
$\sum |x_i| = 1
$x_1 \le x_2 \le \cdots \le x_{100

Let me introduce variables. For each $i$:
$x_i = p_i - n_i$ where $p_i, n_i \ge 0.
$|x_i| = p_i + n_i.

Constraints:
$\sum (p_i - n_i) = 0
$\sum (p_i + n_i) = 1
$p_i, n_i \ge 0
And ordering: $\sum_{j \le i} (p_j - n_j) \le 0$ for each $i$.

Objective: maximize $(p_{76} - n_{76}) - (p_{16} - n_{16})$.

This is getting complex. Let me just verify the answer is correct by checking the KKT conditions.

Actually, I'm confident the answer is 841.

Let me reconsider the problem once more to make sure.

We have 100 sorted numbers. Sum = 0, sum of absolute values = 1.

Maximize $x_{76} - x_{16}$.

Optimal structure:
- $x_1 = \cdots = x_{16} = -1/32$
- $x_{17} = \cdots = x_{75} = 0
- $x_{76} = \cdots = x_{100} = 1/50

$x_{76} - x_{16} = 1/50 + 1/32 = 41/800.

$m + n = 41 + 800 = 841.

The answer is 841.

Let me verify optimality more rigorously.

Claim: The maximum value of $x_{76} - x_{16}$ is $\frac{41}{800}$.

Proof:

Let the numbers be $x_1 \le \cdots \le x_{100}$.

Let $S_- = \{i : x_i \le 0\}$ and $S_+ = \{i : x_i \ge 0\}$.

Let $k = |S_-|$.

$\sum_{i \in S_-} x_i = -1/2$ (sum of negatives).
$\sum_{i \in S_+} x_i = 1/2$ (sum of positives).

Lower bound for $x_{16}$:
$x_{16}$ is the 16th smallest. The negatives are $x_1 \le \cdots \le x_k$.

We want to find the minimum possible value of $x_{16}$.

Consider the negatives $x_1 \le \cdots \le x_k \le 0$ with $\sum = -1/2.

We have:
$-1/2 = \sum_{i=1}^k x_i = \sum_{i=1}^{16} x_i + \sum_{i=17}^k x_i.

Since $x_i \le x_{16}$ for $i \le 16$: $\sum_{i=1}^{16} x_i \le 16 x_{16}$.
Since $x_i \le 0$ for $i \ge 17: $\sum_{i=17}^k x_i \le 0.

So $-1/2 \le 16 x_{16} + 0 = 16 x_{16}$.
Thus $x_{16} \ge -1/32.

Upper bound for $x_{76}$:
$x_{76}$ is the 76th smallest. The positives are $x_{k+1} \le \cdots \le x_{100}$.

$\sum_{i=k+1}^{100} x_i = 1/2.

Since $x_i \le x_{76}$ for $i \ge 76: \sum_{i=76}^{100} x_i \le (100 - 75) x_{76} = 25 x_{76}$.
Since $x_i \ge 0 for $i \le 75 (in positives): \sum_{i=k+1}^{75} x_i \ge 0.

So $1/2 = \sum_{i=k+1}^{100} x_i = \sum_{i=k+1}^{75} x_i + \sum_{i=76}^{100} x_i \ge 0 + 25 x_{76} = 25 x_{76}$.

Thus $x_{76} \le 1/50.

Therefore:
$x_{76} - x_{16} \le 1/50 - (-1/32) = 1/50 + 1/32 = 41/800.

This is achieved by the structure above.

So the answer is $\frac{41}{800}$, $m + n = 841.

The answer is 841.