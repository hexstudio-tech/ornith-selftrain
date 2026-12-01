We have a system:
- $|25 + 20i - z| = 5$: This is a circle centered at $25 + 20i$ with radius 5.
- $|z - 4 - k| = |z - 3i - k|$: This is the perpendicular bisector condition.

Let me write $z = x + yi$.

First equation: $|z - (25 + 20i)| = 5$, so $(x-25)^2 + (y-20)^2 = 25$.

Second equation: $|z - (4+k)| = |z - (k + 3i)|$.

$|z - (4+k)|^2 = (x - 4 - k)^2 + y^2$
$|z - (k + 3i)|^2 = (x - k)^2 + (y-3)^2$

Setting equal:
$(x - 4 - k)^2 + y^2 = (x-k)^2 + (y-3)^2$

Expand left: $(x-k)^2 - 8(x-k) + 16 + y^2$

Wait let me be careful. $(x - 4 - k)^2 = ((x-k) - 4)^2 = (x-k)^2 - 8(x-k) + 16$.

Right: $(x-k)^2 + (y-3)^2 = (x-k)^2 + y^2 - 6y + 9$.

So:
$(x-k)^2 - 8(x-k) + 16 + y^2 = (x-k)^2 + y^2 - 6y + 9$

$-8(x-k) + 16 = -6y + 9$

$-8x + 8k + 16 = -6y + 9$

$-8x + 8k + 16 + 6y - 9 = 0$

$-8x + 6y + 8k + 7 = 0$

So $8x - 6y - 8k - 7 = 0$, i.e., $8x - 6y = 8k + 7$.

This is a line. The line is $8x - 6y = 8k + 7$.

We need this line to be tangent to the circle $(x-25)^2 + (y-20)^2 = 25$, giving exactly one solution.

Wait, but we need to think about whether "exactly one complex solution" means exactly one intersection point of the line and circle.

Actually, the system has exactly one solution means the line intersects the circle at exactly one point, i.e., the line is tangent to the circle.

Distance from center $(25, 20)$ to line $8x - 6y - (8k+7) = 0$:

Distance $= \frac{|8 \cdot 25 - 6 \cdot 20 - (8k+7)|}{\sqrt{8^2 + 6^2}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$.

Set equal to radius 5:
$\frac{|73 - 8k|}{10} = 5$

$|73 - 8k| = 50$

$73 - 8k = 50$ or $73 - 8k = -50$

$-8k = -23$ → $k = 23/8$
$-8k = -123$ → $k = 123/8$

Sum $= 23/8 + 123/8 = 146/8 = 73/4$.

So $m = 73$, $n = 4$, $m + n = 77$.

Wait, let me double-check. $146/8 = 73/4$. Yes.

$m + n = 73 + 4 = 77$.

Hmm, but let me reconsider. Actually, we should double check whether the "exactly one solution" is tangent. The line could also not intersect (0 solutions) or intersect at 2 points. For exactly one solution, tangent. So two values of $k$.

Sum $= 73/4$. $m+n = 77$.

Actually wait, I need to reconsider. Let me re-examine the second equation.

$|z - 4 - k| = |z - 3i - k|$

Hmm, $z - 4 - k$ where $k$ is real. So this is $z - (4 + k)$, a point at $(4+k, 0)$.

$z - 3i - k = z - (k + 3i)$, a point at $(k, 3)$.

Yes that's what I had.

So the answer is 77.

Let me verify the distance computation once more.

Line: $8x - 6y - (8k+7) = 0$.

At center $(25, 20)$: $8(25) - 6(20) - (8k+7) = 200 - 120 - 8k - 7 = 73 - 8k$.

Distance $= |73 - 8k| / 10 = 5$.

$|73 - 8k| = 50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum $= 146/8 = 73/4$.

$m + n = 77$.