We need to find real numbers $x_1 \le x_2 \le \cdots \le x_{100}$ with $\sum |x_i| = 1$ and $\sum x_i = 0$, maximizing $x_{76} - x_{16}$.

Let me think. We have 100 numbers sorted. Sum is 0, sum of absolute values is 1.

Since sum is 0, some are negative and some positive (or zero). Let's say the first $k$ are $\le 0$ and the rest are $\ge 0$.

Actually, let's think about the structure. We want to maximize $x_{76} - x_{16}$.

$x_{76}$ is positive (assuming), $x_{16}$ is negative.

To maximize $x_{76} - x_{16}$, we want $x_{76}$ large and $x_{16}$ very negative.

Constraints:
- Sum of negatives + sum of positives = 0.
- Sum of |x| = 1.

Let me denote negatives and positives.

Let's think about which indices are negative. $x_{16}$ should be negative, so at least 16 are negative. $x_{76}$ positive.

To maximize $x_{76}$, we want to concentrate positive mass at position 76 (and maybe others), but we need sum of positives = sum of |negatives|.

Let me set up. Suppose $x_1, \ldots, x_{16} \le 0$ and $x_{17}, \ldots, x_{100} \ge 0$. Wait, but we need to be careful.

Actually let's think about it more cleverly.

We want to maximize $x_{76} - x_{16}$.

Let $P = \sum_{x_i > 0} x_i$ and $N = \sum_{x_i < 0} x_i$ (N negative). Then $P + N = 0$, so $P = -N$. Also $P - N = 1$, so $2P = 1$, $P = 1/2$, $N = -1/2$.

So sum of positives = 1/2, sum of negatives = -1/2.

Now, to maximize $x_{76}$: it's a positive number. To make it large, we want to put as much positive mass into $x_{76}$ as possible. But $x_{76} \le x_{77} \le \cdots \le x_{100}$. So $x_{76} \le x_{100}$. To maximize $x_{76}$, set $x_{76} = x_{77} = \cdots = x_{100}$ (the largest values equal). That's positions 76 to 100, which is 25 values.

Wait, $100 - 76 + 1 = 25$ values.

To minimize $x_{16}$ (make it most negative): it's a negative number. $x_{16} \ge x_{15} \ge \cdots$. To make $x_{16}$ as negative as possible, set $x_1 = x_2 = \cdots = x_{16}$ equal. That's 16 values.

The middle values $x_{17}, \ldots, x_{75}$ should be... to not interfere. We want $x_{16} \le x_{17}$ and $x_{75} \le x_{76}$.

