We have a system:
- $|25 + 20i - z| = 5$: this is a circle centered at $25 + 20i$ with radius 5.
- $|z - 4 - k| = |z - 3i - k|$: this is the perpendicular bisector condition. Points equidistant from $4 + k$ and $3i + k$.

Let me set up. Let $z = x + yi$.

First equation: $|z - (25 + 20i)| = 5$, circle center $(25, 20)$, radius 5.

Second equation: $|z - (4 + k)| = |z - (k + 3i)|$.

Points: $A = 4 + k$ (this is the point $(k + 4, 0)$, since $k$ is real), and $B = k + 3i$ (this is $(k, 3)$).

The perpendicular bisector of $A$ and $B$.

Midpoint: $\left(\frac{k+4 + k}{2}, \frac{0 + 3}{2}\right) = \left(k + 2, \frac{3}{2}\right)$.

Direction $A$ to $B$: $B - A = (k - (k+4), 3 - 0) = (-4, 3)$.

The perpendicular bisector is the set of points equidistant. The line is perpendicular to $(-4, 3)$ passing through midpoint $(k+2, 3/2)$.

Equation: $-4(x - (k+2)) + 3(y - 3/2) = 0$.

Wait, the line consists of points $z$ such that $(z - \text{midpoint}) \cdot (B - A) = 0$.

So $-4(x - (k+2)) + 3(y - 3/2) = 0$.

$-4x + 4(k+2) + 3y - 9/2 = 0$

$-4x + 3y + 4k + 8 - 4.5 = 0$

$-4x + 3y + 4k + 3.5 = 0$

Multiply by 2: $-8x + 6y + 8k + 7 = 0$.

So the line is $-8x + 6y + 8k + 7 = 0$, or $8x - 6y - 8k - 7 = 0$.

We need this line to intersect the circle in exactly one point (tangent), OR... wait, "exactly one complex solution $z$" means the system has exactly one solution. The first equation is a circle (infinitely many points), the second is a line. Together they have exactly one solution means the line is tangent to the circle.

But wait, we need to be careful. Actually the system has exactly one solution means the intersection of the circle and line is exactly one point. That's tangency.

Actually, let me reconsider. Hmm, but there might be subtlety. Let me just compute.

Distance from center $(25, 20)$ to the line $8x - 6y - 8k - 7 = 0$ must equal radius 5.

Distance $= \frac{|8 \cdot 25 - 6 \cdot 20 - 8k - 7|}{\sqrt{8^2 + 6^2}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$.

Set equal to 5: $|73 - 8k| = 50$.

So $73 - 8k = 50$ or $73 - 8k = -50$.

$-8k = -23 \Rightarrow k = 23/8$.

$-8k = -123 \Rightarrow k = 123/8$.

Sum $= (23 + 123)/8 = 146/8 = 73/4$.

So $m/n = 73/4$, $m + n = 77$.

Wait, but let me double check whether "exactly one solution" could also happen if the line passes through... no. A line and a circle intersect in 0, 1 (tangent), or 2 points. Exactly one means tangent. So we have two values of $k$, sum $73/4$.

Hmm wait, but let me reconsider the problem. Actually, wait. Let me reconsider whether the second equation really is a line.

$|z - 4 - k| = |z - 3i - k|$. Both $4+k$ and $3i + k$ depend on $k$. Yes, it's the perpendicular bisector.

But hold on, we should double check: is it possible that for some $k$, the "line" degenerates? No, $A \neq B$ always since $A = (k+4, 0)$ and $B = (k, 3)$, always distinct.

So the answer is $73/4$, $m+n = 77$.

Let me double-check the distance computation.

Line: $8x - 6y - 8k - 7 = 0$.

At center $(25,20)$: $8(25) - 6(20) - 8k - 7 = 200 - 120 - 8k - 7 = 73 - 8k$.

$\sqrt{64 + 36} = \sqrt{100} = 10$.

Distance $= |73 - 8k|/10 = 5 \Rightarrow |73 - 8k| = 50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum $= 146/8 = 73/4$. $m + n = 73 + 4 = 77$.

The answer is 77.

Let me verify the perpendicular bisector equation once more.

$A = (k+4, 0)$, $B = (k, 3)$.

$|z - A|^2 = |z - B|^2$

$(x - (k+4))^2 + y^2 = (x - k)^2 + (y-3)^2$

$x^2 - 2(k+4)x + (k+4)^2 + y^2 = x^2 - 2kx + k^2 + y^2 - 6y + 9$

$-2(k+4)x + (k+4)^2 = -2kx + k^2 - 6y + 9$

$-2(k+4)x + 2kx + 6y + (k+4)^2 - k^2 - 9 = 0$

$-2kx - 8x + 2kx + 6y + (k^2 + 8k + 16) - k^2 - 9 = 0$

$-8x + 6y + 8k + 7 = 0$

Yes! $-8x + 6y + 8k + 7 = 0$, or $8x - 6y - 8k - 7 = 0$. Confirmed.

So answer is 77.

Actually, let me reconsider whether there's a subtlety about "exactly one complex solution." Since $z$ is complex, each intersection point is a complex solution. The circle has infinitely many points but only those on the line count. So exactly one solution = tangent. Yes.

The answer is 77.