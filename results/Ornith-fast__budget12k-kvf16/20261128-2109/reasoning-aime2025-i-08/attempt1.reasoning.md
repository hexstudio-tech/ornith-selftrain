We have a system of equations:
1. $|25 + 20i - z| = 5$ - this is a circle centered at $25 + 20i$ with radius 5.
2. $|z - 4 - k| = |z - 3i - k|$ - this is the perpendicular bisector condition.

Let me write $z = x + yi$.

Equation 1: $|z - (25 + 20i)| = 5$, so $(x-25)^2 + (y-20)^2 = 25$.

Equation 2: $|z - (4+k)| = |z - (k + 3i)|$.

The set of points equidistant from $4 + k$ (which is $(4+k, 0)$) and $k + 3i$ (which is $(k, 3)$) is the perpendicular bisector of the segment between these two points.

Let me compute. $|z - (4+k)|^2 = |z - (k+3i)|^2$.

$(x - 4 - k)^2 + y^2 = (x - k)^2 + (y-3)^2$.

Expand:
$(x-k)^2 - 8(x-k) + 16 + y^2 = (x-k)^2 + (y-3)^2$.

Wait let me redo. $(x - 4 - k)^2 = ((x-k) - 4)^2 = (x-k)^2 - 8(x-k) + 16$.

$(y-3)^2 = y^2 - 6y + 9$.

So equation: $(x-k)^2 - 8(x-k) + 16 + y^2 = (x-k)^2 + y^2 - 6y + 9$.

Simplify: $-8(x-k) + 16 = -6y + 9$.

$-8(x-k) + 16 + 6y - 9 = 0$.

$-8(x-k) + 6y + 7 = 0$.

$-8x + 8k + 6y + 7 = 0$.

$8x - 6y - 8k - 7 = 0$.

So the line is $8x - 6y = 8k + 7$, or $y = \frac{8x - 8k - 7}{6}$.

We need this line to intersect the circle at exactly one point, meaning the line is tangent to the circle.

Wait, but actually we need exactly one solution $z$. The line could intersect the circle at 0, 1, or 2 points. Exactly one solution means tangent (1 point) — but wait, we should also consider whether "exactly one solution" could arise from other configurations. Since the second equation is always a line (for any real $k$), the intersection with the circle gives 0, 1, or 2 points. Exactly one means tangent.

Actually, let me reconsider. The perpendicular bisector is always a line (two distinct points $4+k$ and $k+3i$). So we need the line tangent to the circle.

The circle has center $(25, 20)$ and radius 5.

Distance from center to line $8x - 6y - 8k - 7 = 0$ equals radius 5.

Distance $= \frac{|8 \cdot 25 - 6 \cdot 20 - 8k - 7|}{\sqrt{8^2 + 6^2}} = \frac{|200 - 120 - 8k - 7|}{10} = \frac{|73 - 8k|}{10}$.

Set equal to 5: $\frac{|73 - 8k|}{10} = 5$, so $|73 - 8k| = 50$.

$73 - 8k = 50 \Rightarrow 8k = 23 \Rightarrow k = 23/8$.

$73 - 8k = -50 \Rightarrow 8k = 123 \Rightarrow k = 123/8$.

Sum of $k$ values: $23/8 + 123/8 = 146/8 = 73/4$.

So $m/n = 73/4$, $m + n = 77$.

Wait, let me double-check. The sum is $73/4$. $m = 73$, $n = 4$, relatively prime. $m + n = 77$.

Hmm, but wait. Let me reconsider the problem. We need "exactly one complex solution". Let me reconsider whether the line could be tangent, giving one solution.

Actually, I want to double check the perpendicular bisector computation.

Points: $A = 4 + k = (4+k, 0)$ and $B = k + 3i = (k, 3)$.

Midpoint: $((4+k+k)/2, (0+3)/2) = ((4+2k)/2, 3/2) = (2 + k, 3/2)$.

Slope of $AB$: $(3 - 0)/(k - (4+k)) = 3/(-4) = -3/4$.

Perpendicular bisector slope: $4/3$.

Line through $(2+k, 3/2)$ with slope $4/3$: $y - 3/2 = (4/3)(x - 2 - k)$.

$y = (4/3)(x - 2 - k) + 3/2$.

Multiply by 6: $6y = 8(x - 2 - k) + 9 = 8x - 16 - 8k + 9 = 8x - 8k - 7$.

$6y = 8x - 8k - 7$, i.e., $8x - 6y - 8k - 7 = 0$. 

Great, matches.

So the answer is $77$.

Wait, but I should double check: is it possible that the line passes through giving exactly one solution in some degenerate way? No, a line and a circle generically intersect in 0, 1, or 2 points, with 1 being tangent. So exactly one solution = tangent. Good.

Actually, wait. Let me reconsider. The problem says "exactly one complex solution $z$". Hmm, could there be a case where the "line" degenerates? No, $A \neq B$ always since they differ in coordinates. So it's always a line.

Therefore, the answer is $77$.

Let me double-check the arithmetic for the distance.

Center $(25, 20)$. Line $8x - 6y - 8k - 7 = 0$.

$8(25) - 6(20) - 8k - 7 = 200 - 120 - 8k - 7 = 73 - 8k$.

$\sqrt{64 + 36} = \sqrt{100} = 10$.

Distance $= |73 - 8k| / 10 = 5 \Rightarrow |73 - 8k| = 50$.

$73 - 8k = 50 \Rightarrow k = 23/8$.
$73 - 8k = -50 \Rightarrow k = 123/8$.

Sum $= 146/8 = 73/4$.

$m + n = 73 + 4 = 77$.

The answer is 77.