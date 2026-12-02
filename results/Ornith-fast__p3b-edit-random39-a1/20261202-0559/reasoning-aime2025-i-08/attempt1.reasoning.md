We have a system of equations:
1. $|25 + 20i - z| = 5$ - this is a circle centered at $25 + 20i$ with radius 5.
2. $|z - 4 - k| = |z - 3i - k|$ - this is the perpendicular bisector condition.

Let me write $z = x + yi$ where $x, y$ are real.

The second equation: $|z - (4+k)| = |z - (k + 3i)|$.

This means the distance from $z$ to $4 + k$ equals the distance from $z$ to $k + 3i$.

$4 + k$ is the point $(4+k, 0)$ and $k + 3i$ is the point $(k, 3)$.

The perpendicular bisector of the segment joining $(4+k, 0)$ and $(k, 3)$.

Midpoint: $\left(\frac{4+k+k}{2}, \frac{0+3}{2}\right) = \left(\frac{4+2k}{2}, \frac{3}{2}\right) = (2+k, 3/2)$.

Direction of segment: $(k - (4+k), 3 - 0) = (-4, 3)$.

The perpendicular bisector is the set of points equidistant, so it's a line perpendicular to $(-4, 3)$ passing through $(2+k, 3/2)$.

The line equation: $-4(x - (2+k)) + 3(y - 3/2) = 0$.

Wait, let me redo. The perpendicular bisector consists of points $(x,y)$ such that the vector from midpoint to $(x,y)$ is perpendicular to the segment direction.

$(-4, 3) \cdot (x - (2+k), y - 3/2) = 0$
$-4(x - 2 - k) + 3(y - 3/2) = 0$
$-4x + 8 + 4k + 3y - 9/2 = 0$
$-4x + 3y + 8 + 4k - 9/2 = 0$
$-4x + 3y + 4k + 7/2 = 0$

Multiply by 2: $-8x + 6y + 8k + 7 = 0$, so $8x - 6y = 8k + 7$.

Let me verify by direct computation.
$|z - 4 - k|^2 = (x - 4 - k)^2 + y^2$
$|z - 3i - k|^2 = (x - k)^2 + (y-3)^2$

Setting equal:
$(x-4-k)^2 + y^2 = (x-k)^2 + (y-3)^2$
$x^2 - 2x(4+k) + (4+k)^2 + y^2 = x^2 - 2xk + k^2 + y^2 - 6y + 9$
$-2x(4+k) + (4+k)^2 = -2xk + k^2 - 6y + 9$
$-8x - 2xk + (4+k)^2 = -2xk + k^2 - 6y + 9$
$-8x + (4+k)^2 = k^2 - 6y + 9$
$-8x + 16 + 8k + k^2 = k^2 - 6y + 9$
$-8x + 16 + 8k = -6y + 9$
$-8x + 6y + 8k + 7 = 0$
$8x - 6y = 8k + 7$. 

Good, consistent.

So the second equation is the line $8x - 6y = 8k + 7$.

The first equation is the circle $(x - 25)^2 + (y - 20)^2 = 25$.

For the system to have exactly one solution, the line must be tangent to the circle.

Distance from center $(25, 20)$ to line $8x - 6y - (8k+7) = 0$ must equal radius 5.

Distance $= \frac{|8 \cdot 25 - 6 \cdot 20 - (8k + 7)|}{\sqrt{8^2 + 6^2}} = \frac{|200 - 120 - 8k - 7|}{\sqrt{100}} = \frac{|73 - 8k|}{10}$.

Set equal to 5: $|73 - 8k| = 50$.

So $73 - 8k = 50$ or $73 - 8k = -50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum of possible values of $k$: $23/8 + 123/8 = 146/8 = 73/4$.

So $\frac{m}{n} = \frac{73}{4}$, $m = 73$, $n = 4$. $\gcd(73, 4) = 1$.

$m + n = 77$.

Wait, let me double-check the problem. It says "exactly one complex solution $z$". The line is tangent to the circle gives exactly one solution. That's what we found.

Hmm, but wait. Let me reconsider. Is there any subtlety? The problem says "the sum of all possible values of $k$". We found two values of $k$: $23/8$ and $123/8$. Their sum is $146/8 = 73/4$.

$m + n = 73 + 4 = 77$.

Let me double check the distance computation. Circle center $(25, 20)$, radius $5$. Line $8x - 6y - (8k+7) = 0$.

Distance $= \frac{|8(25) - 6(20) - (8k + 7)|}{\sqrt{64 + 36}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$.

Set $= 5$: $|73 - 8k| = 50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum $= (23 + 123)/8 = 146/8 = 73/4$.

$m + n = 77$.

The answer is 77.

Let me just double-check that these are valid (the tangent points are actual complex solutions, which they are since tangency gives exactly one intersection point).

Actually, let me reconsider whether the problem wants "exactly one solution" possibly including cases where the line doesn't intersect (zero solutions) - no, exactly one means tangent.

So the answer is 77.

Wait, I should double check: is $73$ prime? Yes, 73 is prime. $\gcd(73, 4) = 1$. Good.

So $m + n = 77$.