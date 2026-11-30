We have $x_1 \le x_2 \le \cdots \le x_{100}$ with $\sum |x_i| = 1$ and $\sum x_i = 0$.

We want to maximize $x_{76} - x_{16}$.

Since the sequence is sorted, $x_{16} \le x_{76}$.

Let me think about the structure. We have negative numbers at the start and positive numbers at the end. Let's say $x_1, \ldots, x_k \le 0$ and $x_{k+1}, \ldots, x_{100} \ge 0$.

We want to maximize $x_{76} - x_{16}$.

$x_{76}$ is a positive number (hopefully), $x_{16}$ is a negative number.

Constraints:
- $\sum_{i=1}^{100} x_i = 0$
- $\sum_{i=1}^{100} |x_i| = 1$

Let me denote the negative part and positive part.

Let's think about it as: we want $x_{76}$ as large as possible and $x_{16}$ as small (negative) as possible.

To maximize $x_{76} - x_{16}$, we should think about the optimal configuration.

Let me set up. Suppose there are $p$ negative numbers (indices $1$ to $p$) and $q = 100 - p$ non-negative numbers (indices $p+1$ to $100$).

Actually, let's think about it more carefully.

The sum of absolute values equals 1, and the sum equals 0. So the sum of positive parts = sum of negative parts in absolute value = 1/2.

Let $S^+ = \sum_{x_i > 0} x_i = 1/2$ and $S^- = \sum_{x_i < 0} x_i = -1/2$.

We want to maximize $x_{76} - x_{16}$.

$x_{76}$ is among the positive numbers. $x_{16}$ is among the negative numbers.

To maximize $x_{76}$: we want $x_{76}$ to be large. Since $x_{76} \le x_{77} \le \cdots \le x_{100}$, and their sum is at most $S^+ = 1/2$... Actually $x_{76}$ is bounded by the positive numbers.

To minimize $x_{16}$: we want $x_{16}$ to be very negative. Since $x_1 \le \cdots \le x_{16} \le 0$, and their sum is at least $-1/2$.

Let me think about the structure.

We have $x_{16}$ negative. The numbers $x_1, \ldots, x_{16}$ are all $\le x_{16} \le 0$. Wait, no. $x_1 \le x_2 \le \cdots \le x_{16}$. So $x_1$ is the most negative.

To make $x_{16}$ as negative as possible (i.e., make $-x_{16}$ large), we want $x_1, \ldots, x_{16}$ to be as negative as possible while summing to $-1/2$.

Given $x_1 \le \cdots \le x_{16} \le 0$ with sum $-1/2$. To minimize $x_{16}$ (make it most negative), we want to concentrate the negativity into $x_1, \ldots, x_{15}$ and make $x_{16}$ as small as possible.

Hmm, wait. We want $x_{16}$ to be as negative as possible. Since $x_{16}$ is the largest of the first 16, and they sum to $-1/2$.

If we set $x_1 = x_2 = \cdots = x_{15} = a$ (all equal, most negative) and $x_{16} = b$ with $15a + b = -1/2$ and $a \le b \le 0$.

To minimize $b$: we want $a$ as small as possible. But $a \le b$. The extreme is $a = b$, giving $16b = -1/2$, $b = -1/32$. But that makes $x_{16} = -1/32$.

Wait, but we want $x_{16}$ as negative as possible. If all 16 are equal, $x_{16} = -1/32$.

Can we do better (more negative $x_{16}$)? We have $15a + b = -1/2$, $a \le b$. To minimize $b$, maximize $a$... no wait.

$15a + b = -1/2$. $b = -1/2 - 15a$. To minimize $b$, we want $a$ as large as possible (since coefficient of $a$ is $-15 < 0$, larger $a$ gives smaller $b$). But constraint $a \le b = -1/2 - 15a$, so $16a \le -1/2$, $a \le -1/32$. So max $a = -1/32$, giving $b = -1/32$.

So the most negative $x_{16}$ can be is $-1/32$, achieved when $x_1 = \cdots = x_{16} = -1/32$.

Hmm wait, but we should double check: to make $x_{16}$ as negative as possible, we want $x_1, \ldots, x_{15}$ to absorb as much negativity as possible, but they can't be more negative than $x_{16}$. So they're all equal to $x_{16}$. So $x_{16} = -1/32$.

Now for $x_{76}$. We want it as large as possible. The positive numbers are $x_{p+1}, \ldots, x_{100}$. $x_{76}$ is one of them.