The middle values (positions 17 to 75, that's 59 values) can be set to 0 to satisfy constraints without affecting $x_{76}$ or $x_{16}$ much. But we need the sum constraints.

Let me set:
- $x_1 = \cdots = x_{16} = a$ (negative), where $16a = -1/2$, so $a = -1/32$.
- $x_{76} = \cdots = x_{100} = b$ (positive), where $25b = 1/2$, so $b = 1/50$.
- $x_{17} = \cdots = x_{75} = 0$.

Check sorting: $a = -1/32 < 0 = $ middle $< b = 1/50$. Good.

$x_{76} - x_{16} = 1/50 - (-1/32) = 1/50 + 1/32$.

$1/50 = 16/800$, $1/32 = 25/800$. Sum = $41/800$.

Wait, let me check gcd(41, 800). 41 is prime, doesn't divide 800. So $m/n = 41/800$, $m + n = 841$.

Hmm wait, but I should double check this is optimal. Let me reconsider.

Actually, let me reconsider whether concentrating is optimal.

We want to maximize $x_{76} - x_{16}$.

Key insight: $x_{76}$ is bounded by the positive values above it, and $x_{16}$ is bounded by the negative values below it.

Let me think about upper bound.

For $x_{76}$: Since $x_{76} \le x_{77} \le \cdots \le x_{100}$, and these are all positive (assuming $x_{76} > 0$). 

Sum of positive values = 1/2. The positive values include at least $x_{76}, \ldots, x_{100}$ (25 values) but possibly more if $x_{17}, \ldots$ are positive too. But to maximize $x_{76}$, we want fewest positive values each $\ge x_{76}$.

Actually, the number of positive values $\ge x_{76}$ is at least 25 (positions 76-100). Each is $\ge x_{76}$. So sum of these $\ge 25 x_{76}$. But sum of all positives = 1/2. So $25 x_{76} \le 1/2$, giving $x_{76} \le 1/50$.

For $x_{16}$: Since $x_{16} \le x_{15} \le \cdots \le x_1$, these 16 values are all $\le x_{16}$, so all negative (or the smallest). Sum of these $\le 16 x_{16}$. Sum of all negatives = -1/2. So $16 x_{16} \le -1/2$... 

wait let me redo. $x_1 \le x_2 \le \cdots \le x_{16} \le x_{16}$. So $x_1 + \cdots + x_{16} \le 16 x_{16}$. And $x_1 + \cdots + x_{16} = -1/2$ (assuming exactly 16 negatives). So $-1/2 \le 16 x_{16}$, thus $x_{16} \ge -1/32$.

So $x_{76} - x_{16} \le 1/50 - (-1/32) = 1/50 + 1/32 = 41/800$.

Great, and it's achievable. So answer is $41/800$, $m+n = 841$.

Wait, let me double check $1/50 + 1/32$. LCM of 50 and 32. $50 = 2 \cdot 25$, $32 = 2^5$. LCM = $2^5 \cdot 25 = 32 \cdot 25 = 800$. $1/50 = 16/800$, $1/32 = 25/800$. Sum = $41/800$.

$m + n = 41 + 800 = 841$.

Let me verify the construction once more.

$x_1 = \cdots = x_{16} = -1/32$.
$x_{17} = \cdots = x_{75} = 0$.
$x_{76} = \cdots = x_{100} = 1/50$.

Count: 16 + 59 + 25 = 100. Good.

Sum: $16 \cdot (-1/32) + 0 + 25 \cdot (1/50) = -1/2 + 1/2 = 0$. Good.

Sum of absolute values: $16 \cdot 1/32 + 25 \cdot 1/50 = 1/2 + 1/2 = 1$. Good.

$x_{76} - x_{16} = 1/50 - (-1/32) = 1/50 + 1/32 = 41/800$.

Sorted check: $-1/32 \approx -0.03125$, $0$, $1/50 = 0.02$. Order: $-0.03125 \le 0 \le 0.02$. Good.

So $m+n = 841$.

Actually, let me reconsider whether we could do better with a different number of negatives/positives. But the bounds I derived are tight regardless of the number of negatives/positives, as long as there are at least 16 negatives and at least 25 positives.

Actually the key constraints: $x_{76} \le 1/50$ requires at least 25 positive values $\ge x_{76}$ (positions 76-100). And $x_{16} \ge -1/32$ requires at least 16 negative values $\le x_{16}$ (positions 1-16). These are forced by the indexing.

But wait, I need to make sure the number of negatives is exactly 16 (positions 1-16 negative, rest positive) and positives exactly 25 (positions 76-100). Middle positions 17-75 are zero. Total negatives = 16, positives = 25, zeros = 59.

This works. Final answer 841.

Hmm, but let me reconsider whether we might do better by having $x_{16}$ be even more negative using fewer negatives. If we have fewer than 16 negatives, say $k < 16$ negatives, then $x_{16}$ would be 0 (positive index). Then $x_{76} - x_{16} = x_{76} \le 1/50$. That's less than $41/800$. So no.

If we have more than 16 negatives, $x_{16}$ is more constrained (average of more negatives), so $x_{16} \ge -1/(2k) \cdot$... wait.

With $k$ negatives, sum of negatives = -1/2, so $x_1 + \cdots + x_k = -1/2$. $x_{16} \ge x_{16}$... The 16 largest negatives include $x_{k-15}, \ldots, x_k$? No wait.

Hmm, if there are $k$ negatives (positions 1 to $k$), and $k \ge 16$. Then $x_{16}$ is the $(16)$th smallest, which is a negative number. We have $x_{k-15} \le \cdots \le x_k$ being the 16 largest negatives, each $\ge x_{16}$. Actually $x_{16} \le x_{17} \le \cdots \le x_k$. So $x_{16} + x_{17} + \cdots + x_k \le 16 x_{16}$? No.

$x_{16} \le x_{17} \le \cdots \le x_k$. These are $k - 15$ values. Their sum $\le (k-15) x_k$... hmm this isn't leading anywhere nice.

Let me just think: to make $x_{16}$ as negative as possible, we want the 16 values $x_1, \ldots, x_{16}$ to be as equal as possible (all equal to the average of negatives), which requires exactly 16 negatives. If there are more negatives, the middle ones (between 16 and k) are $\ge x_{16}$ and positive-ish... no they're negative but larger (closer to 0), which means $x_{16}$ is smaller in magnitude. So fewer negatives = more negative $x_{16}$. Minimum is 16 negatives.

Similarly for positives, minimum 25 to maximize $x_{76}$.

So the answer is confirmed: $41/800$, $m+n = 841$.

Actually wait, I want to reconsider. When we have exactly 16 negatives all equal to $-1/32$ and 25 positives all equal to $1/50$, we get $x_{16} = -1/32$ and $x_{76} = 1/50$. 

But is it possible that having the middle values slightly nonzero could help? No, because the bounds $x_{76} \le 1/50$ and $x_{16} \ge -1/32$ are absolute. The middle values don't affect these bounds.

So the answer is 841.

Let me reconsider the problem statement to make sure I have the indices right. $x_{76}$ and $x_{16}$. Yes.

Answer: 841.