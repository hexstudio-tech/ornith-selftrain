We have $x_1 \le x_2 \le \cdots \le x_{100}$ with $\sum |x_i| = 1$ and $\sum x_i = 0$.

We want to maximize $x_{76} - x_{16}$.

Since the sequence is nondecreasing, $x_{16} \le x_{76}$. To maximize $x_{76} - x_{16}$, we want $x_{76}$ large and $x_{16}$ negative (small).

Let me think about the structure. We have 100 numbers in increasing order summing to 0, with sum of absolute values 1.

Let me denote the negative numbers and positive numbers. Since the sum is 0, there's a split point. Some initial values are negative, some are positive.

Let's say $x_1, \ldots, x_k \le 0$ and $x_{k+1}, \ldots, x_{100} \ge 0$.

Actually let me think more carefully. We want to maximize $x_{76} - x_{16}$.

The sum of absolute values is 1. Let's think about which terms contribute.

$x_{76} - x_{16}$. Since $x_{16} \le 0$ (hopefully) and $x_{76} \ge 0$.

Let me set up the optimization. We want to maximize $x_{76} - x_{16}$ subject to:
- $x_1 \le x_2 \le \cdots \le x_{100}$
- $\sum |x_i| = 1$
- $\sum x_i = 0$

Let me think about it as: we want $x_{16}$ to be as negative as possible and $x_{76}$ as positive as possible.