$x_{76} \le x_{77} \le \cdots \le x_{100}$. Their sum is $\le 1/2$ (actually = 1/2 if all positive numbers are these).

We want $x_{76}$ large. Since $x_{76} \le x_{77} \le \cdots \le x_{100}$, and there are $100 - 76 + 1 = 25$ numbers from index 76 to 100.

To maximize $x_{76}$, we want $x_{76} = x_{77} = \cdots = x_{100}$? No wait. We want $x_{76}$ as large as possible. Since $x_{76} \le x_{77} \le \cdots$, and they sum to at most 1/2.

If we set $x_{76} = x_{77} = \cdots = x_{100} = c$, then $25c \le 1/2$, so $c \le 1/50$. Max $x_{76} = 1/50$.

Wait, but we need $x_{76}$ to be the smallest of the positive numbers, i.e., $x_{p+1} \le \cdots \le x_{76}$. Actually $x_{76}$ needs to be $\le$ the rest.

Let me reconsider. We want to maximize $x_{76}$. The numbers $x_{76}, \ldots, x_{100}$ are all $\ge x_{76}$ and their sum $\le 1/2$. So $25 x_{76} \le \sum_{i=76}^{100} x_i \le 1/2$. Thus $x_{76} \le 1/50$.

But we need to make sure the whole thing is consistent.

Let me construct: 
- $x_1 = \cdots = x_{16} = -1/32$.
- $x_{17}, \ldots, x_{75}$: these need to be between $-1/32$ and $x_{76}$. To make things work, we can set them to... hmm.

Wait, I need to be careful. Let me reconsider the whole thing.

Actually, we want to maximize $x_{76} - x_{16}$. Let me think about whether the two can be optimized independently or if there's a coupling.

The constraints couple everything through the two sum conditions.

Let me think about the structure. We have negative numbers $x_1, \ldots, x_p \le 0$ and non-negative $x_{p+1}, \ldots, x_{100}$.

Constraint 1: $\sum_{i=1}^p x_i = -1/2$.
Constraint 2: $\sum_{i=p+1}^{100} x_i = 1/2$.

We want to maximize $x_{76} - x_{16}$.

$x_{16}$ is among negatives (assuming $p \ge 16$). $x_{76}$ is among positives (assuming $p < 76$, i.e., $p \le 75$).

To maximize $x_{76}$: consider the numbers $x_{76} \le x_{77} \le \cdots \le x_{100}$. These are all positive (since $x_{76} > 0$ presumably). Their sum is $\le 1/2$. There are 25 of them. So $x_{76} \le 1/25 \cdot$ ... wait, $25 x_{76} \le \sum_{i=76}^{100} x_i \le 1/2$, so $x_{76} \le 1/50$.

To minimize $x_{16}$: consider $x_1 \le \cdots \le x_{16} \le 0$, sum $\ge -1/2$ (actually the negative part sums to $-1/2$). There are 16 of them. $16 x_{16} \ge \sum_{i=1}^{16} x_i = -1/2$, so $x_{16} \ge -1/32$.

So $x_{76} - x_{16} \le 1/50 + 1/32$.

But wait, we need to check consistency: can we have both simultaneously?

We need $x_{16} = -1/32$ (all of $x_1, \ldots, x_{16} = -1/32$).
We need $x_{76} = 1/50$ (all of $x_{76}, \ldots, x_{100} = 1/50$).

Now the middle: $x_{17}, \ldots, x_{75}$ (59 numbers). These must satisfy $-1/32 \le x_{17} \le \cdots \le x_{75} \le 1/50$.

Their sum must be: total sum = 0.
Sum of $x_1..x_{16} = 16 \cdot (-1/32) = -1/2$.
Sum of $x_{76}..x_{100} = 25 \cdot (1/50) = 1/2$.
So sum of $x_{17}..x_{75} = 0 - (-1/2) - 1/2 = 0$.

We need 59 numbers in $[-1/32, 1/50]$ summing to 0. Since 0 is in range, we can set them all to 0. 

So $x_{16} = -1/32$, $x_{76} = 1/50$.

$x_{76} - x_{16} = 1/50 + 1/32$.

$1/50 + 1/32$. LCD of 50 and 32. $50 = 2 \cdot 25$, $32 = 2^5$. LCD $= 2^5 \cdot 25 = 800$.

$1/50 = 16/800$, $1/32 = 25/800$. Sum $= 41/800$.

So $x_{76} - x_{16} = 41/800$.

Check gcd(41, 800): 41 is prime, doesn't divide 800. So $m = 41$, $n = 800$, $m + n = 841$.

Wait, let me double-check the counts.

Indices 1 to 100.

$x_1, \ldots, x_{16}$: that's 16 numbers. Sum $-1/2$. Each $-1/32$. ✓.

$x_{76}, \ldots, x_{100}$: that's $100 - 76 + 1 = 25$ numbers. Sum $1/2$. Each $1/50$. ✓.

$x_{17}, \ldots, x_{75}$: that's $75 - 17 + 1 = 59$ numbers. All 0. Sum 0. ✓.

Total sum: $-1/2 + 0 + 1/2 = 0$. ✓.

Total absolute: $1/2 + 0 + 1/2 = 1$. ✓.

Sorted order: $x_1 = \cdots = x_{16} = -1/32 \le x_{17} = \cdots = x_{75} = 0 \le x_{76} = \cdots = x_{100} = 1/50$. ✓.

$x_{76} - x_{16} = 1/50 - (-1/32) = 1/50 + 1/32 = 41/800$.

$m + n = 41 + 800 = 841$.

Hold on, I should double check that these bounds are actually tight and there's no better configuration.

Actually wait. I need to reconsider whether $x_{76}$ and $x_{16}$ can be optimized independently, or whether making them extreme forces something.

Actually, I realize I need to double-check the reasoning more carefully. Let me reconsider.

We have 100 numbers. Two constraints. Maximize $x_{76} - x_{16}$.

Let me reconsider the upper bound argument.

For $x_{76}$: We have $x_{76} \le x_{77} \le \cdots \le x_{100}$. 

Hmm, but actually the positive part might include numbers before index 76 too. Let me reconsider.

Let $p$ be the number of negative (or zero) entries... actually let me not assume and just bound.

Upper bound for $x_{76}$:

$x_{76} \le x_i$ for all $i \ge 76$. So $25 x_{76} \le \sum_{i=76}^{100} x_i$.

Now $\sum_{i=76}^{100} x_i \le \sum_{i : x_i > 0} x_i = 1/2$ (since these are a subset of positive numbers, and there might be other positive numbers before index 76).

Actually $\sum_{i=76}^{100} x_i \le \sum_{\text{all positive}} = 1/2$. So $x_{76} \le 1/50$.

Lower bound for $x_{16}$:

$x_1 \le \cdots \le x_{16}$. So $16 x_{16} \ge \sum_{i=1}^{16} x_i$.

$\sum_{i=1}^{16} x_i \ge \sum_{\text{all negative}} = -1/2$. So $x_{16} \ge -1/32$.

Both bounds achieved simultaneously as shown. 

So the answer is $41/800$, $m+n = 841$.

Wait, I want to reconsider whether the problem is asking for the max of $x_{76} - x_{16}$. Yes.

Actually, let me reconsider. I want to double-check that we can't do better by having $x_{76}$ larger with fewer positive numbers after it but larger $x_{76}$... but the constraint $25 x_{76} \le 1/2$ already gives the max. Adding more positive numbers before index 76 would only increase the sum of positives beyond what's available, so it doesn't help.

Hmm, but actually, let me reconsider. Is it possible that $x_{76}$ could be larger if we don't require all of $x_{76}, ..., x_{100}$ to be equal? No, because $x_{76}$ is the minimum of those 25, so $25 x_{76} \le$ sum $\le 1/2$.

And $x_{16}$ is the max of the first 16, so $16 x_{16} \ge$ sum $\ge -1/2$.

Great, the answer is $841$.

Actually, let me reconsider whether the answer could be different. Let me re-examine.

$\frac{1}{50} + \frac{1}{32}$:
$\frac{1}{50} = \frac{16}{800}$ (since $800/50 = 16$).
$\frac{1}{32} = \frac{25}{800}$ (since $800/32 = 25$).
Sum: $\frac{41}{800}$.

$\gcd(41, 800)$: 41 is prime. $800 = 2^5 \cdot 5^2$. 41 doesn't divide. So coprime.

$m + n = 41 + 800 = 841$.

The answer is 841.

Let me reconsider the problem statement once more to make sure I have the right indices.

"the greatest value that $x_{76} - x_{16}$ can achieve"

Yes. $x_{76} - x_{16} = 41/800$. $m+n = 841$.