The constraint $\sum |x_i| = 1$ and $\sum x_i = 0$. If we let $P = \sum_{x_i > 0} x_i$ (sum of positives) and $N = \sum_{x_i < 0} (-x_i)$ (sum of negatives' absolute values), then $P + N = 1$ and $P - N = 0$, so $P = N = 1/2$.

So the sum of positive numbers is $1/2$ and the sum of absolute values of negative numbers is $1/2$.

Now, $x_{76}$ is a positive number (if it's positive). To maximize $x_{76}$, we want to concentrate the positive mass... but wait, we need ordering constraints.

Hmm, let me think again. Let's figure out the signs.

We want $x_{16}$ negative and $x_{76}$ positive. For $x_{76}$ to be positive and to be as large as possible, we want the positive numbers to be concentrated at the top. But $x_{76} \le x_{77} \le \cdots \le x_{100}$. So $x_{76}$ is at most the minimum of the top positive group.

Actually, to maximize $x_{76}$, since $x_{76} \le x_{77} \le \cdots \le x_{100}$, we'd want $x_{76} = x_{77} = \cdots = x_{100}$ (all equal) to maximize the value of $x_{76}$ given a fixed sum. Wait, but that's the opposite. If we have a fixed sum of the positive numbers, and $x_{76}$ is one of them, then to maximize $x_{76}$ we want... hmm.

Let me reconsider. Let's say the positive numbers are $x_{j}, x_{j+1}, \ldots, x_{100}$ for some index $j$ (the first positive one). We have $x_{76}$ among them. We want $x_{76}$ large.

Since $x_{76} \le x_{77} \le \cdots \le x_{100}$, and these are all positive, the sum $x_{76} + x_{77} + \cdots + x_{100} \ge (100 - 76 + 1) x_{76} = 25 x_{76}$. So $x_{76} \le \frac{1}{25}(x_{76} + \cdots + x_{100})$.

To maximize $x_{76}$, we want to maximize the sum $x_{76} + \cdots + x_{100}$ and set $x_{76} = x_{77} = \cdots = x_{100}$.

But wait, the sum of all positive numbers is $1/2$. If $x_{76}, \ldots, x_{100}$ are all the positive numbers (i.e., $x_1, \ldots, x_{75} \le 0$), then $x_{76} + \cdots + x_{100} = 1/2$, and $x_{76} \le 1/2 / 25 = 1/50$, achieved when all equal.

Hmm wait, but we could also have $x_{76} + \cdots + x_{100} < 1/2$ if there are positive numbers before index 76. That would make $x_{76}$ smaller. So to maximize $x_{76}$, we want all positive numbers to be at indices $\ge 76$, i.e., $x_1, \ldots, x_{75} \le 0$.

Wait, but that's not quite it either. Let me reconsider. We want to maximize $x_{76} - x_{16}$. Let's think about both.

Let me reconsider the whole thing. Let's suppose the split is: $x_1, \ldots, x_{75} \le 0 \le x_{76}, \ldots, x_{100}$. Then:
- Sum of positives $= x_{76} + \cdots + x_{100} = 1/2$.
- To maximize $x_{76}$: set $x_{76} = \cdots = x_{100} = 1/50$. Then $x_{76} = 1/50$.

For $x_{16}$: it's negative, and $x_1 \le \cdots \le x_{16} \le 0$. We want $x_{16}$ as small (negative) as possible. Sum of negatives $= x_1 + \cdots + x_{75} = -1/2$. 

Hmm, to make $x_{16}$ very negative, we want... $x_{16} \le x_{17} \le \cdots \le x_{75} \le 0$. So $x_{16} + x_{17} + \cdots + x_{75} \le 0$ but $x_{16} \ge \frac{1}{60}(x_{16} + \cdots + x_{75})$? No wait.

$x_{16} \le x_{17} \le \cdots \le x_{75}$, so $x_{16}$ is the smallest of these 60 numbers. $x_{16} + x_{17} + \cdots + x_{75} \ge 60 x_{16}$, so $x_{16} \le \frac{1}{60}(x_{16} + \cdots + x_{75})$.

Hmm, we want $x_{16}$ as negative as possible. The sum $x_{16} + \cdots + x_{75}$ is part of the total negative sum $-1/2$. 

$x_1 + \cdots + x_{75} = -1/2$. We have $x_1 + \cdots + x_{15} + (x_{16} + \cdots + x_{75}) = -1/2$.

To make $x_{16}$ negative, we want $x_{16} + \cdots + x_{75}$ to be very negative. Since $x_1 + \cdots + x_{15} \le 15 x_{16} \le 0$ (because $x_1, \ldots, x_{15} \le x_{16} \le 0$)... 

Hmm, let me think. We have $x_1 + \cdots + x_{15} \le 15 x_{16}$ (since each $x_i \le x_{16}$ for $i \le 15$). And $x_{16} + \cdots + x_{75} \ge 60 x_{16}$.

So $-1/2 = x_1 + \cdots + x_{75} \le 15 x_{16} + (x_{16} + \cdots + x_{75})$. Hmm, this doesn't directly bound $x_{16}$.

Let me reconsider. We want to minimize $x_{16}$ (make it most negative). 

The constraints linking $x_{16}$ to the sum: We have the negative numbers $x_1, \ldots, x_{75}$ summing to $-1/2$. Among these, $x_{16}$ is the 16th smallest.

To make $x_{16}$ as negative as possible, we want to put as much "negative mass" as possible into $x_{16}$ and the numbers $\le x_{16}$, i.e., $x_1, \ldots, x_{16}$. But we need $x_{17}, \ldots, x_{75}$ to be $\ge x_{16}$ and $\le 0$.

Actually, to make $x_{16}$ most negative, we want $x_{17} = \cdots = x_{75} = 0$ (as large as possible, to 0, so they don't "waste" negative mass), and then $x_1 + \cdots + x_{16} = -1/2$ with $x_1 \le \cdots \le x_{16}$. To minimize $x_{16}$ given the sum $-1/2$ and ordering, we set $x_1 = \cdots = x_{16} = -1/32$? No wait.

Hmm, if $x_{17} = \cdots = x_{75} = 0$, then $x_1 + \cdots + x_{16} = -1/2$. To minimize $x_{16}$ (most negative), we want $x_{16}$ to be as small as possible. But $x_{16}$ is the largest of $x_1, \ldots, x_{16}$. Given sum $-1/2$ and $x_1 \le \cdots \le x_{16} \le 0$, to minimize $x_{16}$... 

If all equal, $x_{16} = -1/32$. Can we make $x_{16}$ more negative? If $x_{16}$ is more negative, then $x_1, \ldots, x_{15}$ are even more negative, but the sum is fixed at $-1/2$. Making $x_{16}$ smaller means... Let's see: $x_1 + \cdots + x_{15} + x_{16} = -1/2$. We have $x_i \le x_{16}$ for all $i \le 16$. So $x_1 + \cdots + x_{15} \le 15 x_{16}$. Thus $-1/2 = \sum_{i=1}^{16} x_i \le 16 x_{16}$, giving $x_{16} \ge -1/32$. So the minimum of $x_{16}$ is $-1/32$, achieved when $x_1 = \cdots = x_{16} = -1/32$.

Wait, that gives $x_{16} \ge -1/32$, so the most negative $x_{16}$ can be is $-1/32$.

Hmm wait, but that's if we require $x_{17} = \cdots = x_{75} = 0$. Let me redo this more carefully, considering the general structure.

Actually, let me reconsider. I want to maximize $x_{76} - x_{16}$. Let me not assume the split point.

Let's parametrize. Let's think about it as a linear program. Variables $x_1, \ldots, x_{100}$. Maximize $x_{76} - x_{16}$.

Constraints:
1. $x_i \le x_{i+1}$ for $i = 1, \ldots, 99$.
2. $\sum |x_i| = 1$.
3. $\sum x_i = 0$.

The absolute value makes it non-linear, but we can handle it. Let me think about which $x_i$ are negative and which are positive. Since the sequence is nondecreasing, there's a threshold: $x_1, \ldots, x_{k} \le 0 \le x_{k+1}, \ldots, x_{100}$ for some $k$ (with possibly some zeros).

Given the split point $k$ (number of non-positive terms), we have:
- $\sum_{i=1}^{k} (-x_i) + \sum_{i=k+1}^{100} x_i = 1$ (sum of abs values)
- $\sum_{i=1}^{k} x_i + \sum_{i=k+1}^{100} x_i = 0$ (sum)
- Subtracting: $-2\sum_{i=1}^k x_i = 1$, so $\sum_{i=1}^k x_i = -1/2$ and $\sum_{i=k+1}^{100} x_i = 1/2$.

So the negatives sum to $-1/2$ and positives to $1/2$, regardless of $k$.

Now, we want to maximize $x_{76} - x_{16}$.

Case: $x_{16} \le 0$ and $x_{76} \ge 0$. This requires $k \ge 16$ and $k \le 75$ (so that $x_{76}$ is positive, i.e., index 76 is among the positive terms, meaning $k \le 75$). Actually if $k = 75$, then $x_{76}, \ldots, x_{100}$ are the positive terms.

Let me consider $16 \le k \le 75$.

Maximize $x_{76}$: As computed, $x_{76} \le \frac{1}{100 - 76 + 1} \sum_{i=76}^{100} x_i = \frac{1}{25} \sum_{i=76}^{100} x_i$. And $\sum_{i=76}^{100} x_i \le \sum_{i=k+1}^{100} x_i = 1/2$ (since $k+1 \le 76$). Wait, if $k \le 75$ then $k + 1 \le 76$, so $\sum_{i=76}^{100} x_i \le \sum_{i=k+1}^{100} x_i = 1/2$. Equality when $x_{k+1} = \cdots = x_{75} = 0$. So $x_{76} \le 1/50$.

Minimize $x_{16}$: $x_{16} \ge \frac{1}{16}\sum_{i=1}^{16} x_i$? Let's see: $x_1, \ldots, x_{16}$ are all $\le 0$ (since $k \ge 16$), and $x_{16}$ is the largest. $\sum_{i=1}^{16} x_i \ge 16 x_1$... no. We want a lower bound on $x_{16}$. $x_{16} \ge x_i$ for $i \le 16$, so $\sum_{i=1}^{16} x_i \le 16 x_{16}$, thus $x_{16} \ge \frac{1}{16}\sum_{i=1}^{16} x_i$. And $\sum_{i=1}^{16} x_i \ge \sum_{i=1}^{k} x_i = -1/2$ (since $x_{17}, \ldots, x_k \le 0$). So $x_{16} \ge \frac{1}{16} \cdot (-1/2) = -1/32$. Equality requires $x_{17} = \cdots = x_k = 0$ and $x_1 = \cdots = x_{16}$.

So $x_{16} \ge -1/32$, minimum is $-1/32$.

Therefore $x_{76} - x_{16} \le 1/50 - (-1/32) = 1/50 + 1/32$.

$1/50 + 1/32 = \frac{32 + 50}{1600} = \frac{82}{1600} = \frac{41}{800}$.

Hmm wait, let me double check this. $1/50 = 32/1600$, $1/32 = 50/1600$. Sum $= 82/1600 = 41/800$.

So $x_{76} - x_{16} \le 41/800$.

But wait, I need to verify that we can simultaneously achieve $x_{76} = 1/50$ and $x_{16} = -1/32$. Let me check the constraints.

To achieve $x_{76} = 1/50$: We need $k = 75$ (so $x_{76}, \ldots, x_{100}$ are all positive and sum to $1/2$), and $x_{76} = x_{77} = \cdots = x_{100} = 1/50$.

To achieve $x_{16} = -1/32$: We need $x_1 = \cdots = x_{16} = -1/32$ and $x_{17} = \cdots = x_{75} = 0$.

Let me check: with $k = 75$, the negative terms are $x_1, \ldots, x_{75}$. We set $x_1 = \cdots = x_{16} = -1/32$ (sum $= -16/32 = -1/2$), and $x_{17} = \cdots = x_{75} = 0$. Then sum of negatives $= -1/2$. Good.

Positive terms: $x_{76} = \cdots = x_{100} = 1/50$, sum $= 25/50 = 1/2$. Good.

Now check ordering: $x_1 = \cdots = x_{16} = -1/32 \le x_{17} = \cdots = x_{75} = 0 \le x_{76} = \cdots = x_{100} = 1/50$. 

So the tuple is valid! And $x_{76} - x_{16} = 1/50 - (-1/32) = 1/50 + 1/32 = 41/800$.

Wait, but I should double-check whether allowing $x_{16}$ and $x_{76}$ to have different sign configurations or different $k$ could give a larger value. Let me reconsider.

Actually, I assumed $x_{16} \le 0 \le x_{76}$. Could it be beneficial to have $x_{16} > 0$? No, because then $x_{76} - x_{16} < x_{76} \le 1/2$... hmm, actually if $x_{16} > 0$ then all of $x_{16}, \ldots, x_{100} > 0$, so the positive sum is at least $x_{16} + \cdots + x_{100}$. That's a lot of positive terms. Let me reconsider.

Actually, let me reconsider whether we can do better by not requiring the extremes.

Hmm, actually the bound $x_{76} \le 1/50$ and $x_{16} \ge -1/32$ were derived under the assumption $16 \le k \le 75$. Let me verify these bounds hold in general and reconsider.

Actually, let me reconsider the problem. We want to maximize $x_{76} - x_{16}$. Let me reconsider whether the maximum might be larger.

Let me reconsider the bound on $x_{76}$. In general, $x_{76} \le x_{77} \le \cdots \le x_{100}$. If $x_{76} > 0$, then $x_{76}, \ldots, x_{100}$ are all positive. Their sum is $\ge 25 x_{76}$. But the total positive sum is $1/2$, and $\sum_{i=76}^{100} x_i \le 1/2$. So $x_{76} \le \frac{1}{25} \cdot \frac{1}{2} = \frac{1}{50}$. This holds regardless of $k$ (as long as $x_{76} > 0$).

Wait, but if $x_{76} \le 0$ then $x_{76} - x_{16} \le -x_{16}$. And $x_{16} \le x_{76} \le 0$. Hmm, if $x_{76} \le 0$ then $x_{16} \le x_{76} \le 0$ and $x_{76} - x_{16} \le 0 - x_{16} = -x_{16} = |x_{16}|$. But this is likely smaller. Let me not worry about this case; the maximum is achieved when $x_{76} > 0$.

Similarly for $x_{16}$: if $x_{16} \ge 0$, then $x_{16} - $ ... no. We want to minimize $x_{16}$, so $x_{16} \le 0$ is better. If $x_{16} > 0$, then $x_{76} - x_{16} < x_{76} \le 1/50 < 41/800$ (since $1/50 = 16/800 < 41/800$). So $x_{16} \le 0$ is needed for the max.

OK here's the thing though. Let me reconsider whether the two bounds can be simultaneously achieved, and whether they're actually the true maximum. I showed a construction achieving $41/800$. Let me just double-check the bounds are valid.

Bound on $x_{76}$: We have $\sum_{i=76}^{100} x_i \le \sum_{i: x_i > 0} x_i = 1/2$ (the total positive sum). Since $x_{76} \le x_{77} \le \cdots \le x_{100}$, we get $25 x_{76} \le \sum_{i=76}^{100} x_i \le 1/2$, so $x_{76} \le 1/50$. Valid.

But wait, this requires $x_{76} \ge 0$ for the positive sum to include all of $x_{76}, \ldots, x_{100}$. If $x_{76} > 0$, yes. If $x_{76} \le 0$, then this bound is not directly relevant (and $x_{76} - x_{16}$ would be smaller). So for the max, $x_{76} \le 1/50$.

Bound on $x_{16}$: We have $\sum_{i=1}^{16} x_i \ge \sum_{i: x_i \le 0} x_i = -1/2$ (total negative sum, which is $-1/2$). Wait, $\sum_{i=1}^{16} x_i \ge \sum_{i=1}^{k} x_i = -1/2$ requires $x_{17}, \ldots, x_k \le 0$, which is true if $k \ge 16$. So $\sum_{i=1}^{16} x_i \ge -1/2$. And $16 x_{16} \ge \sum_{i=1}^{16} x_i \ge -1/2$, so $x_{16} \ge -1/32$. Valid.

Hmm wait, I need $x_{16} \le 0$ for this. If $x_{16} \le 0$ then $x_1, \ldots, x_{16} \le 0$ and they're all in the negative group. $\sum_{i=1}^{16} x_i \ge \sum_{i=1}^{k} x_i$? No! $\sum_{i=1}^{16} x_i \ge \sum_{i=1}^{k} x_i$ iff $\sum_{i=17}^{k} x_i \le 0$, which is true since those are $\le 0$. Yes. So $\sum_{i=1}^{16} x_i \ge -1/2$, giving $x_{16} \ge -1/32$. Valid.

Great, so both bounds hold and are simultaneously achievable. Max is $41/800$.

Wait, I should double check by re-examining. Is $41/800$ really the answer? Let me reconsider.

$m = 41$, $n = 800$. $\gcd(41, 800) = 1$ since 41 is prime and doesn't divide 800. So $m + n = 841$.

Hmm wait, let me reconsider the problem. Let me re-examine the indices.

$x_{76} - x_{16}$. There are $100 - 76 + 1 = 25$ terms from $x_{76}$ to $x_{100}$. And 16 terms from $x_1$ to $x_{16}$. Yes.

So $x_{76} \le \frac{1}{25} \cdot \frac{1}{2} = \frac{1}{50}$ and $x_{16} \ge -\frac{1}{16} \cdot \frac{1}{2} = -\frac{1}{32}$.

$x_{76} - x_{16} \le \frac{1}{50} + \frac{1}{32} = \frac{32 + 50}{1600} = \frac{82}{1600} = \frac{41}{800}$.

$m + n = 41 + 800 = 841$.

Hold on, let me reconsider. I want to be careful about whether we can simultaneously achieve both. Let me re-examine the construction.

Construction: 
- $x_1 = x_2 = \cdots = x_{16} = -1/32$.
- $x_{17} = x_{18} = \cdots = x_{75} = 0$. (That's $75 - 17 + 1 = 59$ zeros.)
- $x_{76} = x_{77} = \cdots = x_{100} = 1/50$. (That's 25 terms.)

Total: $16 + 59 + 25 = 100$. Good.

Sum: $16 \cdot (-1/32) + 59 \cdot 0 + 25 \cdot (1/50) = -16/32 + 25/50 = -1/2 + 1/2 = 0$. Good.

Sum of absolute values: $16 \cdot (1/32) + 0 + 25 \cdot (1/50) = 16/32 + 25/50 = 1/2 + 1/2 = 1$. Good.

Ordering: $-1/32 \le 0 \le 1/50$. Good.

$x_{76} - x_{16} = 1/50 - (-1/32) = 1/50 + 1/32 = 41/800$. 

So the maximum is $41/800$, and $m + n = 841$.

Actually wait, I should double-check that we can't do better with a cleverer configuration where the bounds aren't tight simultaneously but the difference is larger. But no—the bounds $x_{76} \le 1/50$ and $x_{16} \ge -1/32$ are both valid for ALL valid tuples, so $x_{76} - x_{16} \le 1/50 + 1/32 = 41/800$ always. And we achieved it. So it's the max.

Hmm, wait. Let me reconsider the bound on $x_{76}$ more carefully. Is it really true that $\sum_{i=76}^{100} x_i \le 1/2$?

The positive terms sum to $1/2$. If $x_{76} > 0$, then $x_{76}, \ldots, x_{100}$ are all positive (since nondecreasing), so they're a subset of the positive terms, and their sum is $\le 1/2$. Yes.

But actually, could there be positive terms with index $< 76$? If so, $\sum_{i=76}^{100} x_i < 1/2$. That would make $x_{76}$ smaller, not larger. So the max $x_{76}$ is when there are no positive terms before index 76, i.e., $x_{76}$ is the smallest positive term. Then $\sum_{i=76}^{100} x_i = 1/2$ and $x_{76} = 1/50$.

Similarly for $x_{16}$: to make it most negative, we want no negative terms after index 16 (i.e., $x_{17} = \cdots = 0$), so that all the negative mass is in $x_1, \ldots, x_{16}$. Then $\sum_{i=1}^{16} x_i = -1/2$ and $x_{16} = -1/32$.

These two conditions ($x_{76}$ is smallest positive, $x_{16}$ is largest negative, with zeros in between) are compatible: $x_1 = \cdots = x_{16} = -1/32$, $x_{17} = \cdots = x_{75} = 0$, $x_{76} = \cdots = x_{100} = 1/50$. 

So the answer is $41/800$, $m + n = 841$.

Wait, I realize I should double-check by reconsidering if there's some subtlety I'm missing. Let me reconsider the problem from scratch to be safe.

We have 100 reals, nondecreasing, $|x_1| + \cdots + |x_{100}| = 1$, $x_1 + \cdots + x_{100} = 0$. Maximize $x_{76} - x_{16}$.

Let $S^+ = \{i : x_i > 0\}$ and $S^- = \{i : x_i < 0\}$ (ignoring zeros). Since nondecreasing, $S^+ = \{k+1, \ldots, 100\}$ and $S^- = \{1, \ldots, k\}$ for some $k$ (with $x_{k+1}, \ldots$ positive and $x_1, \ldots, x_k$ negative; there might be zeros at the boundary).

Let $A = \sum_{i \in S^+} x_i = \sum_{i \in S^-} |x_i|$. From $\sum x_i = 0$ and $\sum |x_i| = 1$: $A - A = 0$ (consistent) and $A + A = 1$, so $A = 1/2$.

So sum of positive terms $= 1/2$ and sum of absolute values of negative terms $= 1/2$.

Now, $x_{76}$: To have $x_{76}$ large, we want it positive. The positive terms are $x_{k+1}, \ldots, x_{100}$. If $k \le 75$, then $x_{76}$ is positive. Since $x_{76} \le x_{77} \le \cdots \le x_{100}$:
$$\frac{1}{2} \ge \sum_{i=k+1}^{100} x_i \ge \sum_{i=76}^{100} x_i \ge 25 x_{76}.$$
Wait, $\sum_{i=k+1}^{100} x_i = 1/2$ exactly (all positive terms). And $\sum_{i=76}^{100} x_i \le \sum_{i=k+1}^{100} x_i = 1/2$ since we're removing some non-negative terms (those from $k+1$ to $75$). And $\sum_{i=76}^{100} x_i \ge 25 x_{76}$. So $25 x_{76} \le 1/2$, $x_{76} \le 1/50$.

$x_{16}$: To have $x_{16}$ small (negative), we want it negative. The negative terms are $x_1, \ldots, x_k$. If $k \ge 16$, then $x_{16}$ is negative. Since $x_1 \le \cdots \le x_{16}$:
$$-\frac{1}{2} = \sum_{i=1}^{k} x_i \le \sum_{i=1}^{16} x_i \le 16 x_{16}.$$
Wait, $\sum_{i=1}^{k} x_i = -1/2$ (sum of negatives). And $\sum_{i=1}^{16} x_i \ge \sum_{i=1}^{k} x_i = -1/2$ since we're removing non-positive terms (from 17 to $k$). And $\sum_{i=1}^{16} x_i \le 16 x_{16}$. So $-1/2 \le 16 x_{16}$, $x_{16} \ge -1/32$.

Therefore $x_{76} - x_{16} \le 1/50 + 1/32 = 41/800$.

And this is achievable. So the answer is $41 + 800 = 841$.

Actually hold on. I want to reconsider whether $x_{76}$ could be even larger if we don't require it to be the smallest positive. No, the bound $x_{76} \le 1/50$ is solid.

But actually, wait. Let me reconsider. What if $x_{76}$ is not required to be positive, but the difference $x_{76} - x_{16}$ is still large? If $x_{76} \le 0$, then $x_{16} \le x_{76} \le 0$, and $x_{76} - x_{16} = x_{76} + |x_{16}|$. Hmm, $x_{76} \le 0$ so this is $|x_{16}| - |x_{76}| \le |x_{16}| \le 1/32 \cdot$ something. Actually $|x_{16}| \le$ ... the most negative $x_{16}$ can be is $-1/32$, so $|x_{16}| \le 1/32 < 41/800$. So this case is worse. Good.

So the answer is $\boxed{841}$.

Hmm wait, let me reconsider. Let me reconsider whether the maximum of $x_{76}$ is really $1/50$ and not something affected by the interplay.

Actually, I realize I should double-check the claim that we can achieve both bounds simultaneously, considering that the constraints might interact. In my construction:
- $x_1 = \cdots = x_{16} = -1/32$
- $x_{17} = \cdots = x_{75} = 0$
- $x_{76} = \cdots = x_{100} = 1/50$

This has $k = 16$ (16 negative terms, all equal to $-1/32$). Wait, but then the positive terms are $x_{17}, \ldots, x_{100}$, but $x_{17}, \ldots, x_{75} = 0$ which aren't positive. So the actual positive terms are $x_{76}, \ldots, x_{100}$, summing to $1/2$. And $x_{76} = 1/50$. Good.

And the negative terms are $x_1, \ldots, x_{16}$, summing to $-1/2$, each $-1/32$, so $x_{16} = -1/32$. Good.

So both bounds are achieved. 

Therefore $x_{76} - x_{16} = 1/50 - (-1/32) = 1/50 + 1/32$.

$1/50 = 0.02$, $1/32 = 0.03125$. Sum $= 0.05125 = 41/800$. Let me verify: $41/800 = 0.05125$. Yes.

$m + n = 41 + 800 = 841$.

So the answer is 841.

Wait, I want to reconsider the problem statement once more. "the greatest value that $x_{76} - x_{16}$ can achieve is $\frac{m}{n}$". Yes, $41/800$. $m = 41$, $n = 800$, relatively prime. $m + n = 841$.

Let me just sanity check $41$ is prime: $41$ is prime. $800 = 2^5 \times 5^2$. $\gcd(41, 800) = 1$. Good.

The answer is 841.

Hmm, let me reconsider whether I've correctly identified the number of terms.

$x_{76}$ to $x_{100}$: that's $100 - 76 + 1 = 25$ terms. Yes.
$x_1$ to $x_{16}$: that's $16$ terms. Yes.

So $x_{76} \le \frac{1/2}{25} = \frac{1}{50}$ and $x_{16} \ge -\frac{1/2}{16} = -\frac{1}{32}$.

$x_{76} - x_{16} \le \frac{1}{50} + \frac{1}{32}$.

LCM of 50 and 32: $50 = 2 \cdot 25$, $32 = 2^5$. LCM $= 2^5 \cdot 25 = 1600$.

$\frac{1}{50} = \frac{32}{1600}$, $\frac{1}{32} = \frac{50}{1600}$. Sum $= \frac{82}{1600} = \frac{41}{800}$.

$m + n = 841$.

The answer is 841.

Actually, let me reconsider this problem more carefully because it's a known competition problem and I want to make sure. This looks like Putnam or an olympiad problem. Let me re-examine.

Actually, I recall this might be from a specific competition. Let me just re-derive carefully.

We have $x_1 \le \cdots \le x_{100}$, $\sum |x_i| = 1$, $\sum x_i = 0$.

Let me reconsider using a cleaner approach. Define $y_i = -x_i$ for the negative ones... actually my approach is fine.

Let me re-examine: is it possible that the intended answer involves a different split? Let me reconsider.

Actually, I'm now fairly confident. The key insight is:
- Sum of positives = 1/2, sum of (abs of) negatives = 1/2.
- $x_{76}$ is at most the average of the top 25 terms (if all positive), which is at most $1/2 / 25 = 1/50$.
- $x_{16}$ is at least the average of the bottom 16 terms (if all negative), which is at least $-1/2 / 16 = -1/32$.

Difference $\le 1/50 + 1/32 = 41/800$.

Achievable. Answer: $41 + 800 = 841$.

Let me reconsider whether the problem is asking for something subtly different. "the greatest value that $x_{76} - x_{16}$ can achieve". Yes, maximize $x_{76} - x_{16}$.

I'm confident the answer is 841.

Wait, actually, I realize I should double-check the direction of the inequality for $x_{16}$ once more, being very careful.

$x_1 \le x_2 \le \cdots \le x_{16} \le 0$ (assuming these are all negative or zero). The largest is $x_{16}$. So $x_1 + x_2 + \cdots + x_{16} \le 16 x_{16}$ (each term $\le x_{16}$). Thus $x_{16} \ge \frac{x_1 + \cdots + x_{16}}{16}$.

Now, $x_1 + \cdots + x_{16} \ge x_1 + \cdots + x_{100}$ restricted to negatives... Let me think. The sum of all negative terms is $-1/2$. If $x_1, \ldots, x_{16}$ are among the negative terms (and there might be more negative terms $x_{17}, \ldots, x_k$), then $x_1 + \cdots + x_{16} = -1/2 - (x_{17} + \cdots + x_k)$. Since $x_{17}, \ldots, x_k \le 0$, we have $-(x_{17} + \cdots + x_k) \ge 0$, so $x_1 + \cdots + x_{16} \ge -1/2$.

Therefore $x_{16} \ge \frac{-1/2}{16} = -\frac{1}{32}$. 

So $-x_{16} \le \frac{1}{32}$, i.e., $x_{76} - x_{16} = x_{76} + (-x_{16}) \le \frac{1}{50} + \frac{1}{32} = \frac{41}{800}$.

Great, confirmed.

Final answer: $m + n = 41 + 800 = 841$